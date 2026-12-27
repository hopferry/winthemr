//! What the page can ask for.
use crate::window::State;
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, sync::atomic::Ordering};
use tauri::{ipc::Channel, AppHandle, Manager, WebviewWindow};
use winthemr_setup_core::{error::Code, install, log, looks, manifest, paths, payload::{Header, Payload}, process, resource, system, uninstall, version, Fail, Outcome, Progress};
use winthemr_theme::Theme;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    uninstall: bool,
    version: String,
    /// Version of the installed copy.
    installed: Option<String>,
    /// The installed copy is newer than this setup.
    newer: bool,
    dir: PathBuf,
    size_mb: u32,
    autostart: bool,
    desktop_shortcut: bool,
    looks: Vec<&'static Theme>,
    /// Something to know before installing, such as the wrong processor type.
    notice: Option<&'static str>,
    demo: Option<String>,
}

fn payload() -> Outcome<Payload<'static>> {
    Payload::parse(resource::embedded().ok_or_else(|| Fail::new(Code::Failed, "This copy of setup has no program files in it. Please download it again."))?)
}

#[tauri::command]
pub fn info(state: tauri::State<State>) -> Info {
    let args = &state.args;
    let header = payload().ok().map(|p| p.header);
    let current = install::current();
    let version = header.as_ref().map_or_else(|| env!("CARGO_PKG_VERSION").to_string(), |h| h.version.clone());
    Info {
        uninstall: args.uninstall,
        newer: current.as_ref().is_some_and(|c| version::compare(&version, &c.version).is_lt()),
        installed: current.as_ref().map(|c| c.version.clone()),
        dir: args.dir.clone().or(current.as_ref().map(|c| c.dir.clone())).unwrap_or_else(paths::default_program_dir),
        size_mb: header.as_ref().map_or(0, |h| (h.total_size() as f64 / 1e6).ceil() as u32),
        autostart: args.autostart || current.as_ref().is_some_and(|c| c.autostart),
        desktop_shortcut: args.desktop_shortcut || current.as_ref().is_some_and(|c| c.desktop_shortcut),
        looks: if args.uninstall { vec![] } else { looks::choices() },
        notice: notice(header.as_ref()),
        demo: args.demo.clone(),
        version,
    }
}

fn notice(header: Option<&Header>) -> Option<&'static str> {
    if system::is_arm_pc() && header.is_some_and(|h| h.arch == "x64") {
        return Some("This PC has an ARM processor. Please get the ARM64 version of WinThemr, or the taskbar styles won't work.");
    }
    (system::windows_build() < 22_000).then_some("WinThemr is made for Windows 11. Some things won't work on this version of Windows.")
}

/// The page is drawn, so the window can appear without a flash.
#[tauri::command]
pub fn ready(window: WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

#[derive(Serialize)]
pub struct Folder { dir: PathBuf, problem: Option<String> }

#[tauri::command]
pub fn check_folder(dir: PathBuf) -> Folder {
    let needed = payload().map_or(0, |p| p.header.total_size());
    Folder { problem: install::problem_with(&dir, needed).map(|p| p.message), dir }
}

/// Lets the person pick a folder. Files go into a `WinThemr` folder inside it
/// unless the picked folder is empty or already is WinThemr's.
#[tauri::command]
pub async fn pick_folder(window: WebviewWindow) -> Option<Folder> {
    let owner = window.hwnd().map_or(0, |h| h.0 as isize);
    let picked = tauri::async_runtime::spawn_blocking(move || system::pick_folder(owner)).await.ok()??;
    let usable = manifest::Installed::find(&picked).is_some() || (std::fs::read_dir(&picked).is_ok_and(|mut d| d.next().is_none()) && picked.parent().is_some());
    Some(check_folder(if usable { picked } else { picked.join("WinThemr") }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Choices { dir: PathBuf, theme: Option<String>, autostart: bool, desktop_shortcut: bool, allow_downgrade: bool }

#[derive(Serialize)]
pub struct Problem { message: String, log: Option<PathBuf> }

/// Runs a job, which gives notes and an exit code, on its own thread and keeps the window open meanwhile.
async fn work(app: AppHandle, job: impl FnOnce(&State) -> Outcome<(Vec<String>, i32)> + Send + 'static) -> Result<Vec<String>, Problem> {
    let result = tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<State>();
        state.busy.store(true, Ordering::SeqCst);
        let result = job(&state);
        state.busy.store(false, Ordering::SeqCst);
        *state.exit_code.lock().unwrap() = result.as_ref().map_or_else(|f| f.code as i32, |(_, code)| *code);
        result.map(|(notes, _)| notes)
    }).await.unwrap_or_else(|e| Err(Fail::because("Something unexpected went wrong.", e)));
    result.map_err(|fail| {
        log::line(format!("error: {fail}"));
        Problem { message: fail.message, log: log::path() }
    })
}

#[tauri::command]
pub async fn install(app: AppHandle, choices: Choices, progress: Channel<Progress>) -> Result<Vec<String>, Problem> {
    work(app, move |state| {
        let options = install::Options {
            dir: choices.dir, theme: choices.theme, autostart: choices.autostart, desktop_shortcut: choices.desktop_shortcut,
            allow_downgrade: choices.allow_downgrade || state.args.allow_downgrade, fail_at: state.args.fail_at.clone(),
        };
        install::run(&options, &payload()?, &|p| { let _ = progress.send(p); }).map(|notes| (notes, 0))
    }).await
}

#[tauri::command]
pub async fn uninstall(app: AppHandle, dir: PathBuf, remove_data: bool, progress: Channel<Progress>) -> Result<Vec<String>, Problem> {
    work(app, move |_| uninstall::run(&uninstall::Options { dir, remove_data }, &|p| { let _ = progress.send(p); }).map(|r| (r.notes, r.exit_code))).await
}

/// The switch on the last screen.
#[tauri::command]
pub fn set_autostart(dir: PathBuf, on: bool) -> bool {
    let done = install::set_autostart(&dir, on);
    log::line(format!("start with Windows: {on}, worked: {done}"));
    done
}

/// Closes setup, and opens WinThemr if asked.
#[tauri::command]
pub fn finish(app: AppHandle, open: Option<PathBuf>) {
    if let Some(dir) = open {
        let studio = Path::new(&dir).join(manifest::STUDIO);
        if let Err(e) = process::start(&studio, &[]) { log::line(format!("studio didn't start: {e}")); }
    }
    app.exit(0);
}
