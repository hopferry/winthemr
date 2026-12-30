//! Content that ships inside WinThemr. Everything is loaded once, on first use.
use crate::{asset::Asset, cursor::CursorArt, moves, shader, Dock, StartMenu, Taskbar, Theme, Wallpaper, Widget};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::sync::OnceLock;

mod embedded { include!(concat!(env!("OUT_DIR"), "/content.rs")); }

/// A ready-made widget the user can drop on the desktop.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WidgetPreset {
    pub id: String,
    pub name: String,
    /// clock | system | media | weather | productivity | fun | decor
    pub category: String,
    pub description: String,
    pub widget: Widget,
}

/// Rules someone can switch on in one click. Switching a set on adds its rules
/// to the theme and its playlists to `audio.music`; both carry ids and names of
/// their own, so switching it off finds them again.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RuleSet {
    pub id: String,
    pub name: String,
    pub description: String,
    /// clicks | nature | time | windows | music | fun
    pub category: String,
    pub rules: Vec<crate::scene::Rule>,
    pub music: Vec<crate::audio::Playlist>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WallpaperPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub wallpaper: Wallpaper,
}

/// Used in a wallpaper as `builtin:shader/<id>`.
#[derive(Debug, Clone)]
pub struct Shader { pub id: String, pub source: &'static str, pub params: Vec<shader::Param> }

/// A ready-made way to launch things: any mix of taskbar, Start and dock.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaunchPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub taskbar: Option<Taskbar>,
    pub start: Option<StartMenu>,
    pub dock: Option<Dock>,
}

/// Sounds for Windows events. `events` holds (event name, asset reference);
/// a silent pack has no events and `silent` set.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SoundPack {
    pub id: String,
    pub name: String,
    pub description: String,
    pub silent: bool,
    pub events: std::collections::BTreeMap<String, String>,
}

fn files(folder: &'static str) -> impl Iterator<Item = (&'static str, &'static [u8])> {
    embedded::FILES.iter().copied().filter(move |(name, _)| name.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/')))
}

/// Built-in files are checked by tests, so a broken one is our bug, not the user's.
fn load<T: DeserializeOwned>(folder: &'static str) -> Vec<T> {
    files(folder).filter(|(name, _)| name.ends_with(".json"))
        .map(|(name, bytes)| serde_json::from_slice(bytes).unwrap_or_else(|e| panic!("built-in {name}: {e}"))).collect()
}

macro_rules! collection {
    ($(#[$doc:meta])* $name:ident, $kind:ty, $folder:literal) => {
        $(#[$doc])*
        pub fn $name() -> &'static [$kind] {
            static ALL: OnceLock<Vec<$kind>> = OnceLock::new();
            ALL.get_or_init(|| load($folder))
        }
    };
}
collection!(/** Full themes. Their assets are all `builtin:`, so any root works. */ themes, Theme, "themes");
collection!(widgets, WidgetPreset, "widgets");
collection!(wallpapers, WallpaperPreset, "wallpapers");
collection!(cursor_sets, CursorArt, "cursors");
collection!(docks, LaunchPreset, "docks");
collection!(sounds, SoundPack, "sounds");
collection!(rule_sets, RuleSet, "rules");

pub fn shaders() -> &'static [Shader] {
    static ALL: OnceLock<Vec<Shader>> = OnceLock::new();
    ALL.get_or_init(|| files("shaders").filter_map(|(name, bytes)| {
        let id = name.strip_prefix("shaders/")?.strip_suffix(".hlsl")?;
        let source = std::str::from_utf8(bytes).ok()?;
        Some(Shader { id: id.into(), source, params: shader::params(source) })
    }).collect())
}

/// Ways for a window to open and close; see `content/moves/README.md`.
pub fn moves() -> &'static [moves::Effect] {
    static ALL: OnceLock<Vec<moves::Effect>> = OnceLock::new();
    ALL.get_or_init(|| files("moves").filter_map(|(name, bytes)| {
        let id = name.strip_prefix("moves/")?.strip_suffix(".hlsl")?;
        Some(moves::Effect::read(id, std::str::from_utf8(bytes).ok()?))
    }).collect())
}

/// Built-in icon packs: the id, and the roles it has a picture for. One picture
/// is `builtin:iconpack/<id>/<role>`.
pub fn icon_packs() -> &'static [(&'static str, Vec<&'static str>)] {
    static ALL: OnceLock<Vec<(&'static str, Vec<&'static str>)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut packs: Vec<(&str, Vec<&str>)> = vec![];
        // Files are sorted, so one pack's pictures follow each other.
        for (name, _) in files("iconpacks") {
            let Some((id, role)) = name["iconpacks/".len()..].strip_suffix(".png").and_then(|n| n.split_once('/')) else { continue };
            match packs.last_mut() {
                Some((last, roles)) if *last == id => roles.push(role),
                _ => packs.push((id, vec![role])),
            }
        }
        packs
    })
}

/// Every built-in font file, by name. Text finds them by family name.
pub fn fonts() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    files("fonts").filter(|(name, _)| name.ends_with(".ttf") || name.ends_with(".otf"))
}

/// The pack that lends its pictures to a dock or Start menu of a theme without one.
const PLAIN: &str = "linen";

/// Looks up `<kind>/<id>`: shader, image, icon, iconpack, sound,
/// music, or preview. `icon/<role>` is a picture of the plain pack; themes from
/// before the packs also say `-light`, `-dark` and roles that have no picture now.
/// `preview/theme/<id>` and `preview/wallpaper/<id>` are pictures for galleries.
pub(crate) fn asset(reference: &str) -> Option<Asset> {
    let (kind, id) = reference.split_once('/')?;
    if kind == "icon" {
        let role = id.trim_end_matches("-light").trim_end_matches("-dark");
        return [role, "other"].iter().find_map(|r| asset(&format!("iconpack/{PLAIN}/{r}")));
    }
    let (folder, extensions): (_, &[&str]) = match kind {
        "shader" => ("shaders", &["hlsl"]),
        "image" => ("images", &["jpg", "png"]),
        "iconpack" => ("iconpacks", &["png"]),
        "font" => ("fonts", &["ttf", "otf"]),
        "sound" => ("sounds", &["ogg", "wav"]),
        "music" => ("music", &["ogg"]),
        "preview" => ("images/preview", &["jpg"]),
        _ => return None,
    };
    extensions.iter().find_map(|extension| {
        let wanted = format!("{folder}/{id}.{extension}");
        embedded::FILES.iter().find(|(name, _)| *name == wanted).map(|&(name, bytes)| Asset::Builtin { name, bytes })
    })
}

/// Ids of one asset kind, for pickers: `image`, `icon`, `sound` (`<set>/<name>`),
/// `music` and so on.
pub fn asset_ids(kind: &str) -> Vec<&'static str> {
    if kind == "icon" { return icon_packs().iter().find(|(id, _)| *id == PLAIN).map_or(vec![], |(_, roles)| roles.clone()); }
    let (folder, sets) = match kind { "shader" => ("shaders", false), "image" => ("images", false), "sound" => ("sounds", true), "music" => ("music", false), _ => return vec![] };
    files(folder).filter_map(|(name, _)| {
        let (id, extension) = name.strip_prefix(folder)?.strip_prefix('/')?.rsplit_once('.')?;
        (id.contains('/') == sets && !["json", "txt"].contains(&extension)).then_some(id)
    }).collect()
}
