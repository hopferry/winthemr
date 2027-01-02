//! Holds everything together: the studio's requests, the tray icon, hotkeys,
//! saved state and going back to normal Windows.
mod actions;
mod daynight;
mod early;
mod hook;
mod power;
pub mod repair;
pub mod state;
mod stats;
mod tray;
pub mod watchdog;
pub mod whole;
mod work;

use crate::{ipc::{Answerer, Call, Server}, render::*, trust};
use anyhow::{bail, Result};
use state::State;
use std::{any::Any, path::{Path, PathBuf}, time::{Duration, Instant}};
use tray::{Choice, Tray};
use work::{Job, Worker};
use windows::{
    core::w,
    Win32::{Foundation::CloseHandle, System::{Recovery::{RegisterApplicationRestart, RESTART_NO_PATCH, RESTART_NO_REBOOT}, Threading::{GetExitCodeProcess, OpenProcess, WaitForSingleObject, INFINITE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE}}, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}},
};
use winthemr_theme::{ipc::{Event, Request, Response, Stats, WidgetCost}, Theme};

const PANIC_KEY: i32 = 1;
/// Running this long means the start went well.
const SETTLED: Duration = Duration::from_secs(60);

pub struct Runtime {
    state: State,
    tray: Tray,
    work: Worker,
    server: Option<Server>,
    meter: stats::Meter,
    began: Instant,
    settled: bool,
    looked: Option<Instant>,
    /// A preview is showing instead of the applied theme.
    previewing: bool,
    clock: daynight::Clock,
    /// Changes to Windows that are still on their way.
    pending: usize,
    /// Quit as soon as Windows is as it was.
    leaving: bool,
}

/// The slow part of applying or restoring finished.
struct Done { warnings: Vec<String>, failed: bool, answer: Option<Answerer> }

/// Runs the engine until it is told to quit. `bring_back` puts a look on again
/// that was put away when the engine ended.
pub fn run(components: Vec<Box<dyn Component>>, bring_back: bool) -> Result<()> {
    drop(whole::Turn::take());
    let mut state = State::load();
    let looping = state.begin(state::unix_now());
    if looping { state.rest(); } else if bring_back { state.wake(); }
    state.meet(env!("CARGO_PKG_VERSION"));
    state.save();
    let mut host = Host::new(components)?;
    let window = host.cx.host_window;
    unsafe {
        if RegisterHotKey(Some(window), PANIC_KEY, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, u32::from(b'Z')).is_err() { crate::log!("Ctrl+Alt+Shift+Z is taken by another program"); }
        // Windows starts the engine again after a crash or a hang.
        let _ = RegisterApplicationRestart(w!("run"), RESTART_NO_PATCH | RESTART_NO_REBOOT);
    }
    let server = Server::start(host.cx.poster.clone()).inspect_err(|e| crate::log!("ipc: {e:#}")).ok();
    let mut runtime = Runtime { state, tray: Tray::new(window), work: Worker::new(), server, meter: stats::Meter::new(), began: Instant::now(), settled: false, looked: None, previewing: false, clock: daynight::Clock::new(), pending: 0, leaving: false };
    power::read_battery(&mut host.cx.power);
    if looping {
        crate::log!("three bad starts in a row, starting without a theme");
        runtime.tray.say("WinThemr is resting", "It stopped several times, so your theme is switched off. Open WinThemr to pick one again.");
        runtime.put_back(&host, None);
    } else if let Some(theme) = runtime.state.theme.clone() {
        // The PC may have been off when the other side was due.
        let side = runtime.clock.side(&theme);
        if side != runtime.state.night { (runtime.state.night, runtime.state.unfinished) = (side, true); runtime.state.save(); }
        let context = runtime.look(side, false);
        host.cx.placement = Placement { flexible: !state::is_mine(&runtime.state.root), placed: runtime.state.placed.clone() };
        let shown = context.clone();
        host.set_theme(context);
        whole::arm();
        whole::watch();
        early::set(true);
        if runtime.state.unfinished { runtime.change(&host, shown, true, None); } else { runtime.work.add(Job::Resume(shown)); }
    } else if still_changed() {
        crate::log!("no look is on, but some of its settings are; putting them back");
        runtime.put_back(&host, None);
    }
    watchdog::start(window);
    crate::log!("engine {} ready, {} rendering", env!("CARGO_PKG_VERSION"), if host.cx.gfx.software { "software" } else { "hardware" });
    host.run(&mut runtime)?;
    runtime.state.is_fine();
    Ok(())
}

