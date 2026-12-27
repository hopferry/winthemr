//! What ships inside WinThemr, in the shape the page expects.
use serde::Serialize;
use winthemr_theme::{builtin::{self, LaunchPreset, SoundPack, WallpaperPreset, WidgetPreset}, cursor::CursorArt, Theme};

#[derive(Serialize)]
pub struct Shader { id: &'static str, source: &'static str }

#[derive(Serialize)]
pub struct Content {
    themes: &'static [Theme],
    widgets: &'static [WidgetPreset],
    wallpapers: &'static [WallpaperPreset],
    launchers: &'static [LaunchPreset],
    cursors: &'static [CursorArt],
    sounds: &'static [SoundPack],
    shaders: Vec<Shader>,
    images: Vec<&'static str>,
    icons: Vec<&'static str>,
}

pub fn all() -> Content {
    Content {
        themes: builtin::themes(), widgets: builtin::widgets(), wallpapers: builtin::wallpapers(), launchers: builtin::docks(), cursors: builtin::cursor_sets(), sounds: builtin::sounds(),
        shaders: builtin::shaders().iter().map(|s| Shader { id: &s.id, source: s.source }).collect(),
        images: builtin::asset_ids("image"), icons: builtin::asset_ids("icon"),
    }
}
