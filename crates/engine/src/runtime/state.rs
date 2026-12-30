//! What survives a restart: the applied theme, and signs of a crash loop.
use crate::render::ThemeCtx;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use winthemr_theme::{builtin, load_dir, Theme};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    pub theme: Option<Theme>,
    pub root: PathBuf,
    /// Ids of the widgets the user moved on the desktop.
    pub placed: Vec<String>,
    /// The look that was on when the engine ended. Nothing of it is on now.
    pub resting: Option<Look>,
    /// Windows' settings do not match `theme` yet. Still set at the start, it
    /// means the PC went off in the middle of applying.
    pub unfinished: bool,
    /// Unix times of recent starts that did not end well.
    pub bad_starts: Vec<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Look { pub theme: Theme, pub root: PathBuf, pub placed: Vec<String> }

/// This many failed starts in a row within the window mean something is wrong.
const LOOP: usize = 3;
const WINDOW: u64 = 180;

impl State {
    fn file() -> PathBuf { winthemr_system::data_dir().join("state.json") }
    pub fn load() -> Self {
        std::fs::read(Self::file()).ok().and_then(|b| serde_json::from_slice(&b).inspect_err(|e| crate::log!("state: {e}")).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let (file, aside) = (Self::file(), Self::file().with_extension("tmp"));
        let write = || -> Result<()> {
            std::fs::create_dir_all(file.parent().context("no folder")?)?;
            std::fs::write(&aside, serde_json::to_vec_pretty(self)?)?;
            Ok(std::fs::rename(&aside, &file)?)
        };
        if let Err(e) = write() { crate::log!("state: {e:#}"); }
    }

    /// Takes the look off but remembers it. False when there was none.
    pub fn rest(&mut self) -> bool {
        self.unfinished = false;
        let Some(theme) = self.theme.take() else { return false };
        self.resting = Some(Look { theme, root: std::mem::take(&mut self.root), placed: std::mem::take(&mut self.placed) });
        true
    }
    /// Puts a resting look on again, settings included.
    pub fn wake(&mut self) {
        if self.theme.is_some() { return; }
        let Some(look) = self.resting.take() else { return };
        (self.theme, self.root, self.placed, self.unfinished) = (Some(look.theme), look.root, look.placed, true);
    }
    /// Back to normal: nothing is on and nothing waits.
    pub fn forget(&mut self) { *self = Self { bad_starts: std::mem::take(&mut self.bad_starts), ..Self::default() }; }

    /// Notes this start. True when the last ones all ended in a crash.
    pub fn begin(&mut self, now: u64) -> bool {
        self.bad_starts.retain(|t| now.saturating_sub(*t) < WINDOW);
        let looping = self.bad_starts.len() >= LOOP;
        self.bad_starts.push(now);
        looping
    }
    /// It has been running well for a while, or was closed on purpose.
    pub fn is_fine(&mut self) { if !self.bad_starts.is_empty() { self.bad_starts.clear(); self.save(); } }
}

pub fn unix_now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Built-in themes, and themes made on this PC (the studio puts an empty file
/// named `mine` into their folder), may open things without asking.
pub fn context(theme: Theme, root: &Path) -> ThemeCtx {
    ThemeCtx { theme, root: root.to_path_buf(), trusted: root.as_os_str().is_empty() || is_mine(root) }
}

pub fn is_mine(root: &Path) -> bool { root.join("mine").is_file() }

/// Finds a theme by `builtin:<id>`, library id, folder or `theme.json` path.
pub fn find(name: &str) -> Result<(Theme, PathBuf)> {
    if let Some(id) = name.strip_prefix("builtin:") { return Ok((built_in(id).with_context(|| format!("There is no built-in theme named {id}"))?, PathBuf::new())); }
    let path = Path::new(name);
    let dir = if path.is_dir() { path.to_path_buf() } else if path.file_name().is_some_and(|n| n == "theme.json") { path.parent().map(Path::to_path_buf).unwrap_or_default() }
        else if !name.contains(['/', '\\', ':']) && library().join(name).is_dir() { library().join(name) }
        else { return built_in(name).map(|t| (t, PathBuf::new())).with_context(|| format!("There is no theme at {name}")); };
    let dir = std::path::absolute(&dir)?;
    Ok((load_dir(&dir)?, dir))
}
fn built_in(id: &str) -> Option<Theme> { builtin::themes().iter().find(|t| t.meta.id == id).cloned() }
pub fn library() -> PathBuf { winthemr_system::data_dir().join("library") }

/// The theme after this one: the user's own first, then the built-in ones.
pub fn next_after(id: &str) -> Option<String> {
    let mut own: Vec<String> = std::fs::read_dir(library()).map(|d| d.flatten().filter(|e| e.path().join("theme.json").is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    own.sort();
    let all: Vec<String> = own.into_iter().chain(builtin::themes().iter().map(|t| format!("builtin:{}", t.meta.id))).collect();
    let at = all.iter().position(|t| t.strip_prefix("builtin:").unwrap_or(t) == id).map_or(0, |i| i + 1);
    all.get(at % all.len().max(1)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_look_rests_and_wakes_whole() {
        let mut s = State { theme: Some(Theme::default()), root: "x".into(), placed: vec!["clock".into()], ..Default::default() };
        assert!(s.rest() && s.theme.is_none() && s.placed.is_empty() && !s.rest(), "resting twice keeps the look");
        s.wake();
        assert!(s.theme.is_some() && s.resting.is_none() && s.unfinished, "its settings have to be applied again");
        assert_eq!((s.root.clone(), s.placed.clone()), (PathBuf::from("x"), vec!["clock".to_string()]));
        s.rest();
        s.forget();
        s.wake();
        assert!(s.theme.is_none());
    }
    #[test]
    fn three_quick_crashes_are_a_loop() {
        let mut s = State::default();
        assert!(!s.begin(1000) && !s.begin(1010) && !s.begin(1020) && s.begin(1030));
        assert!(!State { bad_starts: vec![1, 2, 3], ..Default::default() }.begin(1000));
    }
}
