//! The message loop. It sleeps until Windows, a worker thread or a component's
//! own deadline needs it; there is no idle polling.
use super::{system_window::{self, SystemEvent}, window, Gfx, Monitor, SurfaceWindow, ThemeCtx, WindowEvent, WindowId, WindowOptions};
use anyhow::Result;
use std::{any::Any, collections::{HashMap, VecDeque}, rc::Rc, sync::{mpsc, Arc}, time::{Duration, Instant}};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, HWND},
    System::Threading::*,
    UI::WindowsAndMessaging::*,
};
use winthemr_theme::{ipc, Action};

/// One feature of the desktop. All methods run on the UI thread and must
/// return quickly; slow work goes to a thread that answers through `Poster`.
pub trait Component {
    fn name(&self) -> &'static str;
    /// Once, before the first `apply`.
    fn start(&mut self, _cx: &mut Cx) -> Result<()> { Ok(()) }
    /// `cx.theme` or `cx.monitors` is new, or the graphics device was replaced.
    /// Build or drop windows here. `frame` is called right after.
    fn apply(&mut self, cx: &mut Cx) -> Result<()>;
    /// Input for a window this component created.
    fn on_window(&mut self, _cx: &mut Cx, _window: WindowId, _event: &WindowEvent) {}
    fn on_system(&mut self, _cx: &mut Cx, _event: &SystemEvent) {}
    fn on_command(&mut self, _cx: &mut Cx, _command: &Command) {}
    /// Something a worker thread sent with `Poster::to`.
    fn on_message(&mut self, _cx: &mut Cx, _message: Box<dyn Any + Send>) {}
    /// Draw what changed and say when to come back. Also called after
    /// `cx.redraw()`. Never called while the screen is off, locked or paused.
    fn frame(&mut self, _cx: &mut Cx) -> Wake { Wake::Idle }
    /// Milliseconds of drawing per widget since the last call.
    fn costs(&mut self) -> Vec<(String, f32)> { vec![] }
    /// Put everything back and drop all windows.
    fn stop(&mut self, _cx: &mut Cx) {}
    /// Draws this feature as part of a theme preview picture of `size` DIPs.
    fn preview(&mut self, _p: &super::Painter, _size: super::RectF) {}
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wake {
    /// Not until something happens.
    Idle,
    At(Instant),
    /// Next frame at the frame rate the theme allows. For ambient animation.
    Frame,
    /// Next frame at 60 fps. Only for short movement that follows the user.
    Smooth,
}
impl Wake {
    pub fn after(cx: &Cx, delay: Duration) -> Self { Self::At(cx.now + delay) }
    /// The sooner of two answers.
    pub fn or(self, other: Self) -> Self {
        let rank = |w: &Self| match w { Self::Smooth => 0, Self::Frame => 1, Self::At(_) => 2, Self::Idle => 3 };
        match (self, other) {
            (Self::At(a), Self::At(b)) => Self::At(a.min(b)),
            (a, b) => if rank(&a) <= rank(&b) { a } else { b },
        }
    }
}

/// Things that concern more than one component.
#[derive(Debug, Clone)]
pub enum Command {
    /// A click or hotkey. `trusted` is `cx.theme.trusted`; use `cx.run`.
    Run { action: Action, trusted: bool },
    /// The user wants the replacement Start menu opened or closed.
    ToggleStart,
    /// One of the window commands of `Action::System`, such as `nextLayout`.
    Arrange(String),
    ToggleWidget(String),
    ApplyTheme(String),
    NextTheme,
    EditMode(bool),
    Pause(bool),
    RestoreWindows,
    OpenStudio,
    Quit,
    /// Tell a connected studio.
    Notify(ipc::Event),
}

/// Why and where drawing is on hold.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Power { pub locked: bool, pub display_off: bool, pub user_paused: bool, pub on_battery: bool, pub battery_saver: bool, pub covered: Vec<bool> }

/// What a component can reach.
pub struct Cx {
    pub gfx: Rc<Gfx>,
    pub theme: Rc<ThemeCtx>,
    /// The primary monitor is always number 0.
    pub monitors: Rc<Vec<Monitor>>,
    pub power: Power,
    pub now: Instant,
    pub edit_mode: bool,
    pub placement: Placement,
    /// The hidden window that owns hotkeys and the tray icon.
    pub host_window: HWND,
    pub poster: Poster,
    commands: VecDeque<Command>,
    owners: HashMap<WindowId, usize>,
    redraw: Vec<bool>,
    current: usize,
}

impl Cx {
    pub fn create_window(&mut self, options: &WindowOptions) -> Result<SurfaceWindow> {
        let window = SurfaceWindow::new(self.gfx.clone(), options)?;
        self.owners.retain(|id, _| window::exists(*id));
        self.owners.insert(window.id(), self.current);
        Ok(window)
    }
    /// Asks for a `frame` call for this component in this turn of the loop.
    pub fn redraw(&mut self) { self.redraw[self.current] = true; }
    pub fn send(&mut self, command: Command) { self.commands.push_back(command); }
    /// Runs a theme's action, asking the user first where that is needed.
    pub fn run(&mut self, action: &Action) {
        let trusted = self.theme.trusted;
        if *action != Action::None { self.send(Command::Run { action: action.clone(), trusted }); }
    }
    /// Frame rate for ambient animation right now.
    pub fn fps(&self) -> u32 {
        let p = &self.theme.theme.performance;
        (if self.power.on_battery || self.power.battery_saver { p.battery_fps.min(p.max_fps) } else { p.max_fps }).clamp(1, 240)
    }
    /// Nobody can see this monitor's desktop, so do not animate on it.
    pub fn hidden(&self, monitor: usize) -> bool {
        self.asleep() || self.power.covered.get(monitor).copied().unwrap_or(false)
    }
    /// Battery saver is on: nothing should move, but what is on screen must
    /// still appear and clocks must still be right.
    pub fn saving(&self) -> bool { self.power.battery_saver && self.theme.theme.performance.pause_on_battery_saver }
    pub fn asleep(&self) -> bool { self.power.locked || self.power.display_off || self.power.user_paused }
    pub fn monitor_at(&self, x: i32, y: i32) -> &Monitor { self.monitors.iter().find(|m| m.rect.contains(x, y)).unwrap_or(&self.monitors[0]) }
}

/// What the engine may do about where widgets are.
#[derive(Debug, Clone, Default)]
pub struct Placement {
    /// The theme was made elsewhere, so widgets may move a little to fit here.
    pub flexible: bool,
    /// Widgets the user put in their place on the desktop. Those stay there.
    pub placed: Vec<String>,
}

/// Messages to this name reach the `Controller`.
pub const RUNTIME: &str = "runtime";

type Parcel = (Option<&'static str>, Box<dyn Any + Send>);

/// Sends results from other threads to the UI thread.
#[derive(Clone)]
pub struct Poster { queue: mpsc::Sender<Parcel>, wake: Arc<OwnedEvent> }
impl Poster {
    /// Calls `on_message` of the component with this name.
    pub fn to(&self, component: &'static str, message: impl Any + Send) { self.send(Some(component), Box::new(message)); }
    /// Goes to the `Controller`.
    pub fn to_controller(&self, message: impl Any + Send) { self.send(None, Box::new(message)); }
    fn send(&self, to: Option<&'static str>, message: Box<dyn Any + Send>) {
        if self.queue.send((to, message)).is_ok() { unsafe { let _ = SetEvent(self.wake.0); } }
    }
}
struct OwnedEvent(HANDLE);
unsafe impl Send for OwnedEvent {}
unsafe impl Sync for OwnedEvent {}
impl Drop for OwnedEvent { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

/// The part of the program that owns the host: tray, IPC, applying themes.
pub trait Controller {
    fn on_command(&mut self, host: &mut Host, command: Command);
    fn on_message(&mut self, host: &mut Host, message: Box<dyn Any + Send>);
    fn on_system(&mut self, host: &mut Host, event: &SystemEvent);
    /// Called once per loop turn before frames, to update `cx.power`. Returns
    /// when it wants to look again even if nothing else happens.
    fn before_frames(&mut self, _host: &mut Host) -> Option<Instant> { None }
}

struct Part { component: Box<dyn Component>, due: Option<Instant>, spent: Duration, started: bool }

pub struct Host {
    pub cx: Cx,
    parts: Vec<Part>,
    inbox: mpsc::Receiver<Parcel>,
    frame_timer: HANDLE,
    slow_timer: HANDLE,
    epoch: Instant,
    pub frames: u64,
    /// Times the loop woke up; the number that decides battery life.
    pub wakeups: u64,
    quit: bool,
    was_asleep: bool,
}

impl Host {
    pub fn new(components: Vec<Box<dyn Component>>) -> Result<Self> {
        let (queue, inbox) = mpsc::channel();
        let (wake, frame_timer, slow_timer) = unsafe {
            (CreateEventW(None, false, false, None)?,
             CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)
                 .or_else(|_| CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0))?,
             CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0)?)
        };
        let now = Instant::now();
        let cx = Cx { gfx: Rc::new(Gfx::new()?), theme: Rc::default(), monitors: Rc::new(super::monitors()), power: Power::default(), now, edit_mode: false, placement: Placement::default(),
            host_window: system_window::create()?, poster: Poster { queue, wake: Arc::new(OwnedEvent(wake)) }, commands: VecDeque::new(), owners: HashMap::new(),
            redraw: vec![false; components.len()], current: 0 };
        let parts = components.into_iter().map(|component| Part { component, due: None, spent: Duration::ZERO, started: false }).collect();
        Ok(Self { cx, parts, inbox, frame_timer, slow_timer, epoch: now, frames: 0, wakeups: 0, quit: false, was_asleep: false })
    }

    /// Shows a theme in every component.
    pub fn set_theme(&mut self, theme: ThemeCtx) {
        // The studio previews every change of a slider; keep what is loaded then.
        let same = self.cx.theme.root == theme.root && self.cx.theme.theme.meta.id == theme.theme.meta.id;
        if !same {
            self.cx.gfx.images.clear();
            self.cx.gfx.fonts.load_theme(&self.cx.gfx.dwrite, &theme.root);
        }
        self.cx.gfx.formats.borrow_mut().clear();
        self.cx.theme = Rc::new(theme);
        self.apply_all();
    }

    pub fn apply_all(&mut self) {
        self.cx.now = Instant::now();
        for i in 0..self.parts.len() {
            self.with(i, |c, cx, started| {
                if !*started { c.start(cx)?; *started = true; }
                c.apply(cx)
            });
            self.cx.redraw[i] = true;
        }
        self.cx.gfx.flush();
    }

    /// Runs one component; an error is logged and stays inside it.
    fn with(&mut self, i: usize, run: impl FnOnce(&mut dyn Component, &mut Cx, &mut bool) -> Result<()>) {
        self.cx.current = i;
        let part = &mut self.parts[i];
        let begin = Instant::now();
        if let Err(e) = run(part.component.as_mut(), &mut self.cx, &mut part.started) {
            crate::log!("{}: {e:#}", part.component.name());
            self.cx.gfx.note_error(&e);
        }
        part.spent += begin.elapsed();
    }

    pub fn redraw_all(&mut self) { self.cx.redraw.fill(true); }
    /// Milliseconds spent since the last call, per widget and per other part.
    pub fn take_costs(&mut self) -> Vec<(String, f32)> {
        self.parts.iter_mut().flat_map(|p| {
            let own = (p.component.name().to_string(), std::mem::take(&mut p.spent).as_secs_f32() * 1000.0);
            let mut parts = p.component.costs();
            if parts.is_empty() { parts.push(own); }
            parts
        }).collect()
    }
    pub fn quit(&mut self) { self.quit = true; }

    pub fn run(&mut self, controller: &mut dyn Controller) -> Result<()> {
        while !self.quit {
            self.wakeups += 1;
            self.cx.now = Instant::now();
            self.pump_messages();
            while let Some((id, event)) = window::next_event() {
                if let Some(&i) = self.cx.owners.get(&id) {
                    if event == WindowEvent::Destroyed { self.cx.owners.remove(&id); }
                    self.with(i, |c, cx, _| { c.on_window(cx, id, &event); Ok(()) });
                }
            }
            while let Some(event) = system_window::next_event() {
                if event == SystemEvent::DisplaysChanged { self.cx.monitors = Rc::new(super::monitors()); }
                controller.on_system(self, &event);
                for i in 0..self.parts.len() { self.with(i, |c, cx, _| { c.on_system(cx, &event); Ok(()) }); }
                if event == SystemEvent::ForegroundChanged { self.follow_desktop(); }
                if event == SystemEvent::DisplaysChanged { self.apply_all(); }
            }
            while let Ok((to, message)) = self.inbox.try_recv() {
                match to {
                    None | Some(RUNTIME) => controller.on_message(self, message),
                    Some(name) => if let Some(i) = self.parts.iter().position(|p| p.component.name() == name) {
                        self.with(i, |c, cx, _| { c.on_message(cx, message); Ok(()) });
                    },
                }
            }
            while let Some(command) = self.cx.commands.pop_front() {
                for i in 0..self.parts.len() { self.with(i, |c, cx, _| { c.on_command(cx, &command); Ok(()) }); }
                controller.on_command(self, command);
            }
            let look_again = controller.before_frames(self);
            self.draw_due();
            self.cx.gfx.flush();
            if self.cx.gfx.is_lost() { self.rebuild_device(); }
            if !self.quit { self.wait(look_again); }
        }
        self.stop_all();
        Ok(())
    }

    pub fn stop_all(&mut self) {
        for i in (0..self.parts.len()).rev() { self.with(i, |c, cx, started| { if std::mem::take(started) { c.stop(cx); } Ok(()) }); }
        self.cx.gfx.flush();
    }

    fn pump_messages(&mut self) {
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT { self.quit = true; }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn draw_due(&mut self) {
        let asleep = self.cx.asleep();
        if std::mem::replace(&mut self.was_asleep, asleep) && !asleep { self.redraw_all(); }
        if asleep { return; }
        self.cx.now = Instant::now();
        for i in 0..self.parts.len() {
            // Half a millisecond early is on time; it saves a second wake-up.
            let due = self.parts[i].due.is_some_and(|t| t <= self.cx.now + Duration::from_micros(500));
            if !std::mem::take(&mut self.cx.redraw[i]) && !due { continue; }
            if !self.parts[i].started { continue; }
            let mut wake = Wake::Idle;
            self.with(i, |c, cx, _| { wake = c.frame(cx); Ok(()) });
            self.frames += 1;
            self.parts[i].due = match wake {
                Wake::Idle => None,
                Wake::At(t) => Some(t),
                Wake::Frame => Some(self.next_beat(self.cx.fps())),
                Wake::Smooth => Some(self.next_beat(60)),
            };
        }
    }

    /// Frames sit on a shared grid, so several components share one wake-up.
    fn next_beat(&self, fps: u32) -> Instant {
        let step = Duration::from_secs(1) / fps;
        let beats = self.cx.now.duration_since(self.epoch).as_nanos() / step.as_nanos();
        self.epoch + Duration::from_nanos(((beats + 1) * step.as_nanos()) as u64)
    }

    fn wait(&mut self, look_again: Option<Instant>) {
        if self.cx.redraw.iter().any(|r| *r) && !self.cx.asleep() || !self.cx.commands.is_empty() { return; }
        let due = if self.cx.asleep() { None } else { self.parts.iter().filter_map(|p| p.due).min() };
        let next = due.into_iter().chain(look_again).min();
        unsafe {
            let mut handles = vec![self.cx.poster.wake.0];
            if let Some(next) = next {
                let left = next.saturating_duration_since(Instant::now());
                // Long waits may be up to 40 ms late, so Windows can group them.
                let (timer, slack) = if left > Duration::from_millis(400) { (self.slow_timer, 40) } else { (self.frame_timer, 0) };
                let ticks = -((left.as_nanos() / 100).max(1) as i64);
                let _ = SetWaitableTimerEx(timer, &ticks, 0, None, None, None, slack);
                handles.push(timer);
            }
            MsgWaitForMultipleObjectsEx(Some(&handles), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }

    /// Keeps desktop windows visible while the user looks at the bare desktop.
    fn follow_desktop(&mut self) {
        window::raise_desktop_windows(system_window::desktop_has_focus());
    }

    fn rebuild_device(&mut self) {
        crate::log!("graphics device lost, rebuilding");
        std::thread::sleep(Duration::from_millis(300));
        match Gfx::new() {
            Ok(gfx) => { self.cx.gfx = Rc::new(gfx); let root = self.cx.theme.root.clone(); self.cx.gfx.fonts.load_theme(&self.cx.gfx.dwrite, &root); self.apply_all(); }
            Err(e) => crate::log!("no graphics device yet: {e:#}"),
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.frame_timer);
            let _ = CloseHandle(self.slow_timer);
            let _ = DestroyWindow(self.cx.host_window);
        }
    }
}

/// A poster whose messages go nowhere, for tests.
#[cfg(test)]
pub fn test_poster() -> (Poster, impl Sized) {
    let (queue, inbox) = mpsc::channel();
    let wake = unsafe { CreateEventW(None, false, false, None) }.unwrap_or_default();
    (Poster { queue, wake: Arc::new(OwnedEvent(wake)) }, inbox)
}
