//! Hands the taskbar and Start styles to `winthemr-hook.exe`, a separate
//! helper. The engine works the same without it.
use crate::{apps, render::{class_name, ThemeCtx}};
use serde_json::json;
use std::{collections::{BTreeMap, HashMap}, os::windows::process::CommandExt, path::PathBuf, process::Command, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}, time::Duration};
use windows::Win32::{Foundation::{CloseHandle, HWND, LPARAM, RECT}, System::Threading::{OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE}, UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::{EnumWindows, GetWindowRect}}};
use winthemr_theme::{iconpack, resolve_asset, resolve_color, Theme};

fn folder() -> PathBuf { winthemr_system::data_dir().join("hook") }
/// The hook counts the shell's sudden ends after styling it, and stays off after
/// a few. Ends that somebody asked for do not count, and lift that.
pub fn forgive() {
    signing_out();
    for file in ["disabled", "disabled-start"] { let _ = std::fs::remove_file(folder().join(file)); }
}
/// The shell is about to end with the session, which is no crash. Without this,
/// signing out soon after signing in would count as one.
pub fn signing_out() {
    for file in ["attached-explorer.json", "attached-start.json"] { let _ = std::fs::remove_file(folder().join(file)); }
}
fn helper() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(|d| d.join("winthemr-hook.exe")).filter(|p| p.is_file()) }

pub fn is_active() -> bool { *ACTIVE.lock().unwrap() == Some(true) }
/// Whether the shell has our style. `None` when nobody can say: at the start,
/// as an engine before us may have left it, and after something failed.
static ACTIVE: Mutex<Option<bool>> = Mutex::new(None);
/// One helper at a time, in order.
static TURN: Mutex<()> = Mutex::new(());
/// What the shell should look like now, for when Explorer or Start restarts.
static SHOWN: Mutex<Option<ThemeCtx>> = Mutex::new(None);
/// Whether the bars had the usual shape when the hook last looked at them.
static USUAL: AtomicBool = AtomicBool::new(true);
/// Styled processes that a thread is waiting for.
static WATCHED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn icons_on_taskbar(t: &Theme) -> bool { t.icons.pack.as_ref().is_some_and(|p| p.taskbar) }
/// Our own Start draws its pictures itself.
fn icons_in_start(t: &Theme) -> bool { t.start.mode != "replacement" && t.icons.pack.as_ref().is_some_and(|p| p.dock) }
fn wanted(t: &Theme) -> bool { t.taskbar.styled || t.taskbar.answers() || t.start.mode == "styled" || icons_on_taskbar(t) || icons_in_start(t) }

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
    style["iconsOnTaskbar"] = json!(icons_on_taskbar(t));
    style["iconsInStart"] = json!(icons_in_start(t));
    style
}

/// The hook refuses a list of more than 4000, and the taskbar's own buttons
/// still have to fit.
const MOST_NAMES: usize = 3900;

/// The taskbar's own buttons, and what they are in an icon pack.
const BUTTONS: [(&str, &str); 4] = [("wt:start", "start"), ("wt:search", "search"), ("wt:taskview", "taskView"), ("wt:widgets", "widgets")];

