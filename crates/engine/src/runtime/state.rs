//! What survives a restart: the applied theme, and signs of a crash loop.
use crate::render::{ThemeCtx, Turn};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use winthemr_theme::{builtin, load_dir, safe, Theme};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    pub theme: Option<Theme>,
    pub root: PathBuf,
    /// Ids of the widgets the user moved on the desktop.
    pub placed: Vec<String>,
    /// The look that was on when the engine ended. Nothing of it is on now.
    pub resting: Option<Look>,
    /// Which side of a look with a day and a night Windows' settings show.
    pub night: Option<bool>,
    /// Windows' settings do not match `theme` yet. Still set at the start, it
    /// means the PC went off in the middle of applying.
    pub unfinished: bool,
    /// The version of WinThemr that ran last. A new one may do more for a look.
    pub version: String,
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

    /// The look as it is on the side Windows shows now.
    pub fn side(&self) -> Theme { self.theme.as_ref().map(|t| t.side(self.night == Some(true))).unwrap_or_default() }

    /// Takes the look off but remembers it. False when there was none.
    pub fn rest(&mut self) -> bool {
        (self.unfinished, self.night) = (false, None);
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
    pub fn forget(&mut self) { *self = Self { bad_starts: std::mem::take(&mut self.bad_starts), version: std::mem::take(&mut self.version), ..Self::default() }; }

    /// After an update the look that is on is applied once more in full.
    pub fn meet(&mut self, version: &str) {
        if self.version == version { return; }
        self.unfinished |= self.theme.is_some();
        self.version = version.into();
    }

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
/// named `mine` into their folder), may open things without asking. Any other
/// look loses what it may not even ask for before a part of the engine sees it:
/// showing the icon of a file on a server already signs in to that server.
pub fn context(mut theme: Theme, root: &Path) -> ThemeCtx {
    let trusted = root.as_os_str().is_empty() || is_mine(root);
    if !trusted { for gone in safe::disarm(&mut theme, safe::may_ask) { crate::log!("this look may not open {gone}"); } }
    ThemeCtx { theme, root: root.to_path_buf(), trusted, turn: Turn::default() }
}

pub fn is_mine(root: &Path) -> bool { root.join("mine").is_file() }

/// Finds the theme an action names: `builtin:<id>` or a library id. A path
/// could lead to a folder that says of itself that it may be trusted.
pub fn named(id: &str) -> Result<(Theme, PathBuf)> {
    anyhow::ensure!(safe::theme_id(id), "There is no theme named {}", safe::one_line(id, 60));
    let dir = library().join(id);
    if !id.starts_with("builtin:") && dir.join("theme.json").is_file() { return Ok((load_dir(&dir)?, dir)); }
    let theme = built_in(id.strip_prefix("builtin:").unwrap_or(id));
    Ok((theme.with_context(|| format!("There is no theme named {id}"))?, PathBuf::new()))
}

/// Finds a theme by `builtin:<id>`, library id, folder or `theme.json` path.
/// Only for the command line; actions use `named`.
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
    fn the_side_goes_with_the_look() {
        let mut theme = Theme::default();
        theme.day_night = Some(winthemr_theme::DayNight { on: true, ..Default::default() });
        theme.day_night.as_mut().unwrap().other.palette.insert("bg".into(), "#000000".into());
        let mut s = State { theme: Some(theme), night: Some(true), ..Default::default() };
        assert_eq!(s.side().palette["bg"], "#000000");
        s.night = Some(false);
        assert_ne!(s.side().palette["bg"], "#000000");
        s.rest();
        assert!(s.night.is_none(), "nothing of it is on, so no side is");
        s.wake();
        assert!(s.theme.as_ref().unwrap().day_night.is_some(), "it keeps both sides");
        s.forget();
        assert_eq!(s.side(), Theme::default());
    }
    #[test]
    fn a_shared_look_is_disarmed_and_can_only_name_looks_by_id() {
        use winthemr_theme::{Action, LaunchItem};
        let dir = std::env::temp_dir().join(format!("winthemr-context-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let open = |target: &str| Action::Open { target: target.into() };
        let mut theme = Theme::default();
        theme.dock.items = [open(r"\\evil.example\share\a.exe"), open("ms-msdt:x"), open("notepad.exe"), open(r"C:\Games")].map(|action| LaunchItem { action, ..Default::default() }).into();
        let left = |cx: &ThemeCtx| cx.theme.dock.items.iter().filter(|i| i.action != Action::None).count();
        let shared = context(theme.clone(), &dir);
        assert!(!shared.trusted && left(&shared) == 2);
        std::fs::write(dir.join("theme.json"), "{}").unwrap();
        std::fs::write(dir.join("mine"), "").unwrap();
        let mine = context(theme, &dir);
        assert!(mine.trusted && left(&mine) == 4, "the person's own look stays as it is");
        for bad in [dir.to_str().unwrap(), r"\\evil.example\share\look", "..", ""] { assert!(named(bad).is_err(), "{bad}"); }
        assert!(named("linen").is_ok() && named("builtin:linen").is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn an_update_applies_the_look_again_once() {
        let mut s = State::default();
        s.meet("1.0.0");
        assert!(!s.unfinished, "nothing is on");
        s.theme = Some(Theme::default());
        s.meet("1.0.0");
        assert!(!s.unfinished);
        s.meet("1.1.0");
        assert!(s.unfinished && s.version == "1.1.0");
    }
    #[test]
    fn three_quick_crashes_are_a_loop() {
        let mut s = State::default();
        assert!(!s.begin(1000) && !s.begin(1010) && !s.begin(1020) && s.begin(1030));
        assert!(!State { bad_starts: vec![1, 2, 3], ..Default::default() }.begin(1000));
    }
}
