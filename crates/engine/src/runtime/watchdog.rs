//! Ends the engine when its window thread is stuck. Its wallpaper sits inside
//! Explorer's desktop, and Windows ties the input of such windows together: a
//! frozen engine could freeze the desktop, the taskbar and Start with it.
use crate::render::{ARE_YOU_THERE, UNANSWERED};
use std::{process::Command, sync::atomic::Ordering, time::Duration};
use windows::Win32::{Foundation::{HWND, LPARAM, WPARAM}, System::Threading::{GetCurrentProcess, TerminateProcess}, UI::WindowsAndMessaging::PostMessageW};

const LOOK_EVERY: Duration = Duration::from_secs(5);
/// Loading a big theme on a slow PC takes a few seconds, never this long.
const TOO_MANY: u32 = 5;

pub fn start(window: HWND) {
    let window = window.0 as isize;
    // Counting looks instead of time, so that sleeping with the PC is not a hang.
    std::thread::spawn(move || loop {
        std::thread::sleep(LOOK_EVERY);
        if UNANSWERED.fetch_add(1, Ordering::Relaxed) >= TOO_MANY {
            crate::log!("the window thread is stuck; starting over");
            // Three bad starts in a row and the new one leaves the theme off.
            if let Ok(exe) = std::env::current_exe() { let _ = Command::new(exe).args(["run", "after", &std::process::id().to_string()]).spawn(); }
            // A normal exit waits for locks the stuck thread may hold.
            unsafe { let _ = TerminateProcess(GetCurrentProcess(), 1); }
        }
        unsafe { let _ = PostMessageW(Some(HWND(window as _)), ARE_YOU_THERE, WPARAM(0), LPARAM(0)); }
    });
}