impl Runtime {
    /// The applied theme as it is by day or by night. `soft` when it is there
    /// already and only the time is new.
    fn look(&self, night: Option<bool>, soft: bool) -> ThemeCtx {
        let theme = self.state.theme.clone().unwrap_or_default();
        side_of(&theme, &self.state.root, night, soft)
    }

    fn show(&mut self, host: &mut Host, context: ThemeCtx) -> ThemeCtx {
        // Paused, a new theme would not even appear.
        host.cx.power.user_paused = false;
        host.cx.placement = Placement { flexible: !state::is_mine(&context.root), placed: if self.previewing { vec![] } else { self.state.placed.clone() } };
        host.set_theme(context.clone());
        self.looked = None;
        context
    }

    /// Shows the theme at once; Windows settings follow on another thread.
    fn apply(&mut self, host: &mut Host, theme: Theme, root: PathBuf, answer: Option<Answerer>) {
        (self.previewing, self.leaving) = (false, false);
        let before = dark_mode(&self.state.side());
        if self.state.theme.as_ref().is_none_or(|t| t.meta.id != theme.meta.id) { self.state.placed.clear(); }
        self.state.theme = Some(theme.clone());
        self.state.root = root.clone();
        self.state.night = self.clock.side(&theme);
        self.clock.look_again();
        (self.state.resting, self.state.unfinished) = (None, true);
        self.state.save();
        whole::arm();
        whole::watch();
        early::set(true);
        let context = self.look(self.state.night, false);
        let colors_change = dark_mode(&context.theme) != before;
        let context = self.show(host, context);
        self.change(host, context, colors_change, answer);
    }

    fn change(&mut self, host: &Host, theme: ThemeCtx, colors_change: bool, answer: Option<Answerer>) {
        self.pending += 1;
        self.work.add(Job::Apply { theme, colors_change, poster: host.cx.poster.clone(), answer });
    }
    fn put_back(&mut self, host: &Host, answer: Option<Answerer>) {
        self.pending += 1;
        self.work.add(Job::Restore { poster: host.cx.poster.clone(), answer });
    }
    /// Windows matches the look now, or has nothing of it left.
    fn settled(&mut self, host: &mut Host) {
        self.pending = self.pending.saturating_sub(1);
        if self.pending > 0 { return; }
        if std::mem::take(&mut self.state.unfinished) { self.state.save(); }
        if self.state.theme.is_none() && !still_changed() {
            whole::disarm();
            // A look that only rests comes back with the next start.
            if self.state.resting.is_none() { early::set(false); }
        }
        if self.leaving { host.quit(); }
    }

    /// Ends the engine and takes the whole look with it. It comes back with
    /// the next start.
    fn leave(&mut self, host: &mut Host) {
        self.leaving = true;
        let had_look = self.state.rest();
        self.state.save();
        if !had_look && !std::mem::take(&mut self.previewing) && !still_changed() && self.pending == 0 { return host.quit(); }
        self.previewing = false;
        self.show(host, state::context(Theme::default(), Path::new("")));
        self.put_back(host, None);
    }

    fn apply_named(&mut self, host: &mut Host, name: &str) {
        match state::named(name) {
            Ok((theme, root)) => self.apply(host, theme, root, None),
            Err(e) => self.tray.say("That theme is missing", &format!("{e:#}")),
        }
    }

