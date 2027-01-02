//! Finds, closes and starts WinThemr's own programs.
use super::paths;
use crate::{log, manifest};
use std::{fs::OpenOptions, io::{self, BufRead, BufReader, Write}, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::mpsc, thread, time::{Duration, Instant}};
use windows::{core::{BOOL, PWSTR}, Win32::{
    Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM},
    Security::{Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER},
    System::{Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS},
        Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, TerminateProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE}},
    UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE},
}};
use winthemr_theme::ipc::{Request, Response};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A process whose exe is `path`.
#[derive(Debug, Clone)]
pub struct Running { pub id: u32, pub path: PathBuf }

/// Every process, except this one, whose exe is inside `dir`.
pub fn running_in(dir: &Path) -> Vec<Running> {
    let mut found = Vec::new();
    // SAFETY: the snapshot handle is checked and closed; the entry has its size set.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return found };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            let id = entry.th32ProcessID;
            if id != std::process::id() {
                if let Some(path) = image_path(id).filter(|p| paths::is_inside(p, dir)) { found.push(Running { id, path }); }
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    found
}

fn image_path(id: u32) -> Option<PathBuf> {
    // SAFETY: the buffer length is passed in and the handle is closed.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        result.ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(&buffer[..length as usize])))
    }
}

pub fn is(process: &Running, name: &str) -> bool {
    process.path.file_name().is_some_and(|f| f.eq_ignore_ascii_case(name))
}

fn wait_gone(dir: &Path, name: &str, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    loop {
        if !running_in(dir).iter().any(|p| is(p, name)) { return true; }
        if Instant::now() > end { return false; }
        thread::sleep(Duration::from_millis(100));
    }
}

fn kill(dir: &Path, name: &str) {
    for process in running_in(dir).iter().filter(|p| is(p, name)) {
        // SAFETY: plain calls on a handle that is closed again.
        unsafe {
            let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, process.id) else { continue };
            let _ = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
        }
    }
}

/// Asks the engine to stop, and ends it if it doesn't answer: it holds no
/// unsaved work. Returns whether it was running.
pub fn stop_engine(dir: &Path) -> bool {
    if !running_in(dir).iter().any(|p| is(p, manifest::ENGINE)) { return false; }
    match ask_engine(&Request::Quit, Duration::from_secs(3)) {
        Ok(answer) => log::line(format!("engine: {answer:?}")),
        Err(e) => log::line(format!("engine didn't answer: {e}")),
    }
    if !wait_gone(dir, manifest::ENGINE, Duration::from_secs(6)) {
        log::line("engine is still running; ending it");
        kill(dir, manifest::ENGINE);
        wait_gone(dir, manifest::ENGINE, Duration::from_secs(3));
    }
    true
}

/// Closes the studio like a click on its X would, so it can save or ask.
/// False if it is still open after a while.
pub fn close_studio(dir: &Path) -> bool {
    for process in running_in(dir).iter().filter(|p| is(p, manifest::STUDIO)) { close_windows(process.id); }
    wait_gone(dir, manifest::STUDIO, Duration::from_secs(10))
}

/// Last step before files change: nothing in `dir` may still run.
pub fn end_helpers(dir: &Path) {
    kill(dir, manifest::HOOK);
    wait_gone(dir, manifest::HOOK, Duration::from_secs(2));
}

fn close_windows(id: u32) {
    unsafe extern "system" fn close(window: HWND, id: LPARAM) -> BOOL {
        let mut owner = 0;
        // SAFETY: `window` comes from EnumWindows.
        unsafe {
            GetWindowThreadProcessId(window, Some(&mut owner));
            if owner == id.0 as u32 && IsWindowVisible(window).as_bool() { let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)); }
        }
        true.into()
    }
    // SAFETY: the callback only uses the process id passed along.
    unsafe { let _ = EnumWindows(Some(close), LPARAM(id as isize)); }
}

/// Sends one request over the engine's pipe and waits for the answer.
pub fn ask_engine(request: &Request, limit: Duration) -> io::Result<Response> {
    let name = pipe_name().ok_or_else(|| io::Error::other("no user SID"))?;
    let line = serde_json::to_string(request)? + "\n";
    let (send, receive) = mpsc::channel();
    // The pipe has no timeouts of its own, so a stuck engine only blocks this thread.
    thread::spawn(move || {
        let result = (|| {
            let mut pipe = OpenOptions::new().read(true).write(true).open(name)?;
            pipe.write_all(line.as_bytes())?;
            let mut answers = BufReader::new(pipe);
            loop {
                let mut text = String::new();
                if answers.read_line(&mut text)? == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
                // Events may arrive first; only an answer has a "kind".
                if let Ok(answer) = serde_json::from_str::<Response>(&text) { return Ok(answer); }
            }
        })();
        let _ = send.send(result);
    });
    receive.recv_timeout(limit).unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
}

/// Waits until a freshly started engine answers.
pub fn wait_for_engine(limit: Duration) -> bool {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if matches!(ask_engine(&Request::Ping, Duration::from_secs(1)), Ok(Response::Pong { .. })) { return true; }
        thread::sleep(Duration::from_millis(200));
    }
    false
}

pub fn pipe_name() -> Option<String> { Some(format!(r"\\.\pipe\winthemr-{}", user_sid()?)) }

fn user_sid() -> Option<String> {
    // SAFETY: the buffer is large enough for any SID and aligned for TOKEN_USER.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut buffer = [0u64; 32];
        let mut length = 0;
        let read = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), size_of_val(&buffer) as u32, &mut length);
        let _ = CloseHandle(token);
        read.ok()?;
        let mut text = PWSTR::null();
        ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut text).ok()?;
        let sid = text.to_string().ok();
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(text.0.cast())));
        sid
    }
}

/// Runs a helper without a window. `Err` explains why it did not succeed.
pub fn run(exe: &Path, args: &[&str], limit: Duration) -> Result<(), String> {
    let mut child = Command::new(exe).args(args).creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    let end = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("ended with {status}")),
            Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(50)),
            Ok(None) => { let _ = child.kill(); let _ = child.wait(); return Err("took too long".into()); }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Removes the engine's task that brings a look back at sign-in, see
/// `runtime/early.rs` there. Usually the engine has done that itself.
pub fn forget_sign_in() {
    let Some(sid) = user_sid() else { return };
    let tool = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join(r"System32\schtasks.exe");
    if run(&tool, &["/Delete", "/F", "/TN", &format!("WinThemr {sid}")], Duration::from_secs(15)).is_ok() { log::line("removed the task for signing in"); }
}

/// Starts a program that keeps running after setup has closed.
pub fn start(exe: &Path, args: &[&str]) -> io::Result<Child> {
    const DETACHED_PROCESS: u32 = 8;
    Command::new(exe).args(args).creation_flags(DETACHED_PROCESS).current_dir(exe.parent().unwrap_or(exe))
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
}

/// Deletes `folder` once this process, and whatever else uses it, has ended.
/// Windows can't delete a running exe, so a tiny hidden command waits for it.
pub fn delete_after_exit(folder: &Path) {
    let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join("System32");
    // The path goes through a variable, so no character in it can be read as a command.
    let script = r#"/d /v:off /c for /l %i in (1,1,60) do @if exist "%WT_REMOVE%" (rd /s /q "%WT_REMOVE%" & ping -n 2 127.0.0.1)"#;
    let result = Command::new(system.join("cmd.exe")).raw_arg(script).env("WT_REMOVE", folder)
        .creation_flags(CREATE_NO_WINDOW).current_dir(&system)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    if let Err(e) = result { log::line(format!("cleaner didn't start: {e}")); }
}