/// The picture for every program and AppUserModelID the icon pack covers, as
/// files in our own folder: the hook reads nothing from anywhere else.
fn icons(theme: &ThemeCtx) -> BTreeMap<String, PathBuf> {
    let mut icons = BTreeMap::new();
    let Some(pack) = theme.theme.icons.pack.as_ref().filter(|_| icons_on_taskbar(&theme.theme) || icons_in_start(&theme.theme)) else { return icons };
    apps::watch::init_com();
    let installed = apps::installed::list().unwrap_or_default();
    let known = iconpack::APPS.iter().flat_map(|(_, names)| *names).filter(|n| !n.ends_with(':')).map(|n| vec![*n]);
    let own = pack.files.keys().filter(|k| !iconpack::ROLES.contains(&k.as_str())).map(|k| vec![k.as_str()]);
    let here = installed.iter().map(|a| [Some(a.id.as_str()), a.exe.as_deref()].into_iter().flatten().collect::<Vec<_>>());
    let mut files: HashMap<String, Option<PathBuf>> = HashMap::new();
    let pins = apps::taskbar_pins::list();
    let pinned = pins.iter().filter(|p| !p.starts.is_empty()).map(|p| p.starts.iter().map(String::as_str).collect());
    let mut file_of = |picture: String| files.entry(picture).or_insert_with_key(|p| keep(theme, p)).clone();
    for names in own.chain(here).chain(pinned).chain(known) {
        if icons.len() + names.len() > MOST_NAMES { break; }
        let Some(file) = iconpack::find(pack, &names).and_then(&mut file_of) else { continue };
        for name in names { icons.entry(name.to_lowercase()).or_insert_with(|| file.clone()); }
    }
    // Some pins only tell the taskbar a made-up id. Their name is what it shows,
    // with more after it, so a name another app begins with says too little.
    let is_start_of_other = |name: &str| {
        let start = format!("{} ", name.to_lowercase());
        pins.iter().map(|p| &p.name).chain(installed.iter().map(|a| &a.name)).any(|other| other.to_lowercase().starts_with(&start))
    };
    for pin in pins.iter().filter(|p| !is_start_of_other(&p.name)) {
        if icons.len() >= MOST_NAMES { break; }
        let names: Vec<&str> = pin.starts.iter().map(String::as_str).collect();
        if let Some(file) = iconpack::find(pack, &names).and_then(&mut file_of) { icons.insert(format!("pin:{}", pin.name.to_ascii_lowercase()), file); }
    }
    // Start's list of all apps only gives their names.
    if icons_in_start(&theme.theme) {
        for app in &installed {
            if icons.len() >= MOST_NAMES { break; }
            if let Some(file) = icons.get(&app.id.to_lowercase()).cloned() { icons.insert(format!("name:{}", app.name.to_ascii_lowercase()), file); }
        }
    }
    let other = (!pack.keep_unknown).then_some(("wt:other", "other"));
    for (key, role) in BUTTONS.into_iter().chain(other) {
        if let Some(file) = iconpack::picture(pack, role).and_then(&mut file_of) { icons.insert(key.into(), file); }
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
        winthemr_system::data::write_atomic(&file, &bytes).ok()?;
    }
    Some(file)
}

/// Makes the shell match the theme. Returns a sentence when that failed.
/// Blocks for up to a few seconds.
pub fn sync(theme: &ThemeCtx) -> Option<String> {
    let _turn = TURN.lock().unwrap();
    show(theme)
}

/// For a look that was on before this engine started. Finding the picture of
/// every app takes long on a PC that was just switched on, so the shell first
/// gets the style from last time, and a new one only if something changed.
pub fn resume(theme: &ThemeCtx) {
    let turn = TURN.lock().unwrap();
    let last = std::fs::read(folder().join("style.json")).ok().filter(|_| wanted(&theme.theme) && helper().is_some());
    if last.is_some() {
        *SHOWN.lock().unwrap() = Some(theme.clone());
        USUAL.store(bars_are_usual(), Relaxed);
        if run("attach").is_none() && last == Some(written(theme)) {
            if icons_on_taskbar(&theme.theme) { watch_pins(); }
            return;
        }
    }
    let failed = show(theme).is_some();
    drop(turn);
    // Right after signing in, a slow PC can take longer than the hook waits.
    if failed { std::thread::spawn(|| keep_trying(true)); }
}

/// Styles the shell as soon as it lets us. `missing` stops when somebody else
/// has done it meanwhile.
fn keep_trying(missing: bool) {
    // Windows can hold the taskbar back for a while, for example behind its
    // first-run questions, so the tries get further apart.
    for wait in [2, 2, 2, 5, 5, 10, 20, 30, 60, 60] {
        std::thread::sleep(Duration::from_secs(wait));
        let _turn = TURN.lock().unwrap();
        if missing && *ACTIVE.lock().unwrap() == Some(true) { return; }
        let Some(theme) = SHOWN.lock().unwrap().clone() else { return };
        if show(&theme).is_none() || folder().join("disabled").exists() || folder().join("disabled-start").exists() { return; }
    }
}

fn show(theme: &ThemeCtx) -> Option<String> {
    let t = &theme.theme;
    let was = *ACTIVE.lock().unwrap();
    *SHOWN.lock().unwrap() = wanted(t).then(|| theme.clone());
    if !wanted(t) { return if was == Some(false) { None } else { let_go() }; }
    helper()?;
    if icons_on_taskbar(t) { watch_pins(); }
    let write = std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(folder().join("style.json"), written(theme)));
    if let Err(e) = write { return Some(format!("The taskbar style could not be saved: {e}")); }
    USUAL.store(bars_are_usual(), Relaxed);
    run(if was == Some(true) { "reload" } else { "attach" })
}
fn written(theme: &ThemeCtx) -> Vec<u8> { serde_json::to_vec_pretty(&style(&theme.theme, &icons(theme))).unwrap_or_default() }

