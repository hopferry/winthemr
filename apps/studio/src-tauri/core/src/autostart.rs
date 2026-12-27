//! The per-user "starts with Windows" entry: the engine, quoted, no arguments.
//! Setup writes and removes the same entry (`apps/setup/.../win/registry.rs`).
use crate::{words, Result};
use std::path::Path;
use windows_registry::CURRENT_USER;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for the same entry. An odd first byte means off.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
pub const NAME: &str = "WinThemr";

fn command(engine: &Path) -> String { format!("\"{}\"", engine.display()) }

/// Whether Windows will really start this engine at sign-in.
pub fn is_on(name: &str, engine: &Path) -> bool {
    let run = CURRENT_USER.open(RUN).and_then(|k| k.get_string(name)).unwrap_or_default();
    let off = CURRENT_USER.open(APPROVED).and_then(|k| k.get_value(name)).is_ok_and(|v| v.first().is_some_and(|b| b & 1 == 1));
    run.eq_ignore_ascii_case(&command(engine)) && !off
}

pub fn set(name: &str, engine: &Path, on: bool) -> Result<()> {
    if on && !engine.is_file() { return Err("The engine is missing. Reinstall WinThemr to fix this.".into()); }
    // The person just chose, so an older choice in Task Manager no longer counts.
    if let Ok(key) = CURRENT_USER.options().read().write().open(APPROVED) { let _ = key.remove_value(name); }
    let key = CURRENT_USER.create(RUN).map_err(words)?;
    if on { return key.set_string(name, command(engine)).map_err(words); }
    if key.get_value(name).is_ok() { key.remove_value(name).map_err(words)?; }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_switches_on_and_off() {
        // Its own name, so the test never touches a real entry.
        let name = format!("WinThemr test {}", std::process::id());
        let engine = std::env::current_exe().unwrap();
        assert!(!is_on(&name, &engine));
        set(&name, &engine, true).unwrap();
        assert!(is_on(&name, &engine));
        assert_eq!(CURRENT_USER.open(RUN).unwrap().get_string(&name).unwrap(), format!("\"{}\"", engine.display()));
        assert!(!is_on(&name, Path::new(r"C:\elsewhere\winthemr-engine.exe")));
        set(&name, &engine, false).unwrap();
        assert!(!is_on(&name, &engine));
        set(&name, &engine, false).unwrap();
        assert!(set(&name, Path::new(r"C:\not here.exe"), true).is_err());
    }
}
