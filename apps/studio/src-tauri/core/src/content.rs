//! What ships inside WinThemr, in the shape the page expects.
use serde::Serialize;
use winthemr_theme::{builtin::{self, LaunchPreset, RuleSet, SoundPack, WallpaperPreset, WidgetPreset}, cursor::CursorArt, Theme};

#[derive(Serialize)]
pub struct Shader { id: &'static str, source: &'static str }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Content {
    themes: &'static [Theme],
    widgets: &'static [WidgetPreset],
    wallpapers: &'static [WallpaperPreset],
    launchers: &'static [LaunchPreset],
    cursors: &'static [CursorArt],
    sounds: &'static [SoundPack],
    shaders: Vec<Shader>,
    /// Ways for windows to open and close.
    moves: Vec<Shader>,
    images: Vec<&'static str>,
    icons: Vec<&'static str>,
    sound_files: Vec<&'static str>,
    music: Vec<&'static str>,
    rule_sets: &'static [RuleSet],
    icon_packs: Vec<Pack>,
}

#[derive(Serialize)]
pub struct Pack { id: &'static str, roles: &'static [&'static str] }

pub fn all() -> Content {
    Content {
        themes: builtin::themes(), widgets: builtin::widgets(), wallpapers: builtin::wallpapers(), launchers: builtin::docks(), cursors: builtin::cursor_sets(), sounds: builtin::sounds(),
        shaders: builtin::shaders().iter().map(|s| Shader { id: &s.id, source: s.source }).collect(),
        moves: builtin::moves().iter().map(|m| Shader { id: &m.id, source: m.source }).collect(),
        images: builtin::asset_ids("image"), icons: builtin::asset_ids("icon"),
        sound_files: builtin::asset_ids("sound"), music: builtin::asset_ids("music"), rule_sets: builtin::rule_sets(), icon_packs: builtin::icon_packs().iter().map(|(id, roles)| Pack { id, roles }).collect(),
    }
}