/// People can make the taskbar small or move it to another edge. The hook only
/// changes the layout of the usual bar, and finds out which it is on a reload.
pub fn screens_changed() {
    std::thread::spawn(|| {
        let _turn = TURN.lock().unwrap();
        let Some(theme) = SHOWN.lock().unwrap().clone() else { return };
        if *ACTIVE.lock().unwrap() == Some(true) && USUAL.load(Relaxed) != bars_are_usual() { show(&theme); }
    });
}
fn bars_are_usual() -> bool {
    unsafe extern "system" fn look(window: HWND, usual: LPARAM) -> windows::core::BOOL {
        if matches!(class_name(window).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            let (mut r, dpi) = (RECT::default(), unsafe { GetDpiForWindow(window) });
            if dpi > 0 && unsafe { GetWindowRect(window, &mut r) }.is_ok() && !is_usual(r.right - r.left, r.bottom - r.top, dpi) {
                // SAFETY: points to the caller's variable, which outlives the call.
                unsafe { *(usual.0 as *mut bool) = false; }
            }
        }
        true.into()
    }
    let mut usual = true;
    let _ = unsafe { EnumWindows(Some(look), LPARAM(&raw mut usual as isize)) };
    usual
}
/// Along the top or bottom edge and 48 high, as `isUsual` in the hook has it.
fn is_usual(width: i32, height: i32, dpi: u32) -> bool {
    if width <= 0 || height <= 0 { return true; } // not there yet
    width > height && (f64::from(height) * 96.0 / f64::from(dpi) - 48.0).abs() <= 2.0
}

/// Something new on the taskbar may need a picture nobody asked for before.
fn watch_pins() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| apps::taskbar_pins::on_change(|| {
        let _turn = TURN.lock().unwrap();
        let Some(theme) = SHOWN.lock().unwrap().clone().filter(|t| icons_on_taskbar(&t.theme)) else { return };
        if *ACTIVE.lock().unwrap() == Some(true) && std::fs::read(folder().join("style.json")).ok() != Some(written(&theme)) { show(&theme); }
    }));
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
            keep_trying(false);
        });
    }
}

/// Whether Start could not be styled, or not let go of, the last time.
static START_IS_LATE: AtomicBool = AtomicBool::new(false);

/// Windows puts Start to sleep, and then it does not answer. The taskbar does
/// not wait for it; Start gets a few more chances later.
fn follow_up(answer: &[u8]) {
    static TRYING: AtomicBool = AtomicBool::new(false);
    let start = serde_json::from_slice::<serde_json::Value>(answer).map(|a| a["start"].clone()).unwrap_or_default();
    let late = start["error"].is_string() && start["disabled"] != true;
    START_IS_LATE.store(late, Relaxed);
    if !late || TRYING.swap(true, Relaxed) { return; }
    crate::log!("Start is not ready for its style: {}", start["error"]);
    std::thread::spawn(|| {
        for wait in [5, 20, 60, 300] {
            std::thread::sleep(Duration::from_secs(wait));
            let _turn = TURN.lock().unwrap();
            let Some(theme) = SHOWN.lock().unwrap().clone().filter(|_| START_IS_LATE.load(Relaxed)) else { break };
            show(&theme);
        }
        TRYING.store(false, Relaxed);
    });
}

fn run(command: &str) -> Option<String> {
    const NO_WINDOW: u32 = 0x0800_0000;
    let Some(helper) = helper() else { *ACTIVE.lock().unwrap() = Some(false); return None };
    let result = Command::new(helper).arg(command).creation_flags(NO_WINDOW).output();
    let ok = result.as_ref().is_ok_and(|o| o.status.success());
    *ACTIVE.lock().unwrap() = ok.then_some(command != "detach");
    if ok {
        if command != "detach" { result.iter().for_each(|o| { watch(&o.stdout); follow_up(&o.stdout); }); }
        return None;
    }
    // The hook explains itself in this file when it switched itself off.
    let reason = std::fs::read_to_string(folder().join("disabled")).ok().map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    crate::log!("hook {command}: {:?} {}", result.as_ref().map(|o| o.status), reason.clone().unwrap_or_default());
    if command == "detach" { return Some("The taskbar or Start did not let go of its style yet. WinThemr keeps trying; Fix Start and taskbar in its menu does it at once".into()); }
    Some(reason.unwrap_or_else(|| "The taskbar and Start menu could not be restyled on this version of Windows".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_usual_bar_gets_a_layout() {
        assert!(is_usual(1920, 48, 96) && is_usual(3840, 72, 144) && is_usual(2560, 84, 168) && is_usual(0, 0, 96));
        assert!(!is_usual(1920, 32, 96) && !is_usual(48, 1080, 96) && !is_usual(3840, 48, 144));
    }

    #[test]
    fn the_hook_is_needed_for_a_bar_that_answers() {
        let mut t = Theme::default();
        assert!(!wanted(&t));
        t.taskbar.magnify = 1.3;
        assert!(wanted(&t));
        t.taskbar.magnify = 1.0;
        t.taskbar.wheel = "volume".into();
        assert!(wanted(&t));
    }
}
