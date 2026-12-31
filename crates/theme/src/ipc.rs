//! Messages between the studio and the engine: one JSON object per line over
//! the per-user named pipe `\\.\pipe\winthemr-<user SID>`.
use crate::model::Theme;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    Ping,
    /// Show a theme without touching Windows settings or saving it.
    /// `root` is the unpacked theme folder that asset paths resolve against.
    /// With `while_connected` it ends when this connection does, so a studio
    /// that crashes leaves no half-made look behind.
    /// Of a look with two sides it shows the one that is due, or the one `night` names.
    Preview { theme: Box<Theme>, root: String, #[serde(default)] while_connected: bool, #[serde(default)] night: Option<bool> },
    /// Take a restore point, apply everything, and remember it for next start.
    Apply { theme: Box<Theme>, root: String },
    /// Go back to the last applied theme after a preview.
    CancelPreview,
    /// Undo everything WinThemr changed.
    RestoreWindows,
    /// Let the user drag and resize widgets on the real desktop.
    EditMode { on: bool },
    Pause { on: bool },
    Stats,
    /// The person's own volume (0..1) and mute for everything WinThemr plays.
    /// Leave both out to only ask. Answers with `Response::Sound`.
    Sound { #[serde(default)] volume: Option<f32>, #[serde(default)] muted: Option<bool> },
    /// Play a sound once, to hear what it is like.
    TrySound { asset: String, #[serde(default)] root: String, #[serde(default = "one")] volume: f32 },
    /// What the sun does here today. Answers with `Response::Sun`. With a `city`
    /// it is looked up first and kept; an empty one goes back to Windows' region.
    Sun { #[serde(default)] city: Option<String> },
    /// Stop, but leave Windows' settings as they are: an update starts the
    /// engine again right away.
    Quit,
    /// Take the whole look off, remember it for the next start, and stop.
    Leave,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Response {
    Ok,
    Pong { version: String },
    Error { message: String },
    /// Things that could not be applied, in plain words. The rest was applied.
    Applied { warnings: Vec<String> },
    Stats(Stats),
    Sound { volume: f32, muted: bool },
    Sun(SunTimes),
}

/// Local times as "HH:mm". Without either of them, `up` tells what the sun does all day.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SunTimes {
    /// False when nobody knows where this PC is; then the set times count.
    pub known: bool,
    /// The city somebody typed, or empty for the region set in Windows.
    pub city: String,
    pub rise: Option<String>,
    pub set: Option<String>,
    pub up: bool,
}

/// Pushed to a connected studio without being asked.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Event {
    /// The user dragged or resized it on the desktop. Position and size are the
    /// widget's own fields; resizing there changes only `scale`.
    WidgetMoved { id: String, x: f32, y: f32, width: f32, height: f32, monitor: u32, #[serde(default = "one")] scale: f32 },
    WidgetSelected { id: String },
    HookDisabled { reason: String },
    /// Something the user may want to know, in plain words (a hotkey that is
    /// already taken, for example).
    Notice { message: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stats {
    pub cpu_percent: f32,
    pub memory_mb: f32,
    pub fps: f32,
    pub paused: bool,
    pub hook_active: bool,
    pub widgets: Vec<WidgetCost>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WidgetCost { pub id: String, pub ms_per_second: f32 }

fn one() -> f32 { 1.0 }
