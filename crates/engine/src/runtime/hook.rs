//! Hands the taskbar and Start styles to `winthemr-hook.exe`, a separate
//! helper. The engine works the same without it.
use crate::render::ThemeCtx;
use serde_json::json;
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command, sync::Mutex};
use winthemr_theme::{resolve_color, Theme};

fn folder() -> PathBuf { winthemr_system::data_dir().join("hook") }
fn helper() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(|d| d.join("winthemr-hook.exe")).filter(|p| p.is_file()) }

pub fn is_active() -> bool { *ACTIVE.lock().unwrap() }
static ACTIVE: Mutex<bool> = Mutex::new(false);
/// One helper at a time, in order.
static TURN: Mutex<()> = Mutex::new(());

fn wanted(t: &Theme) -> bool { t.taskbar.styled || t.start.mode == "styled" }

/// Colours in the style file are final, because the hook knows no palette.
fn style(t: &Theme) -> serde_json::Value {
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
    style
}

/// Makes the shell match the theme. Returns a sentence when that failed.
/// Blocks for up to a few seconds.
pub fn sync(theme: &ThemeCtx) -> Option<String> {
    let _turn = TURN.lock().unwrap();
    let t = &theme.theme;
    let was = is_active();
    if !wanted(t) { return if was { run("detach") } else { None }; }
    helper()?;
    let write = std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(folder().join("style.json"), serde_json::to_vec_pretty(&style(t)).unwrap_or_default()));
    if let Err(e) = write { return Some(format!("The taskbar style could not be saved: {e}")); }
    run(if was { "reload" } else { "attach" })
}
/// Returns a sentence when the shell still has our style.
pub fn detach() -> Option<String> { let _turn = TURN.lock().unwrap(); run("detach") }

fn run(command: &str) -> Option<String> {
    const NO_WINDOW: u32 = 0x0800_0000;
    let result = Command::new(helper()?).arg(command).creation_flags(NO_WINDOW).output();
    let ok = result.as_ref().is_ok_and(|o| o.status.success());
    *ACTIVE.lock().unwrap() = ok && command != "detach";
    if ok { return None; }
    // The hook explains itself in this file when it switched itself off.
    let reason = std::fs::read_to_string(folder().join("disabled")).ok().map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    crate::log!("hook {command}: {:?} {}", result.as_ref().map(|o| o.status), reason.clone().unwrap_or_default());
    if command == "detach" { return Some("The taskbar and Start menu keep their style until you sign out".into()); }
    Some(reason.unwrap_or_else(|| "The taskbar and Start menu could not be restyled on this version of Windows".into()))
}