    fn preview(&mut self, host: &mut Host, theme: &Theme, root: &Path, night: Option<bool>) {
        self.previewing = true;
        let night = night.or_else(|| self.clock.side(theme));
        let context = self.show(host, side_of(theme, root, night, false));
        self.work.add(Job::Style(context));
    }

    fn restore(&mut self, host: &mut Host, answer: Option<Answerer>) {
        self.previewing = false;
        self.state.forget();
        self.state.save();
        self.show(host, state::context(Theme::default(), Path::new("")));
        self.put_back(host, answer);
    }

    fn request(&mut self, host: &mut Host, call: Call) {
        let answer = call.answer;
        match call.request {
            Request::Ping => answer.send(Response::Pong { version: env!("CARGO_PKG_VERSION").into() }),
            Request::Preview { theme, root, night, .. } => { self.preview(host, &theme, Path::new(&root), night); answer.send(Response::Ok); }
            Request::Apply { theme, root } => self.apply(host, *theme, root.into(), Some(answer)),
            Request::CancelPreview => {
                if std::mem::take(&mut self.previewing) {
                    let context = self.show(host, self.look(self.state.night, false));
                    self.work.add(Job::Style(context));
                }
                answer.send(Response::Ok);
            }
            Request::RestoreWindows => self.restore(host, Some(answer)),
            Request::EditMode { on } => { host.cx.send(Command::EditMode(on)); answer.send(Response::Ok); }
            Request::Pause { on } => { host.cx.send(Command::Pause(on)); answer.send(Response::Ok); }
            Request::Stats => answer.send(Response::Stats(self.stats(host))),
            Request::Sound { volume, muted } => {
                let now = if volume.is_none() && muted.is_none() { crate::rules::person() } else { crate::rules::set_person(|p| { p.volume = volume.unwrap_or(p.volume); p.muted = muted.unwrap_or(p.muted); }) };
                answer.send(Response::Sound { volume: now.volume, muted: now.muted });
            }
            Request::TrySound { asset, root, volume } => { crate::rules::try_sound(root.into(), &asset, volume); answer.send(Response::Ok); }
            Request::Sun { city } => self.sun(host, city, answer),
            Request::Quit => { answer.send(Response::Ok); host.quit(); }
            Request::Leave => { answer.send(Response::Ok); self.leave(host); }
        }
    }

    fn stats(&mut self, host: &mut Host) -> Stats {
        let seconds = self.meter.seconds();
        let (cpu_percent, fps) = self.meter.read(host.frames);
        let widgets = host.take_costs().into_iter().map(|(id, ms)| WidgetCost { id, ms_per_second: ms / seconds }).collect();
        Stats { cpu_percent, memory_mb: stats::private_memory_mb(), fps, paused: host.cx.asleep(), hook_active: hook::is_active(), widgets }
    }

    fn look_for_cover(&mut self, host: &mut Host) {
        self.looked = Some(host.cx.now);
        let covered = power::covered(&host.cx.monitors, &host.cx.theme.theme.performance);
        if covered != host.cx.power.covered { host.cx.power.covered = covered; host.redraw_all(); }
    }
}

impl Controller for Runtime {
    fn on_command(&mut self, host: &mut Host, command: Command) {
        match command {
            Command::Run { action, trusted } => actions::run(host, action, trusted),
            Command::ApplyTheme(id) => self.apply_named(host, &id),
            Command::NextTheme => match state::next_after(&host.cx.theme.theme.meta.id) { Some(id) => self.apply_named(host, &id), None => self.tray.say("No other themes yet", "Make one in WinThemr or import a .winthemr file.") },
            Command::Pause(on) => { host.cx.power.user_paused = on; host.redraw_all(); }
            Command::RestoreWindows => self.restore(host, None),
            Command::OpenStudio => open_studio(),
            Command::Quit => self.leave(host),
            Command::Notify(event) => {
                if let Event::WidgetMoved { id, x, y, scale, .. } = &event {
                    // Remember the new place even when no studio is open.
                    let place = |theme: &mut Theme| for w in theme.widgets.iter_mut().filter(|w| w.id == *id) { (w.x, w.y, w.scale) = (*x, *y, *scale); };
                    let mut now = (*host.cx.theme).clone();
                    place(&mut now.theme);
                    let placed = &mut host.cx.placement.placed;
                    if !placed.contains(id) { placed.push(id.clone()); }
                    host.cx.theme = std::rc::Rc::new(now);
                    if !self.previewing { if let Some(t) = &mut self.state.theme { place(t); self.state.placed.clone_from(placed); self.state.save(); } }
                }
                if let Some(s) = &self.server { s.notify(&event); }
            }
            // The widgets, the Start menu and the window layouts listen to these themselves.
            Command::Arrange(_) | Command::EditMode(_) | Command::ToggleWidget(_) | Command::ToggleStart => {}
        }
    }

