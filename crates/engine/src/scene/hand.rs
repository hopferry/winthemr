//! The pointer on the stage, without a system-wide hook.
//!
//! The wallpaper lies behind the desktop icons and never gets clicks. While
//! the pointer is over something that reacts, a small invisible window lies
//! under the pointer and takes the click. It is only there while the bare
//! desktop is under the pointer, no icon is and no button is down, so icons,
//! menus and drag-select work as always.
use super::Seat;
use crate::{fx::raw_mouse::RawMouse, render::*, widgets::icons};
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::{HWND, POINT}, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

/// Sent when the mouse moved after a rest.
pub struct Moved;

/// How large the window under the pointer is, in DIPs.
const GATE: f32 = 24.0;
/// A hand may shake this much during a click, in DIPs.
const SLOP: f32 = 4.0;
/// After this without movement the mouse is only listened to.
const REST: Duration = Duration::from_millis(120);
/// While the pointer is busy elsewhere, it is looked at this often.
const ELSEWHERE: Duration = Duration::from_millis(120);
/// Icons may have been moved since they were last looked at.
const ICONS_STALE: Duration = Duration::from_secs(4);

#[derive(Default)]
pub struct Hand {
    gate: Option<SurfaceWindow>,
    mouse: Option<RawMouse>,
    at: (i32, i32),
    moved: Option<Instant>,
    /// Where the desktop icons are; unknown at first, and then nothing is
    /// taken away from them.
    icons: Option<Vec<RectI>>,
    looked: Option<Instant>,
    over_desktop: bool,
    /// The seat where the button went down on something.
    pressed: Option<usize>,
    /// The desktop is answering a right click.
    aside: Option<Instant>,
    /// For tests: WINTHEMR_TRACE_SCENES says in the log what the pointer finds.
    trace: bool,
}

/// Mouse or touch on the desktop itself, or on our window above it.
fn desktop_under(at: (i32, i32), gate: Option<HWND>) -> Option<HWND> {
    unsafe {
        let mut under = WindowFromPoint(POINT { x: at.0, y: at.1 });
        if Some(under) == gate {
            // What would be there without it: the next visible window below.
            loop {
                under = GetWindow(under, GW_HWNDNEXT).ok()?;
                let mut r = Default::default();
                let style = WINDOW_EX_STYLE(GetWindowLongPtrW(under, GWL_EXSTYLE) as u32);
                if IsWindowVisible(under).as_bool() && !style.contains(WS_EX_TRANSPARENT) && GetWindowRect(under, &mut r).is_ok() && RectI::from(r).contains(at.0, at.1) { break; }
            }
        }
        let root = GetAncestor(under, GA_ROOT);
        matches!(class_name(root).as_str(), "Progman" | "WorkerW").then_some(root)
    }
}
fn pointer() -> Option<(i32, i32)> { let mut p = POINT::default(); unsafe { GetCursorPos(&mut p) }.ok().map(|()| (p.x, p.y)) }
fn any_button_down() -> bool { [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(i32::from(k.0)) } < 0) }

impl Hand {
    pub fn owns(&self, window: WindowId) -> bool { self.gate.as_ref().is_some_and(|g| g.id() == window) }
    pub fn found_icons(&mut self, icons: Vec<RectI>) { self.icons = Some(icons); }
    pub fn is_holding(&self) -> bool { self.pressed.is_some() }

    /// Lets go of everything, for example before the scene is replaced.
    pub fn stop(&mut self) { *self = Self::default(); }

    /// Nobody can see a scene that reacts.
    pub fn sleep(&mut self) {
        if let Some(m) = &self.mouse { m.ignore(); }
        self.close_gate();
        self.pressed = None;
        self.over_desktop = false;
    }
    fn close_gate(&self) { if let Some(g) = &self.gate { if g.is_visible() { g.hide(); } } }

