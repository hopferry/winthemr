//! A look is either all there or not at all.
//!
//! Colours, pointers, icons and sounds are Windows settings and outlive us;
//! wallpapers, widgets and the dock end with the engine. Whenever the engine
//! ends for good, the settings have to go too:
//!
//! * **Quit** puts them back first (`Runtime::leave`).
//! * **Signing out or restarting** leaves no time for that. While a look is on,
//!   Windows is asked to run `signed-in` once at the next sign-in. That starts
//!   the engine if it starts with Windows, and puts the settings back if not.
//! * **A crash** is noticed by a second process, `--watch`, which starts the
//!   engine again. If somebody ended the engine, it puts the settings back.
//!
//! `early` makes sure that the engine is there soon after signing in.
//!
//! The look itself is remembered as `State::resting`.
use super::{restore_everything, restore_settings, state::State, still_changed, wait_for};
use anyhow::Result;
use std::{os::windows::process::CommandExt, process::{Child, Command, Stdio}, sync::Mutex, time::Duration};
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::{
        Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0},
        System::{Registry::*, Threading::*},
        UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN},
    },
};

const RUN_ONCE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\RunOnce");
const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
/// Task Manager's switch for the entry in `Run`. An odd first byte means off.
const APPROVED: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
const NAME: PCWSTR = w!("WinThemr");
pub const WATCH_ARG: &str = "--watch";
/// Time for whoever ended the engine to start it again: setup, the repair
/// button, Windows itself after a crash.
const PATIENCE: Duration = Duration::from_secs(8);
/// Windows' codes for crashes start here. Task Manager and `taskkill` leave 1,
/// PowerShell leaves -1.
const CRASHES: std::ops::Range<u32> = 0x8000_0000..u32::MAX;

/// Asks Windows to look after the settings at the next sign-in.
pub fn arm() {
    let Ok(exe) = std::env::current_exe() else { return };
    let command = HSTRING::from(format!("\"{}\" signed-in", exe.display()));
    let bytes = (command.len() + 1) * 2;
    // SAFETY: an HSTRING ends with a zero that its length leaves out.
    let result = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN_ONCE, NAME, REG_SZ.0, Some(command.as_ptr().cast()), bytes as u32) };
    if result != ERROR_SUCCESS { crate::log!("the check at the next sign-in could not be set: {result:?}"); }
}
pub fn disarm() { unsafe { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_ONCE, NAME); } }

/// Whether Windows starts this engine at sign-in.
fn starts_with_windows() -> bool {
    let (mut text, mut size) = ([0u16; 1024], 2048u32);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut size)) };
    if read != ERROR_SUCCESS { return false; }
    let command = String::from_utf16_lossy(&text[..(size as usize / 2).saturating_sub(1)]);
    let ours = std::env::current_exe().is_ok_and(|exe| command.trim().trim_matches('"').eq_ignore_ascii_case(&exe.to_string_lossy()));
    let (mut switch, mut size) = ([0u8; 64], 64u32);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, APPROVED, NAME, RRF_RT_REG_BINARY, None, Some(switch.as_mut_ptr().cast()), Some(&mut size)) };
    ours && !(read == ERROR_SUCCESS && size > 0 && switch[0] & 1 == 1)
}

fn engine_is_there() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("Local\\WinThemrEngine")).map(|m| { let _ = CloseHandle(m); }).is_ok() }
}

/// Held while settings are put back without an engine. A new engine waits for
/// it before it reads what is on, so the two never work against each other.
pub struct Turn(HANDLE);
impl Turn {
    pub fn take() -> Option<Self> {
        unsafe {
            let turn = CreateMutexW(None, false, w!("Local\\WinThemrTidying")).ok()?;
            let got = WaitForSingleObject(turn, 60_000);
            if got == WAIT_OBJECT_0 || got == WAIT_ABANDONED { Some(Self(turn)) } else { let _ = CloseHandle(turn); None }
        }
    }
}
impl Drop for Turn { fn drop(&mut self) { unsafe { let _ = ReleaseMutex(self.0); let _ = CloseHandle(self.0); } } }

/// Puts the settings back and remembers the look. Does nothing next to a
/// running engine, which looks after itself.
fn put_away(why: &str, restore: fn() -> (Vec<String>, bool)) {
    let Some(_turn) = Turn::take() else { return };
    if engine_is_there() { return; }
    let mut state = State::load();
    let had_look = state.rest();
    if !had_look && !still_changed() { return; }
    state.save();
    // Whatever goes wrong now is tried again at the next sign-in.
    arm();
    let (notes, failed) = restore();
    crate::log!("{why}, so the look is put away{}", notes.iter().map(|n| format!("; {n}")).collect::<String>());
    if !failed { disarm(); }
}

/// Our task runs this right at sign-in, even before there is a desktop. Putting
/// settings back needs one, so without a start with Windows `signed_in` does that.
pub fn signing_in() -> Result<()> {
    if !engine_is_there() && starts_with_windows() { start(&[])?; }
    Ok(())
}

/// Windows runs this once after signing in, if a look was on before.
pub fn signed_in() -> Result<()> {
    if engine_is_there() {
        // Other programs can make Windows go through that list at any time,
        // which takes us off it.
        if State::load().theme.is_some() { arm(); }
        return Ok(());
    }
    // Windows takes its time with programs that start by themselves. Going
    // first keeps the moment short in which only half of the look is there.
    if starts_with_windows() { return start(&[]).map(drop); }
    put_away("signed in without the engine", || restore_settings(None));
    Ok(())
}

fn start(args: &[&str]) -> Result<Child> {
    Ok(Command::new(std::env::current_exe()?).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?)
}

/// One watcher per engine, from the first look on.
pub fn watch() {
    static WATCHER: Mutex<Option<Child>> = Mutex::new(None);
    let mut watcher = WATCHER.lock().unwrap();
    if watcher.as_mut().is_some_and(|w| matches!(w.try_wait(), Ok(None))) { return; }
    let Ok(exe) = std::env::current_exe() else { return };
    let start = |flags: PROCESS_CREATION_FLAGS| Command::new(&exe).args([WATCH_ARG, &std::process::id().to_string()]).creation_flags(flags.0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    // Outside our job object, so ending the engine's job does not end it too.
    *watcher = start(CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB).or_else(|_| start(CREATE_NO_WINDOW)).inspect_err(|e| crate::log!("no watcher: {e}")).ok();
}

/// The body of the watching process.
pub fn watch_over(id: u32) {
    // Ending on purpose is 0, also when Windows is shutting down.
    let Some(code) = wait_for(id).filter(|code| *code != 0) else { return };
    std::thread::sleep(PATIENCE);
    if engine_is_there() || unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 { return; }
    // After three bad starts in a row the engine itself puts the look away.
    // Started as Windows would, so a look that was put away meanwhile comes back.
    if CRASHES.contains(&code) && start(&[]).is_ok() { crate::log!("the engine crashed ({code:#x}) and was started again"); return; }
    put_away(&format!("the engine was ended ({code:#x})"), restore_everything);
}
