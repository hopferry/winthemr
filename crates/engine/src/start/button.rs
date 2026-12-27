//! Makes the real Start button open our Start, without touching Explorer: an
//! invisible window sits exactly on the button and takes its clicks.
use super::win_key::send_win_x;
use crate::apps::message_window::MessageWindow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LRESULT, RECT};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_AutomationIdPropertyId};
use windows::Win32::UI::WindowsAndMessaging::*;

const TIMER: usize = 1;

pub struct StartButton {
    window: MessageWindow,
    place: Rc<Cell<RECT>>,
}

impl StartButton {
    pub fn new(clicked: impl Fn() + 'static) -> windows::core::Result<Self> {
        let place = Rc::new(Cell::new(RECT::default()));
        let automation: RefCell<Option<IUIAutomation>> = RefCell::new(None);
        let found = place.clone();
        let window = MessageWindow::new(move |hwnd, msg, w, _| {
            match msg {
                // On release, like the real button, so the press cannot reach
                // the menu that just opened.
                WM_LBUTTONUP => clicked(),
                WM_RBUTTONUP => send_win_x(),
                WM_MOUSEACTIVATE => return Some(LRESULT(MA_NOACTIVATE as isize)),
                WM_TIMER if w.0 == TIMER => {
                    unsafe { let _ = KillTimer(Some(hwnd), TIMER); }
                    let mut automation = automation.borrow_mut();
                    if automation.is_none() { *automation = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok(); }
                    let rect = automation.as_ref().and_then(find_button).unwrap_or_default();
                    found.set(rect);
                    cover(hwnd, rect);
                }
                _ => return None,
            }
            Some(LRESULT(0))
        })?;
        unsafe {
            let style = GetWindowLongW(window.0, GWL_EXSTYLE) | (WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOPMOST).0 as i32;
            SetWindowLongW(window.0, GWL_EXSTYLE, style);
            // Fully invisible windows do not get clicks; this one is 0.4 % visible.
            SetLayeredWindowAttributes(window.0, COLORREF(0), 1, LWA_ALPHA)?;
            let _ = SetWindowTextW(window.0, w!("WinThemr Start button"));
        }
        let button = Self { window, place };
        button.follow();
        Ok(button)
    }

    /// The button moves when apps open and close. Taskbar animations take a
    /// moment, so look once they are over; calls in between are merged.
    pub fn follow(&self) {
        unsafe { SetTimer(Some(self.window.0), TIMER, 500, None) };
    }

    /// Where the button is on screen, when there is one.
    pub fn place(&self) -> Option<RECT> {
        Some(self.place.get()).filter(|r| r.right > r.left)
    }
}

fn find_button(automation: &IUIAutomation) -> Option<RECT> {
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        if !IsWindowVisible(taskbar).as_bool() { return None; }
        let id = automation.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from("StartButton")).ok()?;
        automation.ElementFromHandle(taskbar).ok()?.FindFirst(TreeScope_Descendants, &id).ok()?.CurrentBoundingRectangle().ok()
    }
}

fn cover(hwnd: HWND, r: RECT) {
    unsafe {
        let _ = if r.right > r.left {
            SetWindowPos(hwnd, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW)
        } else {
            SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_HIDEWINDOW | SWP_NOZORDER)
        };
    }
}
