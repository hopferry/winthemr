//! Opens our Start when the Windows key is pressed on its own.
//!
//! The hook looks at one thing: is this the Windows key? For every other key
//! it only notes "something else was pressed", never which one, and passes it
//! on. It exists only while a replacement Start menu is active.
use std::cell::Cell;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::thread::JoinHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::{SystemInformation::GetTickCount64, Threading::GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Marks our own key events so the hook lets them through.
const OURS: usize = 0x5754_4852;
/// Unassigned key: pressing it while Windows is held keeps stock Start shut.
const QUIET_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

/// The window to tell, and the message to send it.
static TARGET: AtomicIsize = AtomicIsize::new(0);

/// When Start was asked to open and has not reacted yet; 0 = nothing is open.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// Notes a press. False when an earlier one went unanswered for so long that
/// our Start must be stuck: then Windows' own has to open.
pub fn ask() -> bool {
    let now = unsafe { GetTickCount64() };
    let since = ASKED.compare_exchange(0, now, Ordering::Relaxed, Ordering::Relaxed).unwrap_or_else(|t| t);
    since == 0 || now - since < 1500
}
pub fn answered() { ASKED.store(0, Ordering::Relaxed); }

/// Presses the Windows key past our own hook.
pub fn open_windows_start() { send(&[(VK_LWIN, false), (VK_LWIN, true)]); }

pub struct WinKey {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl WinKey {
    /// Posts `message` to `target` for each lone press. The hook has its own
    /// thread, so drawing can never slow the keyboard down.
    pub fn new(target: HWND, message: u32) -> Self {
        TARGET.store(target.0 as isize, Ordering::Relaxed);
        answered();
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("win-key".into())
            .stack_size(128 * 1024)
            .spawn(move || unsafe {
                MESSAGE.set(message);
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0);
                let _ = tx.send(GetCurrentThreadId());
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
                if let Ok(hook) = hook {
                    let _ = UnhookWindowsHookEx(hook);
                }
            })
            .ok();
        Self { thread_id: rx.recv().unwrap_or(0), thread }
    }
}

impl Drop for WinKey {
    fn drop(&mut self) {
        TARGET.store(0, Ordering::Relaxed);
        unsafe {
            let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

thread_local! {
    static MESSAGE: Cell<u32> = const { Cell::new(0) };
    static ALONE: Cell<bool> = const { Cell::new(false) };
}

unsafe extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = &*(l.0 as *const KBDLLHOOKSTRUCT);
        let is_win = event.vkCode == VK_LWIN.0 as u32 || event.vkCode == VK_RWIN.0 as u32;
        let up = event.flags.contains(LLKHF_UP);
        if event.dwExtraInfo == OURS {
            // Ours; pass it on untouched.
        } else if !is_win {
            if !up {
                ALONE.set(false);
            }
        } else if !up {
            // While a key repeats, Windows already reports it as down.
            if !is_down(VIRTUAL_KEY(event.vkCode as u16)) {
                ALONE.set(![VK_CONTROL, VK_SHIFT, VK_MENU].into_iter().any(|k| is_down(k)));
            }
        } else if ALONE.replace(false) && ask() {
            let win = VIRTUAL_KEY(event.vkCode as u16);
            send(&[(QUIET_KEY, false), (QUIET_KEY, true), (win, true)]);
            let target = HWND(TARGET.load(Ordering::Relaxed) as *mut _);
            let _ = PostMessageW(Some(target), MESSAGE.get(), WPARAM(0), LPARAM(0));
            return LRESULT(1); // replaced by the three events above
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe fn is_down(key: VIRTUAL_KEY) -> bool {
    GetAsyncKeyState(key.0 as i32) < 0
}

fn send(keys: &[(VIRTUAL_KEY, bool)]) {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&(key, up)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) } | extended(key),
                    dwExtraInfo: OURS,
                    ..Default::default()
                },
            },
        })
        .collect();
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

fn extended(key: VIRTUAL_KEY) -> KEYBD_EVENT_FLAGS {
    if key == VK_LWIN || key == VK_RWIN { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) }
}

/// Opens the Windows menu (Win+X) that a right click on Start shows.
pub fn send_win_x() {
    let x = VIRTUAL_KEY(b'X' as u16);
    send(&[(VK_LWIN, false), (x, false), (x, true), (VK_LWIN, true)]);
}

pub fn press_escape() {
    send(&[(VK_ESCAPE, false), (VK_ESCAPE, true)]);
}

/// Windows only lets a process take focus when it had the last input. An
/// empty mouse event counts, and moves nothing.
pub fn take_focus(hwnd: HWND) {
    unsafe {
        let nothing = INPUT { r#type: INPUT_MOUSE, ..Default::default() };
        SendInput(&[nothing], size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
    }
}
