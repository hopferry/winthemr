//! The per-user "starts with Windows" entry: the engine, quoted, no arguments.
//! Setup writes and removes the same entry (`apps/setup/.../win/registry.rs`).
//!
//! A look needs the engine, so it switches this on by itself. Only somebody who
//! said no, here or in Task Manager, is left alone. That no is kept in Task
//! Manager's own switch, so there is one answer and both places show it.
use crate::{words, Result};
use std::path::Path;
use windows_registry::{Type, CURRENT_USER};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for the same entry. An odd first byte means off.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// What Task Manager writes, without the time.
const OFF: [u8; 12] = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub const NAME: &str = "WinThemr";

fn command(engine: &Path) -> String { format!("\"{}\"", engine.display()) }

/// Whether Windows will really start this engine at sign-in.
pub fn is_on(name: &str, engine: &Path) -> bool {
    let run = CURRENT_USER.open(RUN).and_then(|k| k.get_string(name)).unwrap_or_default();
    run.eq_ignore_ascii_case(&command(engine)) && !refused(name)
}
fn refused(name: &str) -> bool { CURRENT_USER.open(APPROVED).and_then(|k| k.get_value(name)).is_ok_and(|v| v.first().is_some_and(|b| b & 1 == 1)) }

/// A look was applied: from now on it has to come back at sign-in.
pub fn follow_look(name: &str, engine: &Path) -> Result<()> { if refused(name) { Ok(()) } else { set(name, engine, true) } }
/// The look is gone, so there is nothing to start. A no stays a no.
pub fn look_gone(name: &str, engine: &Path) -> Result<()> { if is_on(name, engine) { forget(name) } else { Ok(()) } }
fn forget(name: &str) -> Result<()> { CURRENT_USER.create(RUN).and_then(|k| k.remove_value(name)).map_err(words) }

pub fn set(name: &str, engine: &Path, on: bool) -> Result<()> {
    if on && !engine.is_file() { return Err("The engine is missing. Reinstall WinThemr to fix this.".into()); }
    let switch = CURRENT_USER.create(APPROVED).map_err(words)?;
    if !on { return switch.set_bytes(name, Type::Bytes, &OFF).map_err(words); }
    // The person just chose, so an older no no longer counts.
    if switch.get_value(name).is_ok() { switch.remove_value(name).map_err(words)?; }
    CURRENT_USER.create(RUN).and_then(|k| k.set_string(name, command(engine))).map_err(words)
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
        follow_look(&name, &engine).unwrap();
        assert!(!is_on(&name, &engine), "a look does not overrule the person");
        set(&name, &engine, true).unwrap();
        look_gone(&name, &engine).unwrap();
        assert!(!is_on(&name, &engine));
        follow_look(&name, &engine).unwrap();
        assert!(is_on(&name, &engine), "nobody said no, so a look comes back");
        look_gone(&name, &engine).unwrap();
        assert!(set(&name, Path::new(r"C:\not here.exe"), true).is_err());
    }
}
