//! Hides the Windows taskbar while the dock replaces it, and makes sure it
//! comes back: on quit, after a crash, and at the next start at the latest.
use crate::apps::{message_window::WinEvent, running};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, WaitForSingleObject, CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, INFINITE,
    PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetClassNameW, GetWindowThreadProcessId, IsWindowVisible, ShowWindow, EVENT_OBJECT_SHOW, SW_HIDE, SW_SHOWNA,
};

/// `winthemr-engine.exe --guard <pid>` waits for that process to end and
/// cleans up if it could not do so itself.
pub const GUARD_ARG: &str = "--guard";

pub struct HiddenTaskbar {
    on_show: Option<WinEvent>,
}

impl HiddenTaskbar {
    pub fn new() -> Self {
        // Written first: from here on somebody can always undo this.
        if !marker().exists() {
            let _ = std::fs::create_dir_all(marker().parent().unwrap());
            let _ = std::fs::write(marker(), state().to_string());
        }
        start_guard();
        let mut hidden = Self { on_show: None };
        hidden.hide();
        hidden
    }

    /// Call again when Explorer restarts (`AppEvent::TaskbarCreated`).
    pub fn hide(&mut self) {
        // Auto-hide makes Windows give the taskbar's space back to windows.
        set_state(ABS_AUTOHIDE);
        self.keep_hidden();
        // Explorer shows it again now and then, for example for notifications.
        let thread = unsafe { FindWindowW(w!("Shell_TrayWnd"), None).map_or(0, |t| GetWindowThreadProcessId(t, None)) };
        self.on_show = (thread != 0).then(|| {
            WinEvent::on_thread(EVENT_OBJECT_SHOW, thread, |_, hwnd| if is_taskbar(hwnd) && !running::stock_start_is_open() { conceal(hwnd) })
        });
    }

    /// Call when another window comes to the front. While the Windows Start
    /// menu is open Explorer insists on its taskbar; hiding it then would be
    /// an endless argument, so it goes once Start closes.
    pub fn keep_hidden(&self) {
        if running::stock_start_is_open() { return; }
        taskbars().into_iter().filter(|t| unsafe { IsWindowVisible(*t) }.as_bool()).for_each(conceal);
    }
}

impl Drop for HiddenTaskbar {
    fn drop(&mut self) {
        self.on_show = None;
        restore_leftover();
    }
}

/// Brings the taskbar back if WinThemr hid it. Safe to call at any time.
pub fn restore_leftover() -> bool {
    let Ok(before) = std::fs::read_to_string(marker()) else { return false };
    set_state(before.trim().parse().unwrap_or(0));
    for bar in taskbars() {
        unsafe {
            let _ = ShowWindow(bar, SW_SHOWNA);
        }
    }
    let _ = std::fs::remove_file(marker());
    true
}

/// The body of the guard process. `also_undo` cleans up other parts.
pub fn run_guard(pid: u32, also_undo: impl FnOnce()) {
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(process, INFINITE);
            let _ = CloseHandle(process);
        }
    }
    if restore_leftover() {
        also_undo();
    }
}

fn start_guard() {
    let Ok(exe) = std::env::current_exe() else { return };
    let start = |flags: u32| {
        std::process::Command::new(&exe).arg(GUARD_ARG).arg(unsafe { GetCurrentProcessId() }.to_string()).creation_flags(flags).spawn()
    };
    // Outside our job object, so ending the engine's job does not end it too.
    if start(CREATE_NO_WINDOW.0 | CREATE_BREAKAWAY_FROM_JOB.0).is_err() {
        let _ = start(CREATE_NO_WINDOW.0);
    }
}

fn marker() -> PathBuf {
    winthemr_system::data_dir().join("taskbar-hidden")
}

fn state() -> u32 {
    let mut data = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) as u32 }
}

fn set_state(state: u32) {
    let mut data = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, lParam: LPARAM(state as isize), ..Default::default() };
    unsafe {
        data.hWnd = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default();
        SHAppBarMessage(ABM_SETSTATE, &mut data);
    }
}

fn conceal(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

fn is_taskbar(hwnd: HWND) -> bool {
    let mut name = [0u16; 32];
    let len = unsafe { GetClassNameW(hwnd, &mut name) } as usize;
    let name = String::from_utf16_lossy(&name[..len]);
    name == "Shell_TrayWnd" || name == "Shell_SecondaryTrayWnd"
}

/// Not `EnumWindows`: it leaves the taskbar out while Start or search is open,
/// because Windows then keeps it on a layer of its own.
fn taskbars() -> Vec<HWND> {
    let mut found = vec![];
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut last = None;
        while let Ok(next) = unsafe { FindWindowExW(None, last, class, None) } {
            found.push(next);
            last = Some(next);
        }
    }
    found
}