    fn on_message(&mut self, host: &mut Host, message: Box<dyn Any + Send>) {
        let message = match message.downcast::<Call>() { Ok(call) => return self.request(host, *call), Err(m) => m };
        let message = match message.downcast::<Done>() {
            Ok(done) => {
                for w in &done.warnings { crate::log!("apply: {w}"); }
                if let Some(answer) = done.answer { answer.send(if done.failed { Response::Error { message: done.warnings.join("\n") } } else { Response::Applied { warnings: done.warnings } }); }
                self.settled(host);
                return;
            }
            Err(m) => m,
        };
        let message = match message.downcast::<daynight::Found>() { Ok(found) => return self.found(*found), Err(m) => m };
        if let Some(a) = message.downcast_ref::<trust::Answer>() { return actions::allowed(a); }
        if let Some(crate::apps::menu::Picked(Some(choice))) = message.downcast_ref::<crate::apps::menu::Picked<Choice>>() {
            if let Choice::Mute(on) = choice { crate::rules::set_person(|p| p.muted = *on); return; }
            host.cx.send(match choice {
                Choice::Studio => Command::OpenStudio, Choice::Pause(on) => Command::Pause(*on), Choice::NextTheme => Command::NextTheme,
                Choice::Edit(on) => Command::EditMode(*on), Choice::Restore => Command::RestoreWindows, Choice::Quit => Command::Quit, Choice::Mute(_) => return,
                Choice::Repair => return start_repair(),
            });
        }
    }

    fn on_system(&mut self, host: &mut Host, event: &SystemEvent) {
        let power = &mut host.cx.power;
        match event {
            SystemEvent::Locked(on) => { power.locked = *on; self.clock.look_again(); }
            SystemEvent::Awake | SystemEvent::ClockChanged => self.clock.look_again(),
            SystemEvent::DisplayOff(off) => power.display_off = *off,
            SystemEvent::PowerChanged => { power::read_battery(power); host.redraw_all(); }
            SystemEvent::ForegroundChanged | SystemEvent::DisplaysChanged => {
                self.looked = None;
                self.clock.new_front();
                if *event == SystemEvent::DisplaysChanged { hook::screens_changed(); }
            }
            SystemEvent::ExplorerRestarted => { self.tray.add(); self.looked = None; }
            SystemEvent::Hotkey(PANIC_KEY) => { self.restore(host, None); self.tray.say("Back to normal", "Everything WinThemr changed has been undone."); }
            SystemEvent::Tray { message, x, y } => match *message {
                WM_CONTEXTMENU => self.tray.menu(&host.cx.poster, (*x, *y), power.user_paused, host.cx.edit_mode, crate::rules::person().muted),
                // NIN_SELECT: a click, or Enter on the focused icon.
                WM_USER => open_studio(),
                _ => {}
            },
            SystemEvent::SessionEnding => { hook::signing_out(); host.quit(); }
            _ => {}
        }
    }

