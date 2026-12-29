//! Hands the taskbar and Start styles to `winthemr-hook.exe`, a separate
//! helper. The engine works the same without it.
use crate::{apps, render::ThemeCtx};
use serde_json::json;
use std::{collections::{BTreeMap, HashMap}, os::windows::process::CommandExt, path::PathBuf, process::Command, sync::Mutex, time::Duration};
use windows::Win32::{Foundation::CloseHandle, System::Threading::{OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE}};
use winthemr_theme::{iconpack, resolve_asset, resolve_color, Theme};

fn folder() -> PathBuf { winthemr_system::data_dir().join("hook") }
fn helper() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(|d| d.join("winthemr-hook.exe")).filter(|p| p.is_file()) }

pub fn is_active() -> bool { *ACTIVE.lock().unwrap() == Some(true) }
/// Whether the shell has our style. `None` when nobody can say: at the start,
/// as an engine before us may have left it, and after something failed.
static ACTIVE: Mutex<Option<bool>> = Mutex::new(None);
/// One helper at a time, in order.
static TURN: Mutex<()> = Mutex::new(());
/// What the shell should look like now, for when Explorer or Start restarts.
static SHOWN: Mutex<Option<ThemeCtx>> = Mutex::new(None);
/// Styled processes that a thread is waiting for.
static WATCHED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn has_icons(t: &Theme) -> bool { t.icons.pack.as_ref().is_some_and(|p| p.taskbar) }
fn wanted(t: &Theme) -> bool { t.taskbar.styled || t.start.mode == "styled" || has_icons(t) }

/// Colours in the style file are final, because the hook knows no palette.
fn style(t: &Theme, icons: &BTreeMap<String, PathBuf>) -> serde_json::Value {
    fn solve(theme: &Theme, v: &mut serde_json::Value) {
        match v {
            serde_json::Value::String(s) if s.starts_with('$') || s.starts_with('#') => *s = resolve_color(theme, s).to_hex(),
            serde_json::Value::Array(a) => a.iter_mut().for_each(|v| solve(theme, v)),
            serde_json::Value::Object(o) => o.values_mut().for_each(|v| solve(theme, v)),
            _ => {}
        }
    }
    let mut style = json!({ "taskbar": t.taskbar, "start": t.start, "palette": t.palette });
    solve(t, &mut style);
    style["icons"] = json!(icons);
    style
}

/// The picture for every program and AppUserModelID the icon pack covers, as
/// files in our own folder: the hook reads nothing from anywhere else.
fn icons(theme: &ThemeCtx) -> BTreeMap<String, PathBuf> {
    let mut icons = BTreeMap::new();
    let Some(pack) = theme.theme.icons.pack.as_ref().filter(|p| p.taskbar) else { return icons };
    apps::watch::init_com();
    let installed = apps::installed::list().unwrap_or_default();
    let known = iconpack::APPS.iter().flat_map(|(_, names)| *names).filter(|n| !n.ends_with(':')).map(|n| vec![*n]);
    let own = pack.files.keys().filter(|k| !iconpack::ROLES.contains(&k.as_str())).map(|k| vec![k.as_str()]);
    let here = installed.iter().map(|a| [Some(a.id.as_str()), a.exe.as_deref()].into_iter().flatten().collect::<Vec<_>>());
    let mut files: HashMap<String, Option<PathBuf>> = HashMap::new();
    for names in own.chain(here).chain(known) {
        let Some(picture) = iconpack::find(pack, &names) else { continue };
        let Some(file) = files.entry(picture).or_insert_with_key(|p| keep(theme, p)) else { continue };
        for name in names { icons.entry(name.to_lowercase()).or_insert_with(|| file.clone()); }
    }
    let used: Vec<_> = files.into_values().flatten().collect();
    for old in std::fs::read_dir(folder().join("icons")).into_iter().flatten().flatten() {
        if !used.contains(&old.path()) { let _ = std::fs::remove_file(old.path()); }
    }
    icons
}

fn keep(theme: &ThemeCtx, picture: &str) -> Option<PathBuf> {
    let bytes = resolve_asset(&theme.root, picture).ok()?.bytes().ok()?;
    let file = folder().join("icons").join(format!("{:016x}.png", winthemr_system::data::fingerprint(&bytes)));
    if !file.exists() {
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, &bytes).ok()?;
    }
    Some(file)
}

/// Makes the shell match the theme. Returns a sentence when that failed.
/// Blocks for up to a few seconds.
pub fn sync(theme: &ThemeCtx) -> Option<String> {
    let _turn = TURN.lock().unwrap();
    show(theme)
}

