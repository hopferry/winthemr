//! Theme data. A theme is plain data: it never contains programs.
//!
//! Rules: every field has a default, so old and partial files always load;
//! `None` on a system setting means "leave whatever Windows has now".
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FORMAT_VERSION: u32 = 1;

/// `#RRGGBB` or `#RRGGBBAA`, or a palette reference such as `$accent`.
pub type Color = String;
/// Path inside the theme (`assets/bg.png`), or `builtin:<kind>/<id>`.
pub type AssetRef = String;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Theme {
    pub format: u32,
    pub meta: Meta,
    /// Named colours. Standard keys: accent, accent2, bg, surface, text, muted.
    pub palette: BTreeMap<String, Color>,
    pub wallpapers: Vec<WallpaperSlot>,
    pub widgets: Vec<Widget>,
    pub taskbar: Taskbar,
    pub start: StartMenu,
    pub dock: Dock,
    pub mouse: Mouse,
    pub windows: WindowStyle,
    pub arrange: Arrange,
    pub icons: Icons,
    pub sounds: Sounds,
    pub lock_screen: LockScreen,
    pub terminal: Option<TerminalScheme>,
    pub hotkeys: Vec<Hotkey>,
    pub performance: Performance,
    /// Sounds and other reactions to things that happen on the PC.
    pub rules: Vec<crate::scene::Rule>,
    pub audio: crate::audio::Audio,
    /// A second side for the other half of the day.
    pub day_night: Option<DayNight>,
}
impl Default for Theme {
    fn default() -> Self {
        let palette = [("accent", "#7C5CFF"), ("accent2", "#22D3EE"), ("bg", "#0E0F1A"),
            ("surface", "#1B1D2ECC"), ("text", "#F4F5FF"), ("muted", "#9AA0BF")]
            .into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        Self { format: FORMAT_VERSION, meta: Meta::default(), palette, wallpapers: vec![], widgets: vec![],
            taskbar: Default::default(), start: Default::default(), dock: Default::default(),
            mouse: Default::default(), windows: Default::default(), arrange: Default::default(), icons: Default::default(),
            sounds: Default::default(), lock_screen: Default::default(), terminal: None,
            hotkeys: vec![], performance: Default::default(), rules: vec![], audio: Default::default(), day_night: None }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Meta {
    /// Lowercase slug, unique in a library.
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub version: String,
    pub tags: Vec<String>,
    pub preview: Option<AssetRef>,
}

// ------------------------------------------------------------ day and night

/// One look with two sides. The theme itself is one of them; `other` only holds
/// what is different on the other one. See `Theme::side`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DayNight {
    pub on: bool,
    pub when: SideTimes,
    /// "HH:mm", used for `times`, and for `sun` while nobody knows where this PC is.
    pub day_from: String,
    pub night_from: String,
    /// Which side the theme itself is.
    pub main: MainSide,
    /// Windows' own light and dark mode goes along with the colours.
    pub windows: bool,
    pub other: OtherSide,
}
impl Default for DayNight {
    fn default() -> Self { Self { on: false, when: SideTimes::Sun, day_from: "07:00".into(), night_from: "20:00".into(), main: MainSide::Day, windows: true, other: OtherSide::default() } }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SideTimes { #[default] Sun, Times }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MainSide { #[default] Day, Night }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OtherSide {
    /// Only the colours that differ.
    pub palette: BTreeMap<String, Color>,
    /// Empty = the same wallpapers.
    pub wallpapers: Vec<WallpaperSlot>,
    /// 0..1: how much darker the wallpaper is on this side.
    pub dim: f32,
}

// ---------------------------------------------------------------- wallpaper

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WallpaperSlot {
    /// `None` = every monitor without its own slot; otherwise a 0-based index.
    pub monitor: Option<u32>,
    pub source: Wallpaper,
    /// 0..1: how much darker it is shown, whatever kind it is.
    pub dim: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Wallpaper {
    Color { color: Color },
    Gradient { stops: Vec<Color>, #[serde(default)] angle: f32, #[serde(default)] animate: bool },
    Image { asset: AssetRef, #[serde(default)] fit: Fit, #[serde(default)] parallax: f32, #[serde(default)] blur: f32, #[serde(default)] dim: f32 },
    Video { asset: AssetRef, #[serde(default)] fit: Fit, #[serde(default)] muted: bool, #[serde(default = "one")] speed: f32 },
    /// HLSL pixel shader: `builtin:shader/<id>` or a `.hlsl` asset.
    /// `params` feed the shader's `P0..P7` in the order the shader declares.
    Shader { asset: AssetRef, #[serde(default)] params: BTreeMap<String, f32>, #[serde(default)] colors: Vec<Color> },
    Particles(Particles),
    /// A living, optionally interactive stage; see docs/SCENES.md.
    Scene(Box<crate::scene::Scene>),
    Slideshow { assets: Vec<AssetRef>, #[serde(default = "sixty")] seconds: f32, #[serde(default)] fit: Fit },
}
impl Default for Wallpaper { fn default() -> Self { Self::Color { color: "$bg".into() } } }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fit { #[default] Cover, Contain, Stretch, Center, Tile }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Particles {
    /// dots | network | snow | rain | fireflies | bubbles | stars | leaves | matrix
    pub style: String,
    pub count: u32,
    pub speed: f32,
    pub size: f32,
    pub colors: Vec<Color>,
    pub background: Vec<Color>,
    /// none | repel | attract | link
    pub mouse: String,
    /// 0..1: how strongly music moves it.
    pub audio: f32,
}
impl Default for Particles {
    fn default() -> Self { Self { style: "dots".into(), count: 120, speed: 1.0, size: 3.0,
        colors: vec!["$accent".into(), "$accent2".into()], background: vec!["$bg".into()], mouse: "repel".into(), audio: 0.0 } }
}

// ------------------------------------------------------------------ widgets

/// A widget is a free canvas of layers. Built-in widgets are only presets of
/// this same data, so everything about them can be edited.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Widget {
    pub id: String,
    pub name: String,
    pub monitor: u32,
    pub anchor: Anchor,
    /// Offset from the anchor, in DIPs.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub rotation: f32,
    pub opacity: f32,
    /// desktop | normal | top
    pub layer: String,
    pub locked: bool,
    pub click_through: bool,
    pub layers: Vec<Layer>,
    /// User-editable values, readable in bindings as `{prop.name}`.
    pub props: BTreeMap<String, serde_json::Value>,
    /// Optional sandboxed Rhai script (source text). Runs only if allowed.
    pub script: Option<String>,
    /// What the script asks for: network, media, launch, clipboard.
    pub permissions: Vec<String>,
}
impl Default for Widget {
    fn default() -> Self { Self { id: String::new(), name: "Widget".into(), monitor: 0, anchor: Anchor::TopLeft,
        x: 40.0, y: 40.0, width: 240.0, height: 120.0, scale: 1.0, rotation: 0.0, opacity: 1.0, layer: "desktop".into(),
        locked: false, click_through: false, layers: vec![], props: BTreeMap::new(), script: None, permissions: vec![] } }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Anchor { #[default] TopLeft, Top, TopRight, Left, Center, Right, BottomLeft, Bottom, BottomRight }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layer {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    pub opacity: f32,
    /// Binding that hides the layer when empty, "0" or "false".
    pub visible: Option<String>,
    pub shadow: Option<Shadow>,
    pub animation: Option<Animation>,
    pub on_click: Option<Action>,
    /// Only while the pointer is over the widget, such as playback buttons.
    pub hover_only: bool,
    /// Turned around its middle by a live value: painted clock hands, needles.
    pub turn: Option<Turn>,
    /// Shown only up to a live value: a candle that burns down, a filling jar.
    pub reveal: Option<Reveal>,
    pub content: Content,
}
impl Default for Layer {
    fn default() -> Self { Self { id: String::new(), x: 0.0, y: 0.0, width: 100.0, height: 100.0, rotation: 0.0, opacity: 1.0,
        visible: None, shadow: None, animation: None, on_click: None, hover_only: false, turn: None, reveal: None, content: Content::default() } }
}

/// `value` is a binding giving 0..100, spread over `from`..`to` degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Turn { pub value: String, pub from: f32, pub to: f32 }
impl Default for Turn { fn default() -> Self { Self { value: String::new(), from: 0.0, to: 360.0 } } }

/// `value` is a binding giving 0..100; the rest of the layer is cut away.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Reveal {
    pub value: String,
    /// The side it grows from: bottom | top | left | right
    pub side: String,
    /// Shown in this many equal steps, such as ten matches; 0 = smoothly.
    pub steps: u32,
}
impl Default for Reveal { fn default() -> Self { Self { value: String::new(), side: "bottom".into(), steps: 0 } } }

/// Text fields accept bindings: `{time:HH:mm}`, `{cpu.percent:0}`, `{prop.city}`.
/// See docs/BINDINGS.md for every source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Content {
    Text { text: String, #[serde(default)] style: TextStyle },
    /// rect | ellipse | line | pill
    Shape { shape: String, #[serde(default)] fill: Fill, #[serde(default)] stroke: Option<Stroke>, #[serde(default)] radius: f32 },
    Image { asset: AssetRef, #[serde(default)] fit: Fit, #[serde(default)] radius: f32, #[serde(default)] tint: Option<Color> },
    /// Segoe Fluent Icons glyph as hex ("E774"), or a binding that yields one.
    Icon { glyph: String, #[serde(default)] color: Option<Color> },
    /// value is a binding giving 0..100. style: ring | bar | arc | segments
    Gauge { value: String, #[serde(default)] style: String, #[serde(default)] fill: Fill, #[serde(default)] track: Option<Color>, #[serde(default = "eight")] thickness: f32 },
    /// Rolling history of a binding. style: line | area | bars
    Graph { value: String, #[serde(default)] style: String, #[serde(default)] fill: Fill, #[serde(default = "sixty_u")] samples: u32 },
    AnalogClock { #[serde(default)] face: Fill, #[serde(default)] hands: Option<Color>, #[serde(default)] seconds: Option<Color>, #[serde(default)] ticks: bool },
    /// style: bars | wave | ring | dots
    Visualizer { #[serde(default)] style: String, #[serde(default = "thirty_two")] bars: u32, #[serde(default)] fill: Fill },
    /// Month grid. `mark` is a picture put around today instead of a dot.
    Calendar { #[serde(default)] style: TextStyle, #[serde(default)] today: Option<Color>, #[serde(default)] mark: Option<AssetRef> },
    /// Editable text saved locally, never inside the theme file.
    Note { placeholder: String, #[serde(default)] style: TextStyle },
    /// Row or grid of shortcuts.
    Launcher { items: Vec<LaunchItem>, #[serde(default = "forty")] icon_size: f32, #[serde(default)] columns: u32 },
    /// A little animated creature. kind: cat | slime | ghost | fox | duck
    Pet { kind: String, #[serde(default = "one")] speed: f32 },
    /// A painted animal from a sheet of equal square cells, looking right. It strolls
    /// along the layer (`walk`), rests (`idle`, `sit`) and sleeps at night
    /// (`sleep`), with whichever of these animations exist.
    Sprite { asset: AssetRef, columns: u32, rows: u32, #[serde(default)] animations: BTreeMap<String, crate::scene::Frames>, #[serde(default = "one")] speed: f32 },
}
impl Default for Content { fn default() -> Self { Self::Shape { shape: "rect".into(), fill: Fill::default(), stroke: None, radius: 16.0 } } }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Fill {
    None,
    Solid { color: Color },
    Linear { stops: Vec<Color>, #[serde(default)] angle: f32 },
    Radial { stops: Vec<Color> },
    /// Blurs the wallpaper behind the shape.
    Glass { #[serde(default = "twenty")] blur: f32, #[serde(default)] tint: Color },
    /// A picture stretched over the shape or the letters: paper, ink, wood.
    Image { asset: AssetRef },
}
impl Default for Fill { fn default() -> Self { Self::Solid { color: "$surface".into() } } }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TextStyle {
    pub font: String,
    pub size: f32,
    /// 100..900
    pub weight: u32,
    pub italic: bool,
    pub fill: Fill,
    /// left | center | right
    pub align: String,
    /// top | middle | bottom
    pub valign: String,
    pub letter_spacing: f32,
    pub glow: f32,
    /// Figures of equal width, so a clock does not wobble (if the font has them).
    pub tabular: bool,
    /// Distance between lines as a part of the size; 0 = 1.33.
    pub line_height: f32,
}
impl Default for TextStyle {
    fn default() -> Self { Self { font: "Segoe UI Variable Display".into(), size: 16.0, weight: 400, italic: false,
        fill: Fill::Solid { color: "$text".into() }, align: "left".into(), valign: "middle".into(), letter_spacing: 0.0, glow: 0.0, tabular: false, line_height: 0.0 } }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stroke { pub color: Color, pub width: f32 }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Shadow { pub color: Color, pub blur: f32, pub x: f32, pub y: f32 }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Animation {
    /// float | pulse | spin | sway | fade | bounce | hue
    pub kind: String,
    pub seconds: f32,
    pub amount: f32,
    /// always | hover
    pub when: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaunchItem { pub name: String, pub icon: Option<AssetRef>, pub action: Action }

/// Things a click or hotkey can do. `Open` from a shared theme always asks the
/// user the first time, and only opens; arguments are never passed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Action {
    #[default] None,
    Open { target: String },
    /// playPause | next | previous | mute | volumeUp | volumeDown
    Media { command: String },
    /// startMenu | showDesktop | settings | lock | search | taskView | studio,
    /// and for windows: nextLayout | nextWindow | previousWindow | swapWindow |
    /// makeMain | freeWindow | widerMain | narrowerMain
    System { command: String },
    ApplyTheme { id: String },
    ToggleWidget { id: String },
}

// -------------------------------------------------------- taskbar/start/dock

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Taskbar {
    // Settings Windows itself offers.
    /// left | center
    pub alignment: Option<String>,
    pub auto_hide: Option<bool>,
    pub show_search: Option<bool>,
    pub show_widgets_button: Option<bool>,
    pub show_task_view: Option<bool>,
    /// Restyled by the shell hook. Off = stock look.
    pub styled: bool,
    /// full | floating | islands | hidden
    pub mode: String,
    pub background: Fill,
    pub border: Option<Stroke>,
    pub radius: f32,
    pub margin: f32,
    /// 0 = Windows default.
    pub height: f32,
    pub icon_size: f32,
    pub item_spacing: f32,
    pub text: Option<Color>,
    /// line | dot | glow | none
    pub indicator: String,
    pub indicator_color: Option<Color>,
    /// Clock format such as "HH:mm"; empty = Windows default.
    pub clock_format: String,
    /// How much icons grow near the pointer, 1.0 = off, up to 1.6. Also without `styled`.
    pub magnify: f32,
    /// What turning the mouse wheel over the bar does: none | volume. Also without `styled`.
    pub wheel: String,
    /// Advanced: extra XAML rules, `selector -> property -> value`.
    pub rules: Vec<StyleRule>,
}
impl Default for Taskbar {
    fn default() -> Self { Self { alignment: None, auto_hide: None, show_search: None, show_widgets_button: None, show_task_view: None,
        styled: false, mode: "full".into(), background: Fill::Glass { blur: 20.0, tint: "$surface".into() }, border: None, radius: 0.0,
        margin: 0.0, height: 0.0, icon_size: 0.0, item_spacing: 0.0, text: None, indicator: "line".into(), indicator_color: None,
        clock_format: String::new(), magnify: 1.0, wheel: "none".into(), rules: vec![] } }
}
impl Taskbar {
    /// Whether it does something under the pointer that Windows' own does not.
    pub fn answers(&self) -> bool { self.magnify > 1.0 || self.wheel != "none" }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StyleRule { pub selector: String, pub set: BTreeMap<String, String> }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StartMenu {
    /// windows (stock) | styled (hook) | replacement (drawn by the engine)
    pub mode: String,
    /// Replacement layouts: grid | list | launchpad | tiles | spotlight | radial
    pub layout: String,
    pub background: Fill,
    pub border: Option<Stroke>,
    pub radius: f32,
    pub width: f32,
    pub height: f32,
    pub columns: u32,
    pub icon_size: f32,
    pub text: Option<Color>,
    pub show_search: bool,
    pub show_user: bool,
    pub show_power: bool,
    pub show_recent: bool,
    pub pinned: Vec<LaunchItem>,
    /// slide | fade | zoom | none
    pub animation: String,
    pub rules: Vec<StyleRule>,
}
impl Default for StartMenu {
    fn default() -> Self { Self { mode: "windows".into(), layout: "grid".into(), background: Fill::Glass { blur: 30.0, tint: "$surface".into() },
        border: None, radius: 20.0, width: 640.0, height: 720.0, columns: 6, icon_size: 40.0, text: None, show_search: true, show_user: true,
        show_power: true, show_recent: true, pinned: vec![], animation: "slide".into(), rules: vec![] } }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Dock {
    pub enabled: bool,
    /// bottom | top | left | right
    pub edge: String,
    pub items: Vec<LaunchItem>,
    pub show_running: bool,
    pub icon_size: f32,
    /// Hover magnification, 1.0 = off.
    pub magnify: f32,
    pub spacing: f32,
    pub padding: f32,
    pub margin: f32,
    pub radius: f32,
    pub background: Fill,
    pub border: Option<Stroke>,
    pub auto_hide: bool,
    pub labels: bool,
    pub indicator: String,
    /// Hide the Windows taskbar while the dock runs.
    pub replace_taskbar: bool,
}
impl Default for Dock {
    fn default() -> Self { Self { enabled: false, edge: "bottom".into(), items: vec![], show_running: true, icon_size: 48.0, magnify: 1.4,
        spacing: 8.0, padding: 10.0, margin: 12.0, radius: 22.0, background: Fill::Glass { blur: 24.0, tint: "$surface".into() },
        border: None, auto_hide: false, labels: true, indicator: "dot".into(), replace_taskbar: false } }
}

// -------------------------------------------------------------------- mouse

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Mouse {
    pub cursors: Option<CursorSet>,
    /// 32..256 pixels.
    pub size: Option<u32>,
    /// 1..20, Windows pointer speed.
    pub speed: Option<u32>,
    pub acceleration: Option<bool>,
    pub scroll_lines: Option<u32>,
    pub double_click_ms: Option<u32>,
    pub swap_buttons: Option<bool>,
    pub trail: Option<Trail>,
    pub click: Option<ClickEffect>,
}

/// `builtin` names a built-in vector set, recoloured by `fill`/`outline`.
/// `files` maps a Windows role (Arrow, Hand, IBeam, Wait, AppStarting, Cross,
/// SizeNS, SizeWE, SizeNWSE, SizeNESW, SizeAll, No, Help, UpArrow, NWPen) to a
/// .cur/.ani asset and wins over `builtin`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CursorSet {
    pub builtin: Option<String>,
    pub fill: Option<Color>,
    pub outline: Option<Color>,
    pub files: BTreeMap<String, AssetRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Trail {
    /// line | dots | sparkle | comet | rainbow | bubbles | snow | hearts
    pub style: String,
    pub colors: Vec<Color>,
    pub length: f32,
    pub size: f32,
}
impl Default for Trail { fn default() -> Self { Self { style: "comet".into(), colors: vec!["$accent".into(), "$accent2".into()], length: 0.4, size: 6.0 } } }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClickEffect {
    /// ripple | burst | ring | confetti | spark
    pub style: String,
    pub colors: Vec<Color>,
    pub size: f32,
}
impl Default for ClickEffect { fn default() -> Self { Self { style: "ripple".into(), colors: vec!["$accent".into()], size: 48.0 } } }

// ------------------------------------------------------------------- system

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowStyle {
    /// Windows accent colour.
    pub accent: Option<Color>,
    pub dark_apps: Option<bool>,
    pub dark_system: Option<bool>,
    pub transparency: Option<bool>,
    pub accent_on_title_bars: Option<bool>,
    pub accent_on_taskbar: Option<bool>,
    pub animations: Option<bool>,
    /// Applied live by the engine to other apps' windows through DWM only.
    pub border_color: Option<Color>,
    /// For windows without focus; they share `border_color` when this is not set.
    pub inactive_border_color: Option<Color>,
    pub title_bar_color: Option<Color>,
    pub title_text_color: Option<Color>,
    /// default | square | round | roundSmall
    pub corners: Option<String>,
    /// default | none | mica | acrylic | tabbed
    pub backdrop: Option<String>,
    /// 20..100 percent, for windows without focus.
    pub inactive_opacity: Option<u32>,
}

/// Where other apps' windows go, and how they come and leave. The engine does
/// all of it while it runs; nothing here is a Windows setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Arrange {
    /// free (where people put them) | columns | rows | grid | main | centre | spiral | single
    pub layout: String,
    /// Space between windows, in DIPs.
    pub gap: f32,
    /// Space along the edges of the screen, in DIPs.
    pub margin: f32,
    /// Keep the space along the edges around a window that is alone.
    pub margin_when_alone: bool,
    /// 20..80 percent of the screen for the main window.
    pub main_share: f32,
    /// left | right | top | bottom
    pub main_side: String,
    /// Where a new window goes: first | last
    pub new_windows: String,
    /// Programs that are never arranged, such as "calc.exe".
    pub keep_free: Vec<String>,
    /// How windows go to a new place: snap | smooth | snappy | spring | bounce
    pub travel: String,
    pub travel_seconds: f32,
    pub open: WindowMove,
    pub close: WindowMove,
    pub minimise: WindowMove,
    pub restore: WindowMove,
}
impl Default for Arrange {
    fn default() -> Self { Self { layout: "free".into(), gap: 12.0, margin: 12.0, margin_when_alone: true, main_share: 55.0, main_side: "left".into(),
        new_windows: "last".into(), keep_free: vec![], travel: "spring".into(), travel_seconds: 0.45,
        open: Default::default(), close: Default::default(), minimise: Default::default(), restore: Default::default() } }
}

/// One way for a window to appear or go. Going is the same film backwards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowMove {
    /// windows (what Windows does) | snap (at once) | the id of a file in content/moves
    pub effect: String,
    pub seconds: f32,
    /// 0..1: from a hint of it to far too much.
    pub strength: f32,
    /// smooth | snappy | spring | bounce | linear
    pub curve: String,
    /// auto | up | down | left | right | pointer
    pub from: String,
}
impl Default for WindowMove {
    fn default() -> Self { Self { effect: "windows".into(), seconds: 0.35, strength: 0.5, curve: "smooth".into(), from: "auto".into() } }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Icons {
    pub show_desktop_icons: Option<bool>,
    /// 16..256
    pub desktop_size: Option<u32>,
    pub hide_shortcut_arrow: Option<bool>,
    /// thisPc | recycleEmpty | recycleFull | user | network -> .ico asset
    pub system: BTreeMap<String, AssetRef>,
    pub pack: Option<IconPack>,
}

/// Pictures for apps and for the parts of Windows. Keys of `files` are a role
/// (one of `iconpack::ROLES`: files, browser, ... start, search, taskView,
/// computer, other) or one app such as "spotify.exe", which wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IconPack {
    /// `builtin:iconpack/<id>`; `files` replaces single pictures of it.
    pub builtin: Option<String>,
    pub files: BTreeMap<String, AssetRef>,
    /// On the real Windows taskbar, through the shell hook.
    pub taskbar: bool,
    /// On desktop shortcuts and system icons, put back afterwards.
    pub desktop: bool,
    /// In the dock and in Start, Windows' own or WinThemr's. The user's own
    /// Start menu shortcuts get them too, because Windows' search shows those.
    pub dock: bool,
    /// Apps without a picture keep their own icon instead of `other`.
    pub keep_unknown: bool,
}
impl Default for IconPack {
    fn default() -> Self { Self { builtin: None, files: BTreeMap::new(), taskbar: true, desktop: true, dock: true, keep_unknown: true } }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Sounds {
    /// Built-in synthesised pack: soft | retro | glass | wood | silent
    pub pack: Option<String>,
    /// Windows event name (SystemNotification, SystemHand...) -> .wav asset.
    pub events: BTreeMap<String, AssetRef>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LockScreen { pub image: Option<AssetRef> }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TerminalScheme {
    pub background: Color,
    pub foreground: Color,
    pub cursor: Color,
    pub selection: Color,
    /// 16 ANSI colours, black..white then bright.
    pub ansi: Vec<Color>,
    pub opacity: Option<u32>,
    pub font: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Hotkey { /** "Ctrl+Alt+T" */ pub keys: String, pub action: Action }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Performance {
    pub max_fps: u32,
    pub battery_fps: u32,
    pub pause_when_covered: bool,
    pub pause_on_fullscreen: bool,
    pub pause_on_battery_saver: bool,
}
impl Default for Performance {
    fn default() -> Self { Self { max_fps: 30, battery_fps: 15, pause_when_covered: true, pause_on_fullscreen: true, pause_on_battery_saver: true } }
}

fn one() -> f32 { 1.0 }
fn eight() -> f32 { 8.0 }
fn twenty() -> f32 { 20.0 }
fn forty() -> f32 { 40.0 }
fn sixty() -> f32 { 60.0 }
fn sixty_u() -> u32 { 60 }
fn thirty_two() -> u32 { 32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_json_is_a_valid_theme() {
        let t: Theme = serde_json::from_str("{}").unwrap();
        assert_eq!(t, Theme::default());
    }
    #[test]
    fn default_round_trips() {
        let t = Theme { widgets: vec![Widget { layers: vec![Layer::default()], ..Default::default() }], ..Default::default() };
        let s = serde_json::to_string(&t).unwrap();
        assert_eq!(serde_json::from_str::<Theme>(&s).unwrap(), t);
    }
}
