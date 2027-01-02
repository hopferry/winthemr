//! Hides the Windows taskbar while the dock replaces it, and makes sure it
//! comes back: on quit, after a crash, and at the next start at the latest.
use crate::apps::{message_window::WinEvent, running};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Child;
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Registry::{RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_BINARY, RRF_RT_REG_BINARY};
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

/// How long Explorer gets before a restore is looked at again.
pub const SETTLE: Duration = Duration::from_millis(500);

pub struct HiddenTaskbar {
    on_show: Option<WinEvent>,
}

impl HiddenTaskbar {
    pub fn new() -> Self {
        // Written first: from here on somebody can always undo this.
        // An older marker still knows the state before WinThemr.
        // Without a taskbar, as early at sign-in, only the registry knows.
        let now = || if taskbars().is_empty() { if saved_auto_hide() == Some(true) { ABS_AUTOHIDE } else { 0 } } else { state() };
        let before = std::fs::read_to_string(marker()).map_or_else(|_| now(), |n| Note::parse(&n).state);
        Note { state: before, engine: unsafe { GetCurrentProcessId() } }.write();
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
/// Answers whether nothing is left to do.
///
/// Explorer keeps two copies of "hide automatically": the one it uses, and one
/// in the registry that it reads when it starts. It does not always update the
/// second one, so a later crash of Explorer would hide the taskbar again. The
/// marker therefore stays until both say what they said before WinThemr.
pub fn restore_leftover() -> bool {
    let Ok(note) = std::fs::read_to_string(marker()) else { return true };
    let before = Note::parse(&note).state;
    let hides = before & ABS_AUTOHIDE != 0;
    let bars = taskbars();
    let is_back = !bars.is_empty() && (state() & ABS_AUTOHIDE != 0) == hides && saved_auto_hide().is_none_or(|s| s == hides)
        && bars.iter().all(|b| unsafe { IsWindowVisible(*b) }.as_bool());
    if is_back { return std::fs::remove_file(marker()).is_ok(); }
    set_state(before);
    save_auto_hide(hides);
    for bar in bars {
        unsafe {
            let _ = ShowWindow(bar, SW_SHOWNA);
        }
    }
    false
}

/// What the marker file says: the taskbar's state before WinThemr, and the
/// engine that hides it now.
#[derive(Debug, PartialEq)]
struct Note { state: u32, engine: u32 }

impl Note {
    fn parse(text: &str) -> Self {
        let mut numbers = text.split_whitespace().map(|n| n.parse().unwrap_or(0));
        Self { state: numbers.next().unwrap_or(0), engine: numbers.next().unwrap_or(0) }
    }
    fn write(&self) {
        let _ = std::fs::create_dir_all(winthemr_system::data_dir());
        let _ = std::fs::write(marker(), format!("{} {}", self.state, self.engine));
    }
}

/// The body of the guard process. `also_undo` cleans up other parts.
pub fn run_guard(pid: u32, also_undo: impl FnOnce()) {
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(process, INFINITE);
            let _ = CloseHandle(process);
        }
    }
    let ours = || std::fs::read_to_string(marker()).is_ok_and(|n| Note::parse(&n).engine == pid);
    if !ours() { return; }
    restore_leftover();
    also_undo();
    // Explorer may be starting again too. A new engine that hides the taskbar
    // puts its own number in the marker, and then this one is done.
    for _ in 0..200 {
        std::thread::sleep(SETTLE);
        if !ours() || restore_leftover() { return; }
    }
}

/// One guard per engine, however often the theme changes.
fn start_guard() {
    static GUARD: Mutex<Option<Child>> = Mutex::new(None);
    let mut guard = GUARD.lock().unwrap();
    if guard.as_mut().is_some_and(|g| matches!(g.try_wait(), Ok(None))) { return; }
    let Ok(exe) = std::env::current_exe() else { return };
    let start = |flags: u32| {
        std::process::Command::new(&exe).arg(GUARD_ARG).arg(unsafe { GetCurrentProcessId() }.to_string()).creation_flags(flags).spawn()
    };
    // Outside our job object, so ending the engine's job does not end it too.
    *guard = start(CREATE_NO_WINDOW.0 | CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| start(CREATE_NO_WINDOW.0)).ok();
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

const SAVED_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3");
const SAVED_VALUE: PCWSTR = w!("Settings");
/// Bit 0 of this byte is "hide automatically".
const SAVED_BYTE: usize = 8;

/// Explorer's saved settings, when they look the way we know them.
fn saved() -> Option<Vec<u8>> {
    let mut data = vec![0u8; 256];
    let mut len = data.len() as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, SAVED_KEY, SAVED_VALUE, RRF_RT_REG_BINARY, None, Some(data.as_mut_ptr().cast()), Some(&mut len)) }.ok().ok()?;
    data.truncate(len as usize);
    let known = data.len() > SAVED_BYTE && data[..4] == (data.len() as u32).to_le_bytes();
    known.then_some(data)
}

fn saved_auto_hide() -> Option<bool> {
    saved().map(|d| d[SAVED_BYTE] & 1 != 0)
}

fn save_auto_hide(on: bool) {
    let Some(mut data) = saved().filter(|d| (d[SAVED_BYTE] & 1 != 0) != on) else { return };
    data[SAVED_BYTE] ^= 1;
    let result = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, SAVED_KEY, SAVED_VALUE, REG_BINARY.0, Some(data.as_ptr().cast()), data.len() as u32) };
    if let Err(e) = result.ok() { crate::log!("taskbar: could not save its setting: {e}"); }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_markers_old_and_new() {
        assert_eq!(Note::parse("1 4242"), Note { state: 1, engine: 4242 });
        assert_eq!(Note::parse("2"), Note { state: 2, engine: 0 });
        assert_eq!(Note::parse(""), Note { state: 0, engine: 0 });
    }
}