fn show(theme: &ThemeCtx) -> Option<String> {
    let t = &theme.theme;
    let was = *ACTIVE.lock().unwrap();
    *SHOWN.lock().unwrap() = wanted(t).then(|| theme.clone());
    if !wanted(t) { return if was == Some(false) { None } else { let_go() }; }
    helper()?;
    let write = std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(folder().join("style.json"), serde_json::to_vec_pretty(&style(t, &icons(theme))).unwrap_or_default()));
    if let Err(e) = write { return Some(format!("The taskbar style could not be saved: {e}")); }
    run(if was == Some(true) { "reload" } else { "attach" })
}
/// Returns a sentence when the shell still has our style.
pub fn detach() -> Option<String> {
    let _turn = TURN.lock().unwrap();
    *SHOWN.lock().unwrap() = None;
    let_go()
}

/// Start does not answer while Windows has put it to sleep, so a failure is
/// tried again: twice right away and then in the background.
fn let_go() -> Option<String> {
    for _ in 0..2 {
        if run("detach").is_none() { return None; }
        std::thread::sleep(Duration::from_secs(1));
    }
    let failed = run("detach")?;
    std::thread::spawn(|| for wait in [3, 5, 10, 20, 30, 60, 120, 300, 600] {
        std::thread::sleep(Duration::from_secs(wait));
        let _turn = TURN.lock().unwrap();
        if SHOWN.lock().unwrap().is_some() || *ACTIVE.lock().unwrap() == Some(false) || run("detach").is_none() { return; }
    });
    Some(failed)
}

/// Explorer and Start lose the style when they restart, so wait for that and
/// style the new process. The hook's crash guard ends this if the style itself
/// is to blame.
fn watch(answer: &[u8]) {
    let answer: serde_json::Value = serde_json::from_slice(answer).unwrap_or_default();
    for app in ["explorer", "start"].map(|a| &answer[a]).into_iter().filter(|a| a["attached"] == true) {
        let Some(pid) = app["pid"].as_u64().and_then(|p| u32::try_from(p).ok()) else { continue };
        let mut watched = WATCHED.lock().unwrap();
        if watched.contains(&pid) { continue; }
        // SAFETY: the handle is ours and closed once, by the thread that waits on it.
        let process = match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
            Ok(p) => p,
            Err(e) => { crate::log!("cannot wait for shell process {pid}: {e}"); continue; }
        };
        watched.push(pid);
        let process = process.0 as usize;
        std::thread::spawn(move || {
            let process = windows::Win32::Foundation::HANDLE(process as _);
            unsafe { WaitForSingleObject(process, INFINITE); let _ = CloseHandle(process); }
            WATCHED.lock().unwrap().retain(|p| *p != pid);
            crate::log!("shell process {pid} ended; styling the new one");
            // Windows can hold the taskbar back for a while, for example behind
            // its first-run questions, so the tries get further apart.
            for wait in [2, 2, 2, 5, 5, 10, 20, 30, 60, 60] {
                std::thread::sleep(Duration::from_secs(wait));
                let _turn = TURN.lock().unwrap();
                let Some(theme) = SHOWN.lock().unwrap().clone() else { return };
                if show(&theme).is_none() || folder().join("disabled").exists() || folder().join("disabled-start").exists() { return; }
            }
        });
    }
}

fn run(command: &str) -> Option<String> {
    const NO_WINDOW: u32 = 0x0800_0000;
    let Some(helper) = helper() else { *ACTIVE.lock().unwrap() = Some(false); return None };
    let result = Command::new(helper).arg(command).creation_flags(NO_WINDOW).output();
    let ok = result.as_ref().is_ok_and(|o| o.status.success());
    *ACTIVE.lock().unwrap() = ok.then_some(command != "detach");
    if ok {
        if command != "detach" { result.iter().for_each(|o| watch(&o.stdout)); }
        return None;
    }
    // The hook explains itself in this file when it switched itself off.
    let reason = std::fs::read_to_string(folder().join("disabled")).ok().map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    crate::log!("hook {command}: {:?} {}", result.as_ref().map(|o| o.status), reason.clone().unwrap_or_default());
    if command == "detach" { return Some("The taskbar or Start did not let go of its style yet. WinThemr keeps trying; Fix Start and taskbar in its menu does it at once".into()); }
    Some(reason.unwrap_or_else(|| "The taskbar and Start menu could not be restyled on this version of Windows".into()))
}
