//! The built-in themes offered as a first look.
use crate::{log, win::{paths, process}};
use std::{fs, time::Duration};
use winthemr_theme::{ipc::{Request, Response}, Theme, Wallpaper};

pub fn find(id: &str) -> Option<Theme> {
    winthemr_theme::builtin::themes().iter().find(|t| t.meta.id == id).cloned()
}

/// Shown first, in this order, if they exist. Others fill the row.
const FAVOURITES: [&str; 0] = [];
const SHOWN: usize = 5;

pub fn choices() -> Vec<&'static Theme> {
    let all = winthemr_theme::builtin::themes();
    let rank = |t: &Theme| FAVOURITES.iter().position(|id| *id == t.meta.id).unwrap_or(FAVOURITES.len());
    let mut chosen: Vec<_> = all.iter().collect();
    chosen.sort_by_key(|t| rank(t));
    chosen.truncate(SHOWN);
    chosen
}

/// The shader behind a theme's wallpaper, for the animated preview.
pub fn shader_source(theme: &Theme) -> Option<&'static str> {
    let Wallpaper::Shader { asset, .. } = &theme.wallpapers.first()?.source else { return None };
    let id = asset.strip_prefix("builtin:shader/")?;
    winthemr_theme::builtin::shaders().iter().find(|s| s.id == id).map(|s| s.source)
}

/// Asks the running engine to show a theme. Returns warnings in plain words.
pub fn apply(id: &str) -> Vec<String> {
    const LATER: &str = "WinThemr is installed, but the look couldn't be applied yet. You can pick it in WinThemr.";
    let Some(theme) = find(id) else { return vec![format!("There is no built-in look called \"{id}\".")] };
    let root = paths::data_dir().join("library").join(id);
    let file = root.join("theme.json");
    // An edited copy from an earlier install belongs to the user.
    let theme = match fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        Some(edited) => edited,
        None => {
            let saved = fs::create_dir_all(&root).and_then(|_| fs::write(&file, serde_json::to_vec_pretty(&theme)?));
            if let Err(e) = saved { log::line(format!("couldn't save the theme: {e}")); return vec![LATER.into()]; }
            theme
        }
    };
    if !process::wait_for_engine(Duration::from_secs(12)) { log::line("engine doesn't answer"); return vec![LATER.into()]; }
    let request = Request::Apply { theme: Box::new(theme), root: root.display().to_string() };
    match process::ask_engine(&request, Duration::from_secs(45)) {
        Ok(Response::Applied { warnings }) => warnings,
        Ok(Response::Ok) => vec![],
        other => { log::line(format!("apply: {other:?}")); vec![LATER.into()] }
    }
}
