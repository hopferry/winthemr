//! Keeps maximised windows from covering the dock, the way Windows wants
//! toolbars to do it.
use crate::apps::message_window::MessageWindow;
use std::cell::Cell;
use windows::Win32::Foundation::{HWND, LRESULT, RECT};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;

const CALLBACK: u32 = WM_APP + 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppBarEvent {
    /// The taskbar or another toolbar moved: reserve again.
    Moved,
    /// A full-screen app opened (true) or closed (false).
    FullScreen(bool),
}

pub struct AppBar {
    window: MessageWindow,
    reserved: Cell<Option<(u32, RECT)>>,
}

impl AppBar {
    pub fn new(on_event: impl Fn(AppBarEvent) + 'static) -> windows::core::Result<Self> {
        let window = MessageWindow::new(move |_, msg, code, value| {
            if msg != CALLBACK {
                return None;
            }
            match code.0 as u32 {
                ABN_POSCHANGED => on_event(AppBarEvent::Moved),
                ABN_FULLSCREENAPP => on_event(AppBarEvent::FullScreen(value.0 != 0)),
                _ => {}
            }
            Some(LRESULT(0))
        })?;
        let mut data = message(window.0);
        data.uCallbackMessage = CALLBACK;
        unsafe { SHAppBarMessage(ABM_NEW, &mut data) };
        Ok(Self { window, reserved: Cell::new(None) })
    }

    /// Reserves `thickness` pixels at an edge of `monitor`, after whatever is
    /// there already, and returns the strip Windows granted.
    pub fn reserve(&self, edge: &str, thickness: i32, monitor: RECT) -> RECT {
        let mut data = message(self.window.0);
        data.uEdge = match edge {
            "top" => ABE_TOP,
            "left" => ABE_LEFT,
            "right" => ABE_RIGHT,
            _ => ABE_BOTTOM,
        };
        data.rc = strip(data.uEdge, thickness, monitor);
        unsafe { SHAppBarMessage(ABM_QUERYPOS, &mut data) };
        // Windows moved the outer edge; keep the thickness.
        data.rc = strip(data.uEdge, thickness, data.rc);
        // Setting an unchanged position would notify everyone, us included.
        if self.reserved.get() != Some((data.uEdge, data.rc)) {
            unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
            self.reserved.set(Some((data.uEdge, data.rc)));
        }
        data.rc
    }
}

impl Drop for AppBar {
    fn drop(&mut self) {
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut message(self.window.0)) };
    }
}

fn message(hwnd: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: hwnd, ..Default::default() }
}

fn strip(edge: u32, thickness: i32, area: RECT) -> RECT {
    match edge {
        ABE_TOP => RECT { bottom: area.top + thickness, ..area },
        ABE_LEFT => RECT { right: area.left + thickness, ..area },
        ABE_RIGHT => RECT { left: area.right - thickness, ..area },
        _ => RECT { top: area.bottom - thickness, ..area },
    }
}
