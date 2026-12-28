//! Living wallpapers. A scene is a stage with actors on it. It can be a still
//! picture, move on its own, react to the pointer, or all of these; with
//! `interactive` off it only moves. Everything happens through one idea that is
//! also used for sounds and music: *when* this, *if* that, *do* these things.
use crate::model::{Action, AssetRef, Color, Fill, Fit, Layer, Particles};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Scene {
    /// The stage in its own units. Every position below uses them.
    pub width: f32,
    pub height: f32,
    pub fit: Fit,
    /// Scale with hard pixels, for pixel art.
    pub pixelated: bool,
    /// Off = nothing moves by itself: no `moves`, weather or playing sprites.
    /// What the pointer starts still happens. Both off is a still picture.
    pub animated: bool,
    /// Off = it still moves and plays, but ignores the pointer.
    pub interactive: bool,
    pub background: Option<AssetRef>,
    pub fill: Fill,
    /// How far the closest actors shift with the pointer, in stage units.
    pub parallax: f32,
    /// Named areas: where animals may walk, where things may be dropped.
    pub zones: Vec<Zone>,
    pub actors: Vec<Actor>,
    /// Rain, snow, leaves... in front of everything.
    pub weather: Option<Particles>,
    /// Colour laid over the stage by time of day.
    pub light: Vec<Light>,
    /// Screens of a menu. Actors with a `page` show only on that one.
    pub pages: Vec<String>,
    /// none | fade | slide | zoom
    pub page_change: String,
    /// Values that rules, texts (`{state.eggs}`) and scripts share.
    pub state: BTreeMap<String, Value>,
    /// Names from `state` that are kept after a restart, on this PC only.
    pub remember: Vec<String>,
    pub rules: Vec<Rule>,
    /// Optional sandboxed Rhai script; see docs/SCRIPTING.md.
    pub script: Option<String>,
    pub permissions: Vec<String>,
}
impl Default for Scene {
    fn default() -> Self { Self { width: 1920.0, height: 1080.0, fit: Fit::Cover, pixelated: false, animated: true, interactive: true, background: None,
        fill: Fill::Solid { color: "$bg".into() }, parallax: 0.0, zones: vec![], actors: vec![], weather: None, light: vec![], pages: vec![],
        page_change: "fade".into(), state: BTreeMap::new(), remember: vec![], rules: vec![], script: None, permissions: vec![] } }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Zone { pub id: String, /** Corners of the area. */ pub points: Vec<[f32; 2]> }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Light { /** "HH:mm"; colours blend from one entry to the next. */ pub at: String, pub color: Color }

/// Anything on the stage: an animal, a cloud, a button, a menu tile, a label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Actor {
    pub id: String,
    pub name: String,
    /// Where it stands: the middle of its bottom edge.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub flip: bool,
    /// Drawing order. `None` = by `y`, so lower things are in front.
    pub z: Option<f32>,
    /// 0 = far away, 1 = close: how much parallax moves it.
    pub depth: f32,
    pub page: Option<String>,
    /// Binding that hides the actor when empty, "0" or "false".
    pub visible: Option<String>,
    /// More than one makes copies, spread over `zone`.
    pub count: u32,
    pub zone: Option<String>,
    /// Rules can name a tag to mean every actor that has it.
    pub tags: Vec<String>,
    pub look: Look,
    pub moves: Vec<Move>,
    /// Only for the studio: it cannot be moved by accident.
    pub locked: bool,
    pub hover: Option<Hover>,
    /// `None` = cannot be picked up.
    pub grab: Option<Grab>,
}
impl Default for Actor {
    fn default() -> Self { Self { id: String::new(), name: String::new(), x: 960.0, y: 700.0, width: 128.0, height: 128.0, rotation: 0.0, opacity: 1.0,
        flip: false, z: None, depth: 0.0, page: None, visible: None, count: 1, zone: None, tags: vec![], look: Look::default(), moves: vec![], locked: false, hover: None, grab: None } }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Look {
    /// Nothing to see, but it can still be clicked.
    #[default] Area,
    Picture { asset: AssetRef },
    /// A sheet of equal cells. The engine picks `idle`, `walk`, `held`, `land`,
    /// `sleep` and `happy` by itself when they exist; rules can play any.
    Sprite { asset: AssetRef, columns: u32, rows: u32, #[serde(default)] animations: BTreeMap<String, Frames> },
    /// The same layers widgets are made of: text, shapes, clocks, graphs...
    Layers { layers: Vec<Layer> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Frames {
    /// Cell numbers, counted row by row from 0.
    pub frames: Vec<u32>,
    pub fps: f32,
    pub repeat: bool,
    /// What plays after a run that does not repeat.
    pub then: Option<String>,
}
impl Default for Frames { fn default() -> Self { Self { frames: vec![0], fps: 6.0, repeat: true, then: None } } }

/// Ready-made behaviour. An actor can combine several.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Move {
    /// Strolls inside a zone with pauses of `rest` to twice `rest` seconds.
    Wander { #[serde(default)] zone: Option<String>, #[serde(default = "forty")] speed: f32, #[serde(default = "three")] rest: f32 },
    Path { points: Vec<[f32; 2]>, #[serde(default = "forty")] speed: f32, /** loop | backAndForth | once */ #[serde(default)] repeat: String },
    /// `target` is "pointer" or an actor id.
    Follow { target: String, #[serde(default = "forty")] speed: f32, #[serde(default)] distance: f32 },
    Flee { target: String, #[serde(default = "forty")] speed: f32, #[serde(default = "far")] distance: f32 },
    /// Clouds, boats, traffic: keeps going and comes back on the other side.
    Drift { #[serde(default)] x: f32, #[serde(default)] y: f32 },
    /// float | sway | spin | pulse | bounce | orbit | shake
    Loop { kind: String, #[serde(default = "ten")] amount: f32, #[serde(default = "three")] seconds: f32 },
    /// Turns towards the pointer, or shifts `amount` that way (eyes).
    Look { #[serde(default)] amount: f32 },
    /// Moves with loudness.
    Dance { #[serde(default = "ten")] amount: f32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Hover { pub scale: f32, pub lift: f32, pub glow: Option<Color>, pub animation: Option<String>, pub tooltip: Option<String> }
impl Default for Hover { fn default() -> Self { Self { scale: 1.05, lift: 0.0, glow: None, animation: None, tooltip: None } } }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Grab {
    /// Where it may be put down; elsewhere it goes back. `None` = anywhere.
    pub zone: Option<String>,
    /// Keeps the speed it had when let go.
    pub throw: bool,
    /// Falls back to the ground it stood on.
    pub gravity: bool,
    pub bounce: f32,
    /// Remember where it was left after a restart.
    pub remember: bool,
}
impl Default for Grab { fn default() -> Self { Self { zone: None, throw: true, gravity: false, bounce: 0.3, remember: false } } }

// -------------------------------------------------------------------- rules

/// When any of `when` happens, and all of `only_if` are true, do `run`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Rule {
    pub name: String,
    pub off: bool,
    pub when: Vec<Trigger>,
    pub only_if: Vec<Condition>,
    pub run: Vec<Step>,
    /// Do one of `run` by chance instead of all of them.
    pub pick_one: bool,
    /// 0..1
    pub chance: f32,
    /// Seconds before it can happen again.
    pub cooldown: f32,
}
impl Default for Rule {
    fn default() -> Self { Self { name: String::new(), off: false, when: vec![], only_if: vec![], run: vec![], pick_one: false, chance: 1.0, cooldown: 0.0 } }
}

/// `actor` accepts an id or a tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Trigger {
    // In a scene.
    Click { actor: String }, DoubleClick { actor: String },
    HoverStart { actor: String }, HoverEnd { actor: String },
    Grabbed { actor: String },
    /// `on`: a zone, actor or tag it was dropped on.
    Dropped { actor: String, #[serde(default)] on: Option<String> },
    Landed { actor: String },
    Meets { actor: String, other: String },
    Enters { actor: String, zone: String },
    PageOpened { page: String },
    // Anywhere: also for theme rules.
    /// themeStart | themeChange | signIn | lock | unlock | sleep | wake |
    /// appOpen | appClose | windowFocus | windowMinimize | windowMaximize |
    /// windowRestore | startOpen | startClose | dockClick | dockHover |
    /// widgetClick | notification | volumeChange | chargerOn | chargerOff |
    /// batteryLow | batteryFull | networkOn | networkOff | deviceOn |
    /// deviceOff | musicStart | musicStop | trackChange | recycleBin | idle |
    /// idleEnd | gameStart | gameEnd | beat
    /// `app` narrows app and window events to one program, e.g. "notepad.exe".
    System { event: String, #[serde(default)] app: Option<String> },
    Every { seconds: f32, /** Up to this much longer, by chance. */ #[serde(default)] vary: f32 },
    At { /** "HH:mm" */ time: String },
    /// Every hour on the hour.
    Hour,
    /// A live value starts to match, e.g. `cpu.percent` `>` `90`.
    Becomes { value: String, is: String, to: Value },
    /// Another rule or a script sent this word.
    Signal { name: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Condition {
    /// May pass midnight.
    Between { from: String, to: String },
    /// mon..sun
    Days { days: Vec<String> },
    /// spring | summer | autumn | winter
    Season { is: String },
    /// Any binding source or `state.x`. `is`: = != < > <= >=
    Value { value: String, is: String, to: Value },
    AppRunning { app: String },
    /// Other apps are playing sound.
    MusicPlaying, FullScreen, OnBattery,
    Page { page: String },
    Not { not: Box<Condition> },
    Any { any: Vec<Condition> },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Step {
    /// Seconds after the rule fires.
    pub after: f32,
    #[serde(rename = "do")]
    pub what: Do,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Do {
    #[default] Nothing,
    /// One of `sounds` by chance. `vary` changes the pitch a little each time.
    Sound { sounds: Vec<AssetRef>, #[serde(default = "one")] volume: f32, #[serde(default)] vary: f32 },
    /// Starts, stops or skips a playlist from `audio.music`: play | stop | next
    Music { playlist: String, command: String },
    Animate { actor: String, animation: String },
    MoveTo { actor: String, x: f32, y: f32, #[serde(default = "one")] seconds: f32, /** linear | smooth | bounce | spring */ #[serde(default)] ease: String },
    /// Fades `x y width height rotation opacity` of an actor to a value.
    Tween { actor: String, property: String, to: f32, #[serde(default = "one")] seconds: f32, #[serde(default)] ease: String },
    Show { actor: String }, Hide { actor: String },
    /// Adds a copy of an actor, at the pointer or in its zone.
    Spawn { actor: String, #[serde(default)] at_pointer: bool, /** Most copies at once. */ #[serde(default = "twenty")] limit: u32 },
    Remove { actor: String },
    /// Speech bubble. Text accepts bindings.
    Say { actor: String, text: String, #[serde(default = "three")] seconds: f32 },
    /// hearts | stars | confetti | dust | splash | sparks | notes | leaves
    Burst { actor: String, style: String, #[serde(default)] colors: Vec<Color> },
    Page { page: String },
    /// `to` accepts bindings; numbers stay numbers.
    Set { name: String, to: Value },
    Add { name: String, by: f32 },
    Signal { name: String },
    /// Everything a widget click can do: open apps, media keys, themes...
    Act { action: Action },
}

fn one() -> f32 { 1.0 }
fn three() -> f32 { 3.0 }
fn ten() -> f32 { 10.0 }
fn twenty() -> u32 { 20 }
fn forty() -> f32 { 40.0 }
fn far() -> f32 { 160.0 }
