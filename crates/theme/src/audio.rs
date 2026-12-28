//! Sounds and music that WinThemr itself plays. When they play is decided by
//! the rules in `Theme::rules` and in scenes; this is how they play.
use crate::{model::AssetRef, scene::Condition};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Audio {
    /// 0..1, for everything. The person's own volume and mute come on top.
    pub volume: f32,
    pub effects: f32,
    pub music_volume: f32,
    pub music: Vec<Playlist>,
    /// Turn our music down or off while other apps play: off | lower | pause
    pub when_others_play: String,
    pub mute_in_full_screen: bool,
    /// "HH:mm" to "HH:mm" without any sound. Empty = never.
    pub quiet_from: String,
    pub quiet_to: String,
}
impl Default for Audio {
    fn default() -> Self { Self { volume: 0.7, effects: 1.0, music_volume: 0.5, music: vec![], when_others_play: "pause".into(),
        mute_in_full_screen: true, quiet_from: String::new(), quiet_to: String::new() } }
}

/// Plays by itself while all of `only_if` are true, or only when a rule says so.
/// If several could play, the first in the list wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub tracks: Vec<AssetRef>,
    pub shuffle: bool,
    pub volume: f32,
    /// Seconds to fade in, out and between tracks.
    pub fade: f32,
    /// Silence between tracks, in seconds.
    pub gap: f32,
    pub auto: bool,
    pub only_if: Vec<Condition>,
}
impl Default for Playlist {
    fn default() -> Self { Self { id: String::new(), name: String::new(), tracks: vec![], shuffle: false, volume: 1.0, fade: 2.0, gap: 0.0, auto: true, only_if: vec![] } }
}
