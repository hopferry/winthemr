//! Remembers what the user allowed a theme from someone else to do. The
//! question is an ordinary Windows dialog on its own thread.
use crate::render::Poster;
use winthemr_theme::safe::Patience;
use std::{collections::BTreeSet, path::PathBuf, sync::{Mutex, MutexGuard, OnceLock}};
use windows::{core::{w, HSTRING}, Win32::UI::WindowsAndMessaging::*};

/// Sent back to the component that asked.
pub struct Answer { pub key: String, pub allowed: bool }

struct Memory { allowed: BTreeSet<String>, asking: BTreeSet<String>, patience: Patience }

fn file() -> PathBuf { winthemr_system::data_dir().join("allowed.json") }
fn memory() -> MutexGuard<'static, Memory> {
    static MEMORY: OnceLock<Mutex<Memory>> = OnceLock::new();
    MEMORY.get_or_init(|| {
        let allowed = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Mutex::new(Memory { allowed, asking: BTreeSet::new(), patience: Patience::default() })
    }).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_allowed(key: &str) -> bool { memory().allowed.contains(key) }

/// Whether opening this needs no question any more.
pub fn may_open(trusted: bool, target: &str) -> bool { trusted || is_allowed(&format!("open:{target}")) }

/// Asks once; a second click while the dialog is open does nothing. Questions
/// come one at a time, and stop after a few refusals: a theme must not be able
/// to fill the screen with them until somebody gives in.
pub fn ask(poster: &Poster, component: Option<&'static str>, key: String, question: String) {
    static ONE: Mutex<()> = Mutex::new(());
    {
        let mut m = memory();
        // Clicks do not queue up behind each other; scripts wait their turn.
        if component.is_none() && m.asking.iter().any(|k| k.starts_with("open:")) || !m.asking.insert(key.clone()) { return; }
    }
    let poster = poster.clone();
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        let flags = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND | MB_TOPMOST;
        let turn = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let asked = !memory().patience.is_over();
        let allowed = asked && unsafe { MessageBoxW(None, &HSTRING::from(question), w!("WinThemr"), flags) } == IDYES;
        if !asked { crate::log!("three questions were refused, so this one was not asked: {key}"); }
        {
            let mut m = memory();
            if asked { m.patience.answered(allowed); }
            // Scripts are looked at after every change of the theme; a refusal
            // lasts until the engine starts again. A click may ask again.
            if allowed || component.is_none() { m.asking.remove(&key); }
            if allowed {
                m.allowed.insert(key.clone());
                if let Ok(json) = serde_json::to_vec_pretty(&m.allowed) { let _ = std::fs::write(file(), json); }
            }
        }
        drop(turn);
        let answer = Answer { key, allowed };
        match component { Some(name) => poster.to(name, answer), None => poster.to_controller(answer) }
    });
}
