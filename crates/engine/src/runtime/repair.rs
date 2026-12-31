//! "Fix Start and taskbar": starts Windows' own Start, search and taskbar
//! afresh, as signing out would, and the engine too if it no longer answers.
//! Runs as a program of its own, so it also works when the engine is stuck.
use crate::ipc;
use anyhow::{bail, Result};
use std::{process::{Command, Stdio}, sync::mpsc, time::{Duration, Instant}};
use windows::{core::w, Win32::{
    Foundation::{CloseHandle, HWND},
    System::{Diagnostics::ToolHelp::*, RemoteDesktop::ProcessIdToSessionId, Threading::*},
    UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, GetWindowThreadProcessId},
}};
use winthemr_theme::ipc::Request;

const SHELL: [&str; 3] = ["StartMenuExperienceHost.exe", "SearchHost.exe", "ShellExperienceHost.exe"];

/// Returns whether the engine had to be ended; the caller starts it again.
pub fn run() -> Result<bool> {
    let stuck = !engine_answers() && end_all("winthemr-engine.exe") > 0;
    if stuck { std::thread::sleep(Duration::from_millis(500)); }
    // Only does something if nobody is left who hides the taskbar on purpose.
    if stuck || !engine_answers() { crate::dock::taskbar::restore_leftover(); }
    super::hook::forgive();
    for name in SHELL { end_all(name); }
    let old = taskbar_owner();
    if old != 0 { end(old); }
    // Windows starts Explorer again after it was ended like this.
    let back = |limit: u64| {
        let begin = Instant::now();
        while begin.elapsed() < Duration::from_secs(limit) {
            if taskbar_is_drawn(old) { return true; }
            std::thread::sleep(Duration::from_millis(200));
        }
        false
    };
    if !back(8) && taskbar_owner() == 0 { Command::new("explorer.exe").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?; }
    if !back(20) { bail!("The taskbar did not come back. Press Ctrl+Shift+Esc, choose Run new task and type explorer."); }
    crate::log!("repair: Start and taskbar are fresh, engine was stuck: {stuck}");
    Ok(stuck)
}

fn engine_answers() -> bool {
    let (tell, answer) = mpsc::channel();
    std::thread::spawn(move || { let _ = tell.send(ipc::ask(&Request::Ping).is_ok()); });
    answer.recv_timeout(Duration::from_secs(4)).unwrap_or(false)
}

fn taskbar() -> Option<HWND> { unsafe { FindWindowW(w!("Shell_TrayWnd"), None).ok() } }
fn taskbar_owner() -> u32 {
    let mut id = 0;
    if let Some(bar) = taskbar() { unsafe { GetWindowThreadProcessId(bar, Some(&mut id)); } }
    id
}
fn taskbar_is_drawn(old: u32) -> bool {
    let now = taskbar_owner();
    now != 0 && now != old && taskbar().is_some_and(|bar| unsafe { FindWindowExW(Some(bar), None, w!("Windows.UI.Composition.DesktopWindowContentBridge"), None).is_ok() })
}

/// Ends the programs with this name that belong to this sign-in, except us.
fn end_all(name: &str) -> usize {
    let (mut found, mut ours, us) = (vec![], 0, std::process::id());
    unsafe {
        let _ = ProcessIdToSessionId(us, &mut ours);
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return 0 };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(list, &mut entry).is_ok();
        while more {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            let (id, mut session) = (entry.th32ProcessID, 0);
            if id != us && String::from_utf16_lossy(&entry.szExeFile[..len]).eq_ignore_ascii_case(name) && ProcessIdToSessionId(id, &mut session).is_ok() && session == ours { found.push(id); }
            more = Process32NextW(list, &mut entry).is_ok();
        }
        let _ = CloseHandle(list);
    }
    found.into_iter().filter(|id| end(*id)).count()
}

fn end(id: u32) -> bool {
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, id) else { return false };
        // Anything but 0: Explorer that ends with 0 is taken for signing out.
        let ended = TerminateProcess(process, 1).is_ok();
        WaitForSingleObject(process, 5000);
        let _ = CloseHandle(process);
        ended
    }
}
