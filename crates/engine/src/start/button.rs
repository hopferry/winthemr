//! Makes the real Start button open our Start, without touching Explorer: an
//! invisible window sits exactly on the button and takes its clicks.
use super::win_key::{ask, open_windows_start, send_win_x};
use crate::apps::{message_window::MessageWindow, watch::init_com};
use std::cell::Cell;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_AutomationIdPropertyId};
use windows::Win32::UI::WindowsAndMessaging::*;

const TIMER: usize = 1;
const RAISE_TIMER: usize = 2;
const FOLLOW: u32 = WM_APP + 31;
/// The button was found: left and top, then right and bottom, 32 bits each.
const PLACED: u32 = WM_APP + 32;
const RAISE: u32 = WM_APP + 33;

/// Lives on a thread of its own, so clicks still go somewhere when our window
/// thread is stuck. Explorer is asked on yet another one: that can take long.
pub struct StartButton {
    window: isize,
    thread: u32,
    place: Arc<Mutex<RECT>>,
}

impl StartButton {
    pub fn new(clicked: impl Fn() + Send + 'static) -> Option<Self> {
        let place = Arc::new(Mutex::new(RECT::default()));
        let (tx, rx) = mpsc::channel();
        let found = place.clone();
        std::thread::spawn(move || {
            init_com();
            let window = create(clicked, found).inspect_err(|e| crate::log!("start button: {e}")).ok();
            let _ = tx.send(window.as_ref().map(|w| (w.0 .0 as isize, unsafe { GetCurrentThreadId() })));
            if window.is_none() { return; }
            let mut msg = MSG::default();
            unsafe { while GetMessageW(&mut msg, None, 0, 0).as_bool() { DispatchMessageW(&msg); } }
        });
        let (window, thread) = rx.recv().ok()??;
        let button = Self { window, thread, place };
        button.follow();
        Some(button)
    }

    /// The button moves when apps open and close. Taskbar animations take a
    /// moment, so look once they are over; calls in between are merged.
    pub fn follow(&self) {
        unsafe { let _ = PostMessageW(Some(HWND(self.window as _)), FOLLOW, WPARAM(0), LPARAM(0)); }
    }

    /// Another window came to the front, which can put the taskbar before this.
    pub fn raise(&self) {
        unsafe { let _ = PostMessageW(Some(HWND(self.window as _)), RAISE, WPARAM(0), LPARAM(0)); }
    }

    /// Where the button is on screen, when there is one.
    pub fn place(&self) -> Option<RECT> {
        Some(*self.place.lock().unwrap()).filter(|r| r.right > r.left)
    }
}

impl Drop for StartButton {
    /// The window goes with its thread.
    fn drop(&mut self) { unsafe { let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)); } }
}

fn create(clicked: impl Fn() + 'static, place: Arc<Mutex<RECT>>) -> windows::core::Result<MessageWindow> {
    let seeker: Cell<Option<mpsc::Sender<()>>> = Cell::new(None);
    let window = MessageWindow::new(move |hwnd, msg, w, l| {
        match msg {
            // On release, like the real button, so the press cannot reach
            // the menu that just opened.
            WM_LBUTTONUP => if ask() { clicked() } else { crate::log!("start button: no reaction, opening the Windows one"); open_windows_start() },
            WM_RBUTTONUP => send_win_x(),
            WM_MOUSEACTIVATE => return Some(LRESULT(MA_NOACTIVATE as isize)),
            FOLLOW => unsafe { SetTimer(Some(hwnd), TIMER, 500, None); },
            WM_TIMER if w.0 == TIMER => {
                unsafe { let _ = KillTimer(Some(hwnd), TIMER); }
                let to = seeker.take().unwrap_or_else(|| seek(hwnd.0 as isize));
                let _ = to.send(());
                seeker.set(Some(to));
            }
            // Explorer reacts to a new front window a moment later, so twice.
            RAISE => { cover(hwnd, *place.lock().unwrap()); unsafe { SetTimer(Some(hwnd), RAISE_TIMER, 250, None); } }
            WM_TIMER if w.0 == RAISE_TIMER => { unsafe { let _ = KillTimer(Some(hwnd), RAISE_TIMER); } cover(hwnd, *place.lock().unwrap()); }
            PLACED => {
                let rect = RECT { left: (w.0 >> 32) as i32, top: w.0 as i32, right: (l.0 >> 32) as i32, bottom: l.0 as i32 };
                *place.lock().unwrap() = rect;
                cover(hwnd, rect);
            }
            _ => return None,
        }
        Some(LRESULT(0))
    })?;
    unsafe {
        let style = GetWindowLongW(window.0, GWL_EXSTYLE) | (WS_EX_LAYERED | WS_EX_NOACTIVATE).0 as i32;
        SetWindowLongW(window.0, GWL_EXSTYLE, style);
        // Fully invisible windows do not get clicks; this one is 0.4 % visible.
        SetLayeredWindowAttributes(window.0, COLORREF(0), 1, LWA_ALPHA)?;
        let _ = SetWindowTextW(window.0, w!("WinThemr Start button"));
    }
    Ok(window)
}

/// Looks for the button whenever it is told to, until the sender is gone.
fn seek(window: isize) -> mpsc::Sender<()> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        init_com();
        let mut automation: Option<IUIAutomation> = None;
        while rx.recv().is_ok() {
            while rx.try_recv().is_ok() {}
            let begin = Instant::now();
            if automation.is_none() { automation = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok(); }
            let r = automation.as_ref().and_then(find_button).unwrap_or_default();
            if begin.elapsed().as_millis() > 1000 { crate::log!("start button: Explorer took {} ms to say where it is", begin.elapsed().as_millis()); }
            let pack = |high: i32, low: i32| ((high as u32 as u64) << 32 | low as u32 as u64) as usize;
            unsafe { let _ = PostMessageW(Some(HWND(window as _)), PLACED, WPARAM(pack(r.left, r.top)), LPARAM(pack(r.right, r.bottom) as isize)); }
        }
    });
    tx
}

fn find_button(automation: &IUIAutomation) -> Option<RECT> {
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        if !IsWindowVisible(taskbar).as_bool() { return None; }
        let id = automation.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from("StartButton")).ok()?;
        automation.ElementFromHandle(taskbar).ok()?.FindFirst(TreeScope_Descendants, &id).ok()?.CurrentBoundingRectangle().ok()
    }
}

/// Right above the taskbar, not above everything: a full-screen game covers the
/// taskbar, and then it has to cover this too.
fn cover(hwnd: HWND, r: RECT) {
    unsafe {
        let bar = FindWindowW(w!("Shell_TrayWnd"), None).ok().filter(|_| r.right > r.left);
        let Some(bar) = bar else {
            let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_HIDEWINDOW | SWP_NOZORDER);
            return;
        };
        let on_top = GetWindowLongW(bar, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0;
        let edge = if on_top { HWND_TOPMOST } else { HWND_TOP };
        let above = GetWindow(bar, GW_HWNDPREV).ok();
        let order = if above == Some(hwnd) { SWP_NOZORDER } else { SET_WINDOW_POS_FLAGS(0) };
        let put = |after: HWND, order| SetWindowPos(hwnd, Some(after), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW | order);
        // While Start or search is open the taskbar is on a layer that is not for us.
        if put(above.unwrap_or(edge), order).is_err() { let _ = put(edge, SET_WINDOW_POS_FLAGS(0)); }
    }
}