    fn before_frames(&mut self, host: &mut Host) -> Option<Instant> {
        let now = host.cx.now;
        // Maximising the window in front sends no event, so look again when the
        // loop is awake anyway, and once a second while something is hidden.
        if self.looked.is_none_or(|t| now - t >= Duration::from_secs(1)) { self.look_for_cover(host); }
        if !self.settled && self.began.elapsed() >= SETTLED { self.settled = true; self.state.is_fine(); host.cx.gfx.trim(); }
        let turn = self.keep_time(host);
        let settle = (!self.settled).then(|| self.began + SETTLED);
        let hidden = host.cx.power.covered.iter().any(|c| *c) && !host.cx.asleep();
        settle.into_iter().chain(turn).chain(hidden.then(|| now + Duration::from_secs(1))).min()
    }
}

/// One side of a theme, safe to show.
fn side_of(theme: &Theme, root: &Path, night: Option<bool>, soft: bool) -> ThemeCtx {
    let other_walls = theme.sides().is_some_and(|d| !d.other.wallpapers.is_empty() && (night == Some(true)) != (d.main == winthemr_theme::MainSide::Night));
    ThemeCtx { turn: Turn { other_walls, soft }, ..state::context(theme.side(night == Some(true)), root) }
}
fn dark_mode(t: &Theme) -> (Option<bool>, Option<bool>) { (t.windows.dark_system, t.windows.dark_apps) }

/// A program of its own: this one may have to be ended.
fn start_repair() {
    let started = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).arg("repair").spawn());
    if let Err(e) = started { crate::log!("repair: {e}"); }
}

/// Blocks until the process has ended, for at most ten seconds.
pub fn wait_for_end(id: u32) {
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, id) else { return };
        WaitForSingleObject(process, 10_000);
        let _ = CloseHandle(process);
    }
}
/// Blocks until the process has ended and returns its exit code.
fn wait_for(id: u32) -> Option<u32> {
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        WaitForSingleObject(process, INFINITE);
        let mut code = 0;
        let read = GetExitCodeProcess(process, &mut code);
        let _ = CloseHandle(process);
        read.ok().map(|()| code)
    }
}

fn open_studio() {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("WinThemr.exe"))).filter(|p| p.is_file());
    match beside { Some(path) => crate::apps::launch::open(&path.to_string_lossy()), None => crate::log!("WinThemr.exe is not next to the engine") }
}

/// Undoes everything without a running engine.
pub fn restore_offline() -> Result<String> {
    let mut state = State::load();
    state.forget();
    state.save();
    // Nothing is left to bring back, whatever happens to the settings.
    if let Err(e) = early::remove() { crate::log!("the quick start at sign-in is still there: {e:#}"); }
    let (notes, failed) = restore_everything();
    if failed { bail!(notes.join("\n")); }
    whole::disarm();
    Ok(notes.join("\n"))
}

/// The settings, and what an engine that crashed may have left behind.
fn restore_everything() -> (Vec<String>, bool) {
    crate::dwm::undo_all();
    crate::dock::taskbar::restore_leftover();
    restore_windows()
}

/// Only the settings, for when Explorer and Start are new and never had our style.
fn restore_settings(hook: Option<String>) -> (Vec<String>, bool) {
    let mut notes = winthemr_system::restore_windows();
    let failed = hook.is_some() || still_changed();
    notes.extend(hook);
    if failed && notes.is_empty() { notes.push("Some Windows settings could not be put back".into()); }
    (notes, failed)
}

/// Returns notes for the user, and whether something could not be put back.
fn restore_windows() -> (Vec<String>, bool) {
    restore_settings(hook::detach())
}

/// Whether the undo records still list settings WinThemr changed. Notes alone
/// do not tell: some only say that a choice of the user was kept.
fn still_changed() -> bool {
    let read = |name: &str| std::fs::read(winthemr_system::data_dir().join("restore").join(name)).ok().map(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
    match (read("journal.json"), read("original.json")) {
        (Some(Some(journal)), _) => journal["entries"].as_array().is_some_and(|e| !e.is_empty()),
        (Some(None), _) | (None, Some(None)) => true,
        (None, _) => false,
    }
}
