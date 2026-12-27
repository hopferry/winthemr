//! A hidden window that hands its messages to a closure.
use std::cell::RefCell;
use std::rc::Rc;
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::*;

type Handler = dyn Fn(HWND, u32, WPARAM, LPARAM) -> Option<LRESULT>;

/// Lives on the thread that made it, which must pump messages. It is a real
/// top-level window because broadcasts and shell hooks skip message-only ones.
pub struct MessageWindow(pub HWND);

impl MessageWindow {
    /// The handler returns `None` for messages it does not care about.
    pub fn new(handler: impl Fn(HWND, u32, WPARAM, LPARAM) -> Option<LRESULT> + 'static) -> Result<Self> {
        unsafe {
            let module: HINSTANCE = GetModuleHandleW(None)?.into();
            let class = w!("WinThemr.Messages");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: module, lpszClassName: class, ..Default::default() });
            let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, class, PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, None, None, Some(module), None)?;
            let handler: Rc<Handler> = Rc::new(handler);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(Box::new(handler)) as isize);
            Ok(Self(hwnd))
        }
    }
}

impl Drop for MessageWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let slot = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Rc<Handler>;
    if !slot.is_null() {
        if msg == WM_NCDESTROY {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(slot));
        } else {
            // Our own reference: the handler may destroy this window.
            let handler = (*slot).clone();
            if let Some(result) = handler(hwnd, msg, w, l) {
                return result;
            }
        }
    }
    DefWindowProcW(hwnd, msg, w, l)
}

type EventHandler = Rc<dyn Fn(u32, HWND)>;
thread_local!(static HOOKS: RefCell<Vec<(isize, EventHandler)>> = const { RefCell::new(vec![]) });

/// Calls back for one window event (`EVENT_*`) from other processes.
pub struct WinEvent(HWINEVENTHOOK);

impl WinEvent {
    pub fn new(event: u32, handler: impl Fn(u32, HWND) + 'static) -> Self {
        Self::on_thread(event, 0, handler)
    }

    /// Only events of one thread, which keeps busy events such as "show" cheap.
    pub fn on_thread(event: u32, thread: u32, handler: impl Fn(u32, HWND) + 'static) -> Self {
        let hook = unsafe {
            SetWinEventHook(event, event, None, Some(on_event), 0, thread, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)
        };
        HOOKS.with_borrow_mut(|h| h.push((hook.0 as isize, Rc::new(handler))));
        Self(hook)
    }
}

impl Drop for WinEvent {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWinEvent(self.0);
        }
        HOOKS.with_borrow_mut(|h| h.retain(|(id, _)| *id != self.0 .0 as isize));
    }
}

unsafe extern "system" fn on_event(hook: HWINEVENTHOOK, event: u32, hwnd: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == OBJID_WINDOW.0 && !hwnd.is_invalid() {
        let handler = HOOKS.with_borrow(|h| h.iter().find(|(id, _)| *id == hook.0 as isize).map(|(_, f)| f.clone()));
        if let Some(handler) = handler {
            handler(event, hwnd);
        }
    }
}
