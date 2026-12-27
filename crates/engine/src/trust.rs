//! Remembers what the user allowed a theme from someone else to do. The
//! question is an ordinary Windows dialog on its own thread.
use crate::render::Poster;
use std::{collections::BTreeSet, path::PathBuf, sync::{Mutex, MutexGuard, OnceLock}};
use windows::{core::{w, HSTRING}, Win32::UI::WindowsAndMessaging::*};

/// Sent back to the component that asked.
pub struct Answer { pub key: String, pub allowed: bool }

struct Memory { allowed: BTreeSet<String>, asking: BTreeSet<String> }

fn file() -> PathBuf { winthemr_system::data_dir().join("allowed.json") }
fn memory() -> MutexGuard<'static, Memory> {
    static MEMORY: OnceLock<Mutex<Memory>> = OnceLock::new();
    MEMORY.get_or_init(|| {
        let allowed = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Mutex::new(Memory { allowed, asking: BTreeSet::new() })
    }).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_allowed(key: &str) -> bool { memory().allowed.contains(key) }

/// Asks once; a second click while the dialog is open does nothing.
pub fn ask(poster: &Poster, component: Option<&'static str>, key: String, question: String) {
    if !memory().asking.insert(key.clone()) { return; }
    let poster = poster.clone();
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        let flags = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND | MB_TOPMOST;
        let allowed = unsafe { MessageBoxW(None, &HSTRING::from(question), w!("WinThemr"), flags) } == IDYES;
        {
            let mut m = memory();
            // Scripts are looked at after every change of the theme; a refusal
            // lasts until the engine starts again. A click may ask again.
            if allowed || component.is_none() { m.asking.remove(&key); }
            if allowed {
                m.allowed.insert(key.clone());
                if let Ok(json) = serde_json::to_vec_pretty(&m.allowed) { let _ = std::fs::write(file(), json); }
            }
        }
        let answer = Answer { key, allowed };
        match component { Some(name) => poster.to(name, answer), None => poster.to_controller(answer) }
    });
}