    /// Looks at the pointer and tells the scenes. Returns when to look again.
    pub fn look(&mut self, cx: &mut Cx, seats: &[Seat]) -> Wake {
        if self.mouse.is_none() {
            let poster = cx.poster.clone();
            match RawMouse::new(move |_| poster.to(super::OWNER, Moved)) { Ok(m) => { self.mouse = Some(m); self.trace = std::env::var_os("WINTHEMR_TRACE_SCENES").is_some(); } Err(e) => { crate::log!("scene pointer: {}", e.message()); return Wake::Idle; } }
        }
        let at = pointer().unwrap_or(self.at);
        if at != self.at { self.moved = Some(cx.now); }
        self.at = at;
        if let Some(seat) = self.pressed.and_then(|i| seats.get(i)) {
            // The button may have been let go where nobody told us.
            if unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) } < 0 {
                let p = seat.to_stage(at);
                let mut show = seat.show.borrow_mut();
                show.pointer = Some(p);
                show.drag(p, cx.now, SLOP / seat.layout.k.0);
                return Wake::Smooth;
            }
            self.let_go(cx, seats, at);
        }
        let moving = self.moved.is_some_and(|m| cx.now < m + REST);
        let desktop = desktop_under(at, self.gate.as_ref().map(|g| g.hwnd));
        let seat = desktop.and_then(|_| seats.iter().find(|s| s.awake && s.rect.contains(at.0, at.1)));
        let arrived = !std::mem::replace(&mut self.over_desktop, seat.is_some()) && seat.is_some();
        let Some((seat, desktop)) = seat.zip(desktop) else {
            self.close_gate();
            if self.trace { crate::log!("scene pointer: {at:?} is over something else"); }
            for s in seats { s.show.borrow_mut().stage.hover(None); }
            if moving { return Wake::At(cx.now + ELSEWHERE); }
            if let Some(m) = &self.mouse { m.listen(); }
            return Wake::Idle;
        };
        if self.icons.is_none() && self.looked.is_none() || arrived && self.looked.is_none_or(|t| cx.now > t + ICONS_STALE) {
            self.looked = Some(cx.now);
            icons::look_for(super::OWNER, &cx.poster, &[0]);
        }
        let p = seat.to_stage(at);
        let free = self.icons.as_ref().is_some_and(|all| !all.iter().any(|r| r.contains(at.0, at.1))) && !any_button_down() && self.aside.is_none_or(|t| cx.now > t);
        let hit = if free { seat.hit(p) } else { None };
        if self.trace { crate::log!("scene pointer: {at:?} stage {p:?} icons {:?} free {free} hit {hit:?}", self.icons.as_ref().map(Vec::len)); }
        for s in seats.iter().filter(|s| !std::rc::Rc::ptr_eq(&s.show, &seat.show)) { s.show.borrow_mut().stage.hover(None); }
        {
            let mut show = seat.show.borrow_mut();
            show.pointer = Some(p);
            show.stage.hover(hit);
        }
        if hit.is_some() { if let Err(e) = self.open_gate(cx, seat, desktop, at) { crate::log!("scene pointer: {e:#}"); } } else { self.close_gate(); }
        if moving || self.aside.is_some_and(|t| cx.now <= t) { return Wake::Smooth; }
        if let Some(m) = &self.mouse { m.listen(); }
        Wake::Idle
    }

    /// Puts the window right above the desktop and below everything else.
    fn open_gate(&mut self, cx: &mut Cx, seat: &Seat, desktop: HWND, at: (i32, i32)) -> anyhow::Result<()> {
        let size = (GATE * seat.scale) as i32;
        let rect = RectI::new(at.0 - size / 2, at.1 - size / 2, size, size);
        if self.gate.as_ref().is_none_or(|g| !g.belongs_to(&cx.gfx)) {
            let gate = cx.create_window(&WindowOptions { name: "WinThemr Scene Input", rect, ..Default::default() })?;
            gate.set_cursor(Cursor::Hand);
            self.gate = Some(gate);
        }
        let Some(gate) = &self.gate else { return Ok(()) };
        gate.set_rect(rect);
        unsafe {
            let above = GetWindow(desktop, GW_HWNDPREV).ok();
            if gate.is_visible() && above == Some(gate.hwnd) { return Ok(()); }
            // Behind a window that is always on top, ours would become one too.
            let after = above.filter(|w| *w != gate.hwnd && !WINDOW_EX_STYLE(GetWindowLongPtrW(*w, GWL_EXSTYLE) as u32).contains(WS_EX_TOPMOST)).unwrap_or(HWND_NOTOPMOST);
            SetWindowPos(gate.hwnd, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW)?;
        }
        Ok(())
    }

    pub fn on_window(&mut self, cx: &mut Cx, seats: &[Seat], event: &WindowEvent) {
        if self.trace { crate::log!("scene pointer: {event:?}"); }
        cx.redraw();
        match *event {
            WindowEvent::MouseDown { button: Button::Left, x, y, .. } => {
                let Some(gate) = &self.gate else { return };
                // Where the click was, not where the pointer is by now.
                let (r, k) = (gate.rect(), gate.scale());
                let at = (r.x + (x * k) as i32, r.y + (y * k) as i32);
                let Some(i) = seats.iter().position(|s| s.awake && s.rect.contains(at.0, at.1)) else { return };
                let p = seats[i].to_stage(at);
                // It may have walked on in the last moment; then it still counts.
                let Some(uid) = seats[i].hit(p).or(seats[i].show.borrow().stage.hovered()) else { return };
                seats[i].show.borrow_mut().press(uid, p, cx.now);
                self.pressed = Some(i);
            }
            WindowEvent::MouseUp { button: Button::Left, .. } => self.let_go(cx, seats, pointer().unwrap_or(self.at)),
            // The desktop's own menu, as everywhere else on it.
            WindowEvent::MouseUp { button: Button::Right, .. } if self.pressed.is_none() => {
                self.close_gate();
                self.aside = Some(cx.now + Duration::from_millis(300));
                let click = [MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP].map(|what| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: what, ..Default::default() } } });
                unsafe { SendInput(&click, size_of::<INPUT>() as i32); }
            }
            WindowEvent::CaptureLost => if let Some(s) = self.pressed.take().and_then(|i| seats.get(i)) { s.show.borrow_mut().stage.cancel(); },
            WindowEvent::Destroyed => { self.gate = None; self.pressed = None; }
            _ => {}
        }
    }

    fn let_go(&mut self, cx: &mut Cx, seats: &[Seat], at: (i32, i32)) {
        let Some(seat) = self.pressed.take().and_then(|i| seats.get(i)) else { return };
        let action = seat.show.borrow_mut().release(seat.to_stage(at), cx.now);
        if let Some(a) = action { cx.run(&a); }
    }
}
