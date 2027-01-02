//! Command line. Everything except `run` and `render-thumb` talks to the engine
//! that is already running, starting it first when needed.
use crate::{ipc, runtime::{self, state}, thumb};
use anyhow::{bail, Context, Result};
use std::{os::windows::process::CommandExt, path::Path, process::{Command, Stdio}, time::{Duration, Instant}};
use windows::{
    core::w,
    Win32::{
        Foundation::{GetLastError, SetHandleInformation, ERROR_ALREADY_EXISTS, HANDLE_FLAGS, HANDLE_FLAG_INHERIT},
        System::{Com::{CoInitializeEx, COINIT_APARTMENTTHREADED}, Console::{AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE}, Threading::CreateMutexW},
        UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
    },
};
use winthemr_theme::ipc::{Request, Response};

const HELP: &str = "winthemr-engine <command>
  run                               start the engine
  apply <folder | builtin:id>       show a theme, change Windows, remember it
  preview <folder | builtin:id>     only show it
  cancel                            back to the applied theme
  restore                           undo everything WinThemr changed
  repair                            restart Start, search and the taskbar
  edit on|off, pause on|off
  apps                              installed apps with their icons as JSON
  sun [city]                        when the sun rises and sets here as JSON
  stats                             CPU, memory and frame rate as JSON
  render-thumb <folder | builtin:id> <out.png> [width height [start]]
  quit                              take the look off, remember it, and stop";

pub fn main() -> i32 {
    if crate::run_as_guard() { return 0; }
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [watch, id] = &args[..] { if watch == runtime::whole::WATCH_ARG { id.parse().into_iter().for_each(runtime::whole::watch_over); return 0; } }
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // The engine has no console of its own; borrow the caller's to answer.
        if !matches!(words[..], [] | ["run", ..]) { let _ = AttachConsole(ATTACH_PARENT_PROCESS); }
    }
    match command(&words) {
        Ok(text) => { if !text.is_empty() { println!("{text}"); } 0 }
        Err(e) => { crate::log!("{}: {e:#}", words.join(" ")); 1 }
    }
}

fn command(words: &[&str]) -> Result<String> {
    match words {
        ["run", "after", id] => { runtime::wait_for_end(id.parse().context("process")?); run(false).map(|()| String::new()) }
        ["signing-in"] => runtime::whole::signing_in().map(|()| String::new()),
        ["signed-in"] => runtime::whole::signed_in().map(|()| String::new()),
        ["repair"] => { keep_output(); if runtime::repair::run()? { start_engine()?; } Ok(String::new()) }
        // Started by Windows or by setup, not because the studio needs an engine.
        [] => run(true).map(|()| String::new()),
        ["run", ..] => run(false).map(|()| String::new()),
        ["apply", name] => { let (theme, root) = state::find(name)?; tell(Request::Apply { theme: Box::new(theme), root: root.to_string_lossy().into() }, true) }
        ["preview", name] => { let (theme, root) = state::find(name)?; tell(Request::Preview { theme: Box::new(theme), root: root.to_string_lossy().into(), while_connected: false, night: None }, true) }
        ["cancel"] => tell(Request::CancelPreview, false),
        ["restore"] => match ipc::ask(&Request::RestoreWindows) {
            Ok(answer) => show(answer),
            // Works without a running engine too, for the uninstaller.
            Err(_) => runtime::restore_offline(),
        },
        ["edit", on @ ("on" | "off")] => tell(Request::EditMode { on: *on == "on" }, false),
        ["pause", on @ ("on" | "off")] => tell(Request::Pause { on: *on == "on" }, false),
        ["sun"] => tell(Request::Sun { city: None }, true),
        ["sun", city] => tell(Request::Sun { city: Some((*city).into()) }, true),
        ["stats"] => tell(Request::Stats, false),
        ["apps"] => Ok(serde_json::to_string(&crate::apps::catalog::list()?)?),
        ["quit"] => tell(Request::Leave, false),
        ["render-thumb", name, out] => thumb::render(name, Path::new(out), 960, 540, false).map(|()| String::new()),
        ["render-thumb", name, out, w, h, rest @ ..] if matches!(rest, [] | ["start"]) => thumb::render(name, Path::new(out), w.parse().context("width")?, h.parse().context("height")?, !rest.is_empty()).map(|()| String::new()),
        ["help" | "--help" | "-h"] => Ok(HELP.into()),
        _ => bail!("I do not know that command.\n{HELP}"),
    }
}

fn run(bring_back: bool) -> Result<()> {
    unsafe {
        // Kept until the process ends, which is when Windows frees it.
        let _mutex = CreateMutexW(None, true, w!("Local\\WinThemrEngine"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()); }
    }
    // Windows also looks for `notepad.exe` and for its own libraries in the
    // current folder. After a double click on a shared theme that is the folder
    // the file is in, with whatever else was put there.
    if let Some(windows) = std::env::var_os("SystemRoot") { std::env::set_current_dir(Path::new(&windows).join("System32"))?; }
    std::panic::set_hook(Box::new(|p| crate::log!("crash: {p}")));
    runtime::run(crate::components(), bring_back)
}

fn tell(request: Request, start: bool) -> Result<String> {
    if start && ipc::ask(&Request::Ping).is_err() {
        start_engine()?;
        let begin = Instant::now();
        while ipc::ask(&Request::Ping).is_err() {
            if begin.elapsed() > Duration::from_secs(15) { bail!("The engine did not start"); }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    show(ipc::ask(&request)?)
}

fn start_engine() -> Result<()> {
    const DETACHED: u32 = 0x0000_0008;
    keep_output();
    let mut engine = Command::new(std::env::current_exe()?);
    engine.arg("run").creation_flags(DETACHED).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    Ok(())
}

/// Programs we start do not get our output. Whoever reads it would otherwise
/// wait for them to end too.
fn keep_output() {
    for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        unsafe { if let Ok(h) = GetStdHandle(which) { let _ = SetHandleInformation(h, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)); } }
    }
}

fn show(answer: Response) -> Result<String> {
    match answer {
        Response::Error { message } => bail!(message),
        Response::Applied { warnings } => Ok(warnings.join("\n")),
        Response::Sun(s) => Ok(serde_json::to_string_pretty(&s)?),
        Response::Stats(s) => Ok(serde_json::to_string_pretty(&s)?),
        _ => Ok(String::new()),
    }
}
