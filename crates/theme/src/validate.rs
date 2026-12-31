//! Finds mistakes in a theme and says where they are, in plain words.
mod sounds;

use crate::{asset::resolve_asset, binding::Template, builtin, color::try_resolve_color, package::check_name, shader, *};
use std::{collections::{BTreeMap, HashSet}, path::Path};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Problem {
    /// Such as `widgets[2].layers[0].text`.
    pub path: String,
    pub message: String,
}

/// Checks everything that can be known from the theme alone.
pub fn validate(theme: &Theme) -> Vec<Problem> { Checker { theme, root: None, problems: vec![] }.run() }

/// Also checks that every file the theme names exists under `root`.
pub fn validate_in(theme: &Theme, root: impl AsRef<Path>) -> Vec<Problem> {
    Checker { theme, root: Some(root.as_ref()), problems: vec![] }.run()
}

const IMAGES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg", "ico"];
const VIDEOS: &[&str] = &["mp4", "webm", "mkv"];

struct Checker<'a> { theme: &'a Theme, root: Option<&'a Path>, problems: Vec<Problem> }

impl Checker<'_> {
    fn run(mut self) -> Vec<Problem> {
        let t = self.theme;
        if t.format > FORMAT_VERSION { self.report("format", "This theme needs a newer version of WinThemr."); }
        self.meta();
        self.look("", &t.palette, &t.wallpapers);
        if let Some(d) = &t.day_night { self.day_night(d); }
        self.count("widgets", t.widgets.len(), 100);
        let mut ids = HashSet::new();
        for (i, widget) in t.widgets.iter().enumerate() {
            let at = format!("widgets[{i}]");
            if !ids.insert(widget.id.as_str()) { self.report(&at, "Two widgets have the same id."); }
            self.widget(&at, widget);
        }
        self.taskbar();
        self.start();
        self.dock();
        self.mouse();
        self.system();
        self.arrange();
        self.sound();
        self.count("hotkeys", t.hotkeys.len(), 64);
        for (i, hotkey) in t.hotkeys.iter().enumerate() {
            let at = format!("hotkeys[{i}]");
            if !hotkey_ok(&hotkey.keys) { self.report(&at, "Use one or more of Ctrl, Alt, Shift or Win, then a key, such as Ctrl+Alt+T."); }
            self.action(&at, &hotkey.action);
        }
        self.range("performance.maxFps", t.performance.max_fps as f32, 1.0, 240.0);
        self.range("performance.batteryFps", t.performance.battery_fps as f32, 1.0, 240.0);
        self.problems
    }

    /// The colours and wallpapers of one side of the theme.
    fn look(&mut self, at: &str, palette: &BTreeMap<String, Color>, wallpapers: &[WallpaperSlot]) {
        self.count(&format!("{at}palette"), palette.len(), 64);
        for (name, value) in palette { self.color(&format!("{at}palette.{name}"), value); }
        self.count(&format!("{at}wallpapers"), wallpapers.len(), 16);
        let mut monitors = HashSet::new();
        for (i, slot) in wallpapers.iter().enumerate() {
            let at = format!("{at}wallpapers[{i}]");
            if !monitors.insert(slot.monitor) { self.report(&at, "Two wallpapers are set for the same monitor."); }
            self.range(&format!("{at}.dim"), slot.dim, 0.0, 1.0);
            self.wallpaper(&at, &slot.source);
        }
    }

    /// The other side is checked with its own colours, also while it is off:
    /// one click turns it on.
    fn day_night(&mut self, d: &DayNight) {
        self.time("dayNight.dayFrom", &d.day_from);
        self.time("dayNight.nightFrom", &d.night_from);
        self.range("dayNight.other.dim", d.other.dim, 0.0, 1.0);
        let mut other = self.theme.clone();
        other.palette.extend(d.other.palette.clone());
        let mut side = Checker { theme: &other, root: self.root, problems: vec![] };
        side.look("dayNight.other.", &d.other.palette, &d.other.wallpapers);
        self.problems.append(&mut side.problems);
    }

    fn report(&mut self, path: &str, message: impl Into<String>) { self.problems.push(Problem { path: path.into(), message: message.into() }); }

    fn range(&mut self, path: &str, value: f32, min: f32, max: f32) {
        // Written so that NaN is a problem too.
        if !(value >= min && value <= max) { self.report(path, format!("Choose a number from {min} to {max}.")); }
    }
    fn count(&mut self, path: &str, count: usize, max: usize) {
        if count > max { self.report(path, format!("There can be at most {max}.")); }
    }
    fn choice(&mut self, path: &str, value: &str, allowed: &[&str]) {
        if !allowed.contains(&value) { self.report(path, format!("\"{value}\" is not one of: {}.", allowed.join(", "))); }
    }
    fn color(&mut self, path: &str, value: &str) {
        if let Err(e) = try_resolve_color(self.theme, value) { self.report(path, format!("{e}.")); }
    }
    fn maybe_color(&mut self, path: &str, value: &Option<Color>) { if let Some(c) = value { self.color(path, c); } }
    fn colors(&mut self, path: &str, values: &[Color], min: usize) {
        if values.len() < min { self.report(path, format!("Add at least {min} colours.")); }
        self.count(path, values.len(), 16);
        for (i, c) in values.iter().enumerate() { self.color(&format!("{path}[{i}]"), c); }
    }
    fn fill(&mut self, path: &str, fill: &Fill) {
        match fill {
            Fill::None => {}
            Fill::Solid { color } => self.color(path, color),
            Fill::Linear { stops, angle } => { self.colors(path, stops, 2); self.range(path, *angle, -360.0, 360.0); }
            Fill::Radial { stops } => self.colors(path, stops, 2),
            Fill::Image { asset } => self.asset(path, asset, IMAGES),
            Fill::Glass { blur, tint } => { self.range(path, *blur, 0.0, 100.0); if !tint.is_empty() { self.color(path, tint); } }
        }
    }
    fn stroke(&mut self, path: &str, stroke: &Option<Stroke>) {
        if let Some(s) = stroke { self.color(path, &s.color); self.range(path, s.width, 0.0, 64.0); }
    }
    fn binding(&mut self, path: &str, text: &str, props: &BTreeMap<String, serde_json::Value>) {
        match Template::parse(text) {
            Err(e) => self.report(path, format!("{e}.")),
            Ok(template) => for source in template.sources() {
                if let Some(name) = source.strip_prefix("prop.") {
                    if !props.contains_key(name) { self.report(path, format!("This widget has no setting called \"{name}\".")); }
                }
            },
        }
    }
    fn asset(&mut self, path: &str, reference: &str, extensions: &[&str]) {
        let builtin = reference.starts_with("builtin:");
        if !builtin {
            let extension = reference.rsplit('.').next().unwrap_or("").to_lowercase();
            if check_name(reference).is_err() || !reference.starts_with("assets/") || !extensions.contains(&extension.as_str()) {
                return self.report(path, format!("\"{reference}\" should be a file in assets ({}).", extensions.join(", ")));
            }
        }
        if !builtin && self.root.is_none() { return; }
        match resolve_asset(self.root.unwrap_or(Path::new(".")), reference) {
            Ok(asset) if !extensions.contains(&asset.extension().as_str()) => self.report(path, format!("\"{reference}\" is the wrong kind of file here.")),
            Ok(_) => {}
            Err(e) => self.report(path, format!("{e}.")),
        }
    }

    fn meta(&mut self) {
        let meta = &self.theme.meta;
        if !safe::slug(&meta.id) { self.report("meta.id", "Use lowercase letters, numbers and dashes."); }
        if meta.name.trim().is_empty() { self.report("meta.name", "Give the theme a name."); }
        for (path, text, max) in [("meta.name", &meta.name, 60), ("meta.author", &meta.author, 60), ("meta.description", &meta.description, 500)] {
            if text.chars().count() > max { self.report(path, format!("Keep this under {max} characters.")); }
        }
        self.count("meta.tags", meta.tags.len(), 16);
        if let Some(preview) = meta.preview.as_ref().filter(|p| *p != "preview.png") { self.asset("meta.preview", preview, IMAGES); }
    }

    fn wallpaper(&mut self, at: &str, wallpaper: &Wallpaper) {
        match wallpaper {
            Wallpaper::Color { color } => self.color(at, color),
            Wallpaper::Gradient { stops, angle, .. } => { self.colors(at, stops, 2); self.range(at, *angle, -360.0, 360.0); }
            Wallpaper::Image { asset, parallax, blur, dim, .. } => {
                self.asset(at, asset, IMAGES);
                self.range(&format!("{at}.parallax"), *parallax, 0.0, 1.0);
                self.range(&format!("{at}.blur"), *blur, 0.0, 100.0);
                self.range(&format!("{at}.dim"), *dim, 0.0, 1.0);
            }
            Wallpaper::Video { asset, speed, .. } => { self.asset(at, asset, VIDEOS); self.range(at, *speed, 0.1, 4.0); }
            Wallpaper::Shader { asset, params, colors } => {
                self.asset(at, asset, &["hlsl"]);
                self.count(at, colors.len(), 4);
                self.colors(at, colors, 0);
                let source = resolve_asset(self.root.unwrap_or(Path::new(".")), asset).and_then(|a| a.bytes());
                let Ok(source) = source else { return };
                let known = shader::params(&String::from_utf8_lossy(&source));
                for (name, value) in params {
                    match known.iter().find(|p| p.name == *name) {
                        Some(p) => self.range(&format!("{at}.params.{name}"), *value, p.min, p.max),
                        None => self.report(at, format!("This shader has no setting called \"{name}\".")),
                    }
                }
            }
            Wallpaper::Particles(p) => {
                self.choice(at, &p.style, &["dots", "network", "snow", "rain", "fireflies", "bubbles", "stars", "leaves", "matrix"]);
                self.choice(at, &p.mouse, &["none", "repel", "attract", "link"]);
                self.range(&format!("{at}.count"), p.count as f32, 1.0, 2000.0);
                self.range(&format!("{at}.speed"), p.speed, 0.0, 10.0);
                self.range(&format!("{at}.size"), p.size, 0.5, 100.0);
                self.range(&format!("{at}.audio"), p.audio, 0.0, 1.0);
                self.colors(at, &p.colors, 1);
                self.colors(at, &p.background, 1);
            }
            Wallpaper::Scene(scene) => self.scene(at, scene),
            Wallpaper::Slideshow { assets, seconds, .. } => {
                if assets.is_empty() { self.report(at, "Add at least one picture."); }
                for a in assets { self.asset(at, a, IMAGES); }
                self.range(at, *seconds, 3.0, 86_400.0);
            }
        }
    }

    fn scene(&mut self, at: &str, scene: &crate::scene::Scene) {
        use crate::scene::{Look, Move};
        self.range(&format!("{at}.width"), scene.width, 16.0, 16_384.0);
        self.range(&format!("{at}.height"), scene.height, 16.0, 16_384.0);
        self.count(&format!("{at}.actors"), scene.actors.len(), 500);
        if let Some(picture) = &scene.background { self.asset(at, picture, IMAGES); }
        self.fill(at, &scene.fill);
        self.choice(&format!("{at}.pageChange"), &scene.page_change, &["none", "fade", "slide", "zoom"]);
        for p in &scene.permissions { self.choice(&format!("{at}.permissions"), p, &["network", "media", "launch", "clipboard"]); }
        for l in &scene.light { self.color(&format!("{at}.light"), &l.color); if crate::rules::minutes(&l.at).is_none() { self.report(&format!("{at}.light"), "Write the time like 21:30."); } }
        for z in &scene.zones { if z.points.len() < 3 { self.report(&format!("{at}.zones.{}", z.id), "An area needs at least three corners."); } }
        let zone = |id: &Option<String>| id.as_ref().is_none_or(|id| id.is_empty() || scene.zones.iter().any(|z| z.id == *id));
        const NO_ZONE: &str = "This uses an area that does not exist.";
        let mut ids = std::collections::HashSet::new();
        for actor in &scene.actors {
            let at = format!("{at}.actors.{}", actor.id);
            if actor.id.is_empty() || !ids.insert(actor.id.as_str()) { self.report(&at, "Every actor needs its own name."); }
            if !zone(&actor.zone) || !zone(&actor.grab.as_ref().and_then(|g| g.zone.clone())) || actor.moves.iter().any(|m| matches!(m, Move::Wander { zone: z, .. } if !zone(z))) { self.report(&at, NO_ZONE); }
            if actor.page.as_ref().is_some_and(|p| !p.is_empty() && !scene.pages.contains(p)) { self.report(&at, "This is on a page that does not exist."); }
            self.count(&format!("{at}.count"), actor.count as usize, 200);
            if let Some(visible) = &actor.visible { self.binding(&format!("{at}.visible"), visible, &Default::default()); }
            match &actor.look {
                Look::Picture { asset } => self.asset(&at, asset, IMAGES),
                Look::Sprite { asset, columns, rows, animations } => {
                    self.asset(&at, asset, IMAGES);
                    let cells = columns.saturating_mul(*rows);
                    if cells == 0 || animations.values().flat_map(|a| &a.frames).any(|f| *f >= cells) { self.report(&at, "An animation uses a cell the picture does not have."); }
                }
                Look::Layers { layers } => {
                    self.count(&format!("{at}.layers"), layers.len(), 200);
                    let card = Widget { width: actor.width, height: actor.height, ..Default::default() };
                    for (i, layer) in layers.iter().enumerate() { self.layer(&format!("{at}.layers[{i}]"), layer, &card); }
                }
                Look::Area => {}
            }
        }
        self.count(&format!("{at}.rules"), scene.rules.len(), 500);
        for (i, rule) in scene.rules.iter().enumerate() { let at = format!("{at}.rules[{i}]"); self.rule(&at, rule); self.scene_rule(&at, rule, scene); }
    }

    /// Names in a scene's rules that mean nothing there.
    fn scene_rule(&mut self, at: &str, rule: &crate::scene::Rule, scene: &crate::scene::Scene) {
        use crate::scene::{Do, Trigger};
        let mut names = vec![];
        let mut zones = vec![];
        let mut pages = vec![];
        for t in &rule.when {
            match t {
                Trigger::Click { actor } | Trigger::DoubleClick { actor } | Trigger::HoverStart { actor } | Trigger::HoverEnd { actor } | Trigger::Grabbed { actor } | Trigger::Landed { actor } | Trigger::Dropped { actor, .. } => names.push(actor),
                Trigger::Meets { actor, other } => names.extend([actor, other]),
                Trigger::Enters { actor, zone } => { names.push(actor); zones.push(zone); }
                Trigger::PageOpened { page } => pages.push(page),
                _ => {}
            }
        }
        for s in &rule.run {
            match &s.what {
                Do::Animate { actor, .. } | Do::MoveTo { actor, .. } | Do::Tween { actor, .. } | Do::Show { actor } | Do::Hide { actor } | Do::Spawn { actor, .. } | Do::Remove { actor } | Do::Say { actor, .. } => names.push(actor),
                Do::Burst { actor, style, .. } => { names.push(actor); self.choice(at, style, &crate::stage::sparks::STYLES); }
                Do::Page { page } if page != "next" && page != "previous" => pages.push(page),
                _ => {}
            }
        }
        let known = |n: &str| n.is_empty() || n == "this" || scene.actors.iter().any(|a| a.id == n || a.tags.iter().any(|t| t == n));
        for n in names { if !known(n) { self.report(at, format!("Nothing in this scene is called \"{n}\".")); } }
        for z in zones { if !scene.zones.iter().any(|a| a.id == *z) { self.report(at, format!("There is no area called \"{z}\".")); } }
        for p in pages { if !scene.pages.contains(p) { self.report(at, format!("There is no page called \"{p}\".")); } }
    }

    fn widget(&mut self, at: &str, w: &Widget) {
        if !safe::slug(&w.id) { self.report(&format!("{at}.id"), "Use lowercase letters, numbers and dashes."); }
        for (name, value, min, max) in [("x", w.x, -16_384.0, 16_384.0), ("y", w.y, -16_384.0, 16_384.0), ("width", w.width, 1.0, 8192.0),
            ("height", w.height, 1.0, 8192.0), ("scale", w.scale, 0.1, 10.0), ("rotation", w.rotation, -360.0, 360.0), ("opacity", w.opacity, 0.0, 1.0)] {
            self.range(&format!("{at}.{name}"), value, min, max);
        }
        self.choice(&format!("{at}.layer"), &w.layer, &["desktop", "normal", "top"]);
        for p in &w.permissions { self.choice(&format!("{at}.permissions"), p, &["network", "media", "launch", "clipboard"]); }
        self.count(&format!("{at}.layers"), w.layers.len(), 200);
        for (i, layer) in w.layers.iter().enumerate() { self.layer(&format!("{at}.layers[{i}]"), layer, w); }
    }

    fn layer(&mut self, at: &str, l: &Layer, w: &Widget) {
        for (name, value, min, max) in [("x", l.x, -8192.0, 8192.0), ("y", l.y, -8192.0, 8192.0), ("width", l.width, 0.0, 8192.0),
            ("height", l.height, 0.0, 8192.0), ("rotation", l.rotation, -360.0, 360.0), ("opacity", l.opacity, 0.0, 1.0)] {
            self.range(&format!("{at}.{name}"), value, min, max);
        }
        if let Some(visible) = &l.visible { self.binding(&format!("{at}.visible"), visible, &w.props); }
        if let Some(s) = &l.shadow { self.color(&format!("{at}.shadow"), &s.color); self.range(&format!("{at}.shadow"), s.blur, 0.0, 200.0); }
        if let Some(a) = &l.animation {
            self.choice(&format!("{at}.animation"), &a.kind, &["float", "pulse", "spin", "sway", "fade", "bounce", "hue"]);
            self.choice(&format!("{at}.animation"), &a.when, &["always", "hover"]);
            self.range(&format!("{at}.animation"), a.seconds, 0.1, 3600.0);
        }
        if let Some(action) = &l.on_click { self.action(at, action); }
        if let Some(t) = &l.turn { self.binding(&format!("{at}.turn"), &t.value, &w.props); self.range(&format!("{at}.turn"), t.from, -3600.0, 3600.0); self.range(&format!("{at}.turn"), t.to, -3600.0, 3600.0); }
        if let Some(r) = &l.reveal { self.binding(&format!("{at}.reveal"), &r.value, &w.props); self.choice(&format!("{at}.reveal"), &r.side, &["bottom", "top", "left", "right"]); self.count(&format!("{at}.reveal"), r.steps as usize, 100); }
        match &l.content {
            Content::Text { text, style } => { self.binding(at, text, &w.props); self.text(at, style); }
            Content::Shape { shape, fill, stroke, radius } => {
                self.choice(at, shape, &["rect", "ellipse", "line", "pill"]);
                self.fill(at, fill);
                self.stroke(at, stroke);
                self.range(at, *radius, 0.0, 4096.0);
            }
            Content::Image { asset, radius, tint, .. } => {
                // A picture may be live, such as `{media.art|builtin:image/linen/wallpaper}`.
                if asset.contains('{') { self.binding(at, asset, &w.props); } else { self.asset(at, asset, IMAGES); }
                self.range(at, *radius, 0.0, 4096.0);
                self.maybe_color(at, tint);
            }
            Content::Icon { glyph, color } => {
                if glyph.contains('{') { self.binding(at, glyph, &w.props); }
                else if !glyph_ok(glyph) { self.report(at, "An icon is a code such as E774."); }
                self.maybe_color(at, color);
            }
            Content::Gauge { value, style, fill, track, thickness } => {
                self.binding(at, value, &w.props);
                self.choice(at, style, &["ring", "bar", "arc", "segments"]);
                self.fill(at, fill);
                self.maybe_color(at, track);
                self.range(at, *thickness, 0.5, 200.0);
            }
            Content::Graph { value, style, fill, samples } => {
                self.binding(at, value, &w.props);
                self.choice(at, style, &["line", "area", "bars"]);
                self.fill(at, fill);
                self.range(at, *samples as f32, 2.0, 1000.0);
            }
            Content::AnalogClock { face, hands, seconds, .. } => { self.fill(at, face); self.maybe_color(at, hands); self.maybe_color(at, seconds); }
            Content::Visualizer { style, bars, fill } => {
                self.choice(at, style, &["bars", "wave", "ring", "dots"]);
                self.range(at, *bars as f32, 4.0, 256.0);
                self.fill(at, fill);
            }
            Content::Calendar { style, today, mark } => { self.text(at, style); self.maybe_color(at, today); if let Some(m) = mark { self.asset(at, m, IMAGES); } }
            Content::Note { style, .. } => self.text(at, style),
            Content::Launcher { items, icon_size, .. } => { self.items(at, items); self.range(at, *icon_size, 8.0, 256.0); }
            Content::Pet { kind, speed } => { self.choice(at, kind, &["cat", "slime", "ghost", "fox", "duck"]); self.range(at, *speed, 0.0, 5.0); }
            Content::Sprite { asset, columns, rows, animations, speed } => {
                self.asset(at, asset, IMAGES);
                self.range(at, *speed, 0.0, 5.0);
                let cells = columns.saturating_mul(*rows);
                if cells == 0 || animations.values().flat_map(|a| &a.frames).any(|f| *f >= cells) { self.report(at, "An animation uses a cell the picture does not have."); }
            }
        }
    }

    fn text(&mut self, at: &str, s: &TextStyle) {
        self.range(&format!("{at}.size"), s.size, 1.0, 1000.0);
        self.range(&format!("{at}.weight"), s.weight as f32, 100.0, 900.0);
        self.range(&format!("{at}.glow"), s.glow, 0.0, 100.0);
        self.range(&format!("{at}.lineHeight"), s.line_height, 0.0, 5.0);
        self.choice(&format!("{at}.align"), &s.align, &["left", "center", "right"]);
        self.choice(&format!("{at}.valign"), &s.valign, &["top", "middle", "bottom"]);
        self.fill(at, &s.fill);
    }

    fn items(&mut self, at: &str, items: &[LaunchItem]) {
        self.count(at, items.len(), 100);
        for (i, item) in items.iter().enumerate() {
            let at = format!("{at}.items[{i}]");
            if let Some(icon) = &item.icon { self.asset(&at, icon, IMAGES); }
            self.action(&at, &item.action);
        }
    }

    fn action(&mut self, at: &str, action: &Action) {
        match action {
            Action::None => {}
            Action::Open { target } => if !safe::may_share(target) { self.report(at, format!("\"{target}\" cannot be opened from a theme.")); },
            Action::Media { command } => self.choice(at, command, &["playPause", "next", "previous", "mute", "volumeUp", "volumeDown"]),
            Action::System { command } => self.choice(at, command, &["startMenu", "showDesktop", "settings", "lock", "search", "taskView", "studio",
                "nextLayout", "nextWindow", "previousWindow", "swapWindow", "makeMain", "freeWindow", "widerMain", "narrowerMain"]),
            Action::ApplyTheme { id } => if !safe::slug(id) { self.report(at, "Choose a theme."); },
            Action::ToggleWidget { id } => if !self.theme.widgets.iter().any(|w| w.id == *id) { self.report(at, format!("There is no widget \"{id}\".")); },
        }
    }

    fn rules(&mut self, at: &str, rules: &[StyleRule]) {
        self.count(at, rules.len(), 500);
        if rules.iter().any(|r| r.selector.trim().is_empty()) { self.report(at, "A style rule has no selector."); }
    }

    fn taskbar(&mut self) {
        let t = &self.theme.taskbar;
        if let Some(a) = &t.alignment { self.choice("taskbar.alignment", a, &["left", "center"]); }
        self.choice("taskbar.mode", &t.mode, &["full", "floating", "islands", "hidden"]);
        self.choice("taskbar.indicator", &t.indicator, &["line", "dot", "glow", "none"]);
        for (path, value, max) in [("taskbar.radius", t.radius, 100.0), ("taskbar.margin", t.margin, 200.0), ("taskbar.height", t.height, 200.0),
            ("taskbar.iconSize", t.icon_size, 96.0), ("taskbar.itemSpacing", t.item_spacing, 64.0)] { self.range(path, value, 0.0, max); }
        self.range("taskbar.magnify", t.magnify, 1.0, 1.6);
        self.choice("taskbar.wheel", &t.wheel, &["none", "volume"]);
        self.fill("taskbar.background", &t.background);
        self.stroke("taskbar.border", &t.border);
        self.maybe_color("taskbar.text", &t.text);
        self.maybe_color("taskbar.indicatorColor", &t.indicator_color);
        if !t.clock_format.is_empty() { self.binding("taskbar.clockFormat", &format!("{{time:{}}}", t.clock_format), &BTreeMap::new()); }
        self.rules("taskbar.rules", &t.rules);
    }

    fn start(&mut self) {
        let s = &self.theme.start;
        self.choice("start.mode", &s.mode, &["windows", "styled", "replacement"]);
        self.choice("start.layout", &s.layout, &["grid", "list", "launchpad", "tiles", "spotlight", "radial"]);
        self.choice("start.animation", &s.animation, &["slide", "fade", "zoom", "none"]);
        self.range("start.width", s.width, 200.0, 8192.0);
        self.range("start.height", s.height, 200.0, 8192.0);
        self.range("start.radius", s.radius, 0.0, 200.0);
        self.range("start.columns", s.columns as f32, 1.0, 20.0);
        self.range("start.iconSize", s.icon_size, 16.0, 256.0);
        self.fill("start.background", &s.background);
        self.stroke("start.border", &s.border);
        self.maybe_color("start.text", &s.text);
        self.items("start.pinned", &s.pinned);
        self.rules("start.rules", &s.rules);
    }

    fn dock(&mut self) {
        let d = &self.theme.dock;
        self.choice("dock.edge", &d.edge, &["bottom", "top", "left", "right"]);
        self.choice("dock.indicator", &d.indicator, &["line", "dot", "glow", "none"]);
        self.range("dock.iconSize", d.icon_size, 16.0, 256.0);
        self.range("dock.magnify", d.magnify, 1.0, 3.0);
        for (path, value) in [("dock.spacing", d.spacing), ("dock.padding", d.padding), ("dock.margin", d.margin), ("dock.radius", d.radius)] {
            self.range(path, value, 0.0, 200.0);
        }
        self.fill("dock.background", &d.background);
        self.stroke("dock.border", &d.border);
        self.items("dock.items", &d.items);
    }

    fn mouse(&mut self) {
        let m = &self.theme.mouse;
        if let Some(c) = &m.cursors {
            if let Some(id) = &c.builtin {
                if !builtin::cursor_sets().iter().any(|set| set.id == *id) { self.report("mouse.cursors", format!("There is no cursor set \"{id}\".")); }
            }
            self.maybe_color("mouse.cursors.fill", &c.fill);
            self.maybe_color("mouse.cursors.outline", &c.outline);
            for (role, file) in &c.files {
                self.choice("mouse.cursors.files", role, &cursor::ROLES);
                self.asset("mouse.cursors.files", file, &["cur", "ani"]);
            }
        }
        for (path, value, min, max) in [("mouse.size", m.size, 32.0, 256.0), ("mouse.speed", m.speed, 1.0, 20.0),
            ("mouse.scrollLines", m.scroll_lines, 1.0, 100.0), ("mouse.doubleClickMs", m.double_click_ms, 200.0, 900.0)] {
            if let Some(v) = value { self.range(path, v as f32, min, max); }
        }
        if let Some(t) = &m.trail {
            self.choice("mouse.trail", &t.style, &["line", "dots", "sparkle", "comet", "rainbow", "bubbles", "snow", "hearts"]);
            self.colors("mouse.trail.colors", &t.colors, 1);
            self.range("mouse.trail.length", t.length, 0.05, 5.0);
            self.range("mouse.trail.size", t.size, 1.0, 100.0);
        }
        if let Some(c) = &m.click {
            self.choice("mouse.click", &c.style, &["ripple", "burst", "ring", "confetti", "spark"]);
            self.colors("mouse.click.colors", &c.colors, 1);
            self.range("mouse.click.size", c.size, 4.0, 400.0);
        }
    }

    fn arrange(&mut self) {
        let a = &self.theme.arrange;
        self.choice("arrange.layout", &a.layout, &arrange::LAYOUTS);
        self.choice("arrange.mainSide", &a.main_side, &["left", "right", "top", "bottom"]);
        self.choice("arrange.newWindows", &a.new_windows, &["first", "last"]);
        self.choice("arrange.travel", &a.travel, &["snap", "smooth", "snappy", "spring", "bounce"]);
        self.range("arrange.gap", a.gap, 0.0, 200.0);
        self.range("arrange.margin", a.margin, 0.0, 400.0);
        self.range("arrange.mainShare", a.main_share, 20.0, 80.0);
        self.range("arrange.travelSeconds", a.travel_seconds, 0.05, 3.0);
        self.count("arrange.keepFree", a.keep_free.len(), 100);
        for (name, m) in [("open", &a.open), ("close", &a.close), ("minimise", &a.minimise), ("restore", &a.restore)] {
            let at = format!("arrange.{name}");
            if !["windows", "snap"].contains(&m.effect.as_str()) && !builtin::moves().iter().any(|e| e.id == m.effect) {
                self.report(&at, format!("There is no movement called \"{}\".", m.effect));
            }
            self.range(&format!("{at}.seconds"), m.seconds, 0.05, 3.0);
            self.range(&format!("{at}.strength"), m.strength, 0.0, 1.0);
            self.choice(&format!("{at}.curve"), &m.curve, &arrange::CURVES);
            self.choice(&format!("{at}.from"), &m.from, &["auto", "up", "down", "left", "right", "pointer"]);
        }
    }

    fn system(&mut self) {
        let t = self.theme;
        let w = &t.windows;
        for (path, c) in [("windows.accent", &w.accent), ("windows.borderColor", &w.border_color), ("windows.inactiveBorderColor", &w.inactive_border_color), ("windows.titleBarColor", &w.title_bar_color),
            ("windows.titleTextColor", &w.title_text_color)] { self.maybe_color(path, c); }
        if let Some(c) = &w.corners { self.choice("windows.corners", c, &["default", "square", "round", "roundSmall"]); }
        if let Some(b) = &w.backdrop { self.choice("windows.backdrop", b, &["default", "none", "mica", "acrylic", "tabbed"]); }
        if let Some(o) = w.inactive_opacity { self.range("windows.inactiveOpacity", o as f32, 20.0, 100.0); }
        if let Some(s) = t.icons.desktop_size { self.range("icons.desktopSize", s as f32, 16.0, 256.0); }
        for (name, file) in &t.icons.system {
            self.choice("icons.system", name, &["thisPc", "recycleEmpty", "recycleFull", "user", "network"]);
            self.asset("icons.system", file, &["ico"]);
        }
        if let Some(pack) = &t.icons.pack {
            if let Some(name) = &pack.builtin {
                let id = name.strip_prefix("builtin:iconpack/").unwrap_or(name);
                if !builtin::icon_packs().iter().any(|(p, _)| *p == id) { self.report("icons.pack", format!("There is no icon pack \"{id}\".")); }
            }
            for file in pack.files.values() { self.asset("icons.pack", file, &["png"]); }
        }
        if let Some(pack) = &t.sounds.pack {
            if !builtin::sounds().iter().any(|p| p.id == *pack) { self.report("sounds.pack", format!("There is no sound pack \"{pack}\".")); }
        }
        for (event, file) in &t.sounds.events {
            if event.is_empty() || !event.chars().all(|c| c.is_ascii_alphanumeric() || c == '.') { self.report("sounds.events", format!("\"{event}\" is not a Windows sound.")); }
            self.asset("sounds.events", file, &["wav"]);
        }
        if let Some(image) = &t.lock_screen.image { self.asset("lockScreen.image", image, IMAGES); }
        if let Some(terminal) = &t.terminal {
            for (path, c) in [("terminal.background", &terminal.background), ("terminal.foreground", &terminal.foreground),
                ("terminal.cursor", &terminal.cursor), ("terminal.selection", &terminal.selection)] { self.color(path, c); }
            if terminal.ansi.len() != 16 { self.report("terminal.ansi", "A terminal needs exactly 16 colours."); }
            for c in &terminal.ansi { self.color("terminal.ansi", c); }
            if let Some(o) = terminal.opacity { self.range("terminal.opacity", o as f32, 0.0, 100.0); }
        }
    }
}

fn glyph_ok(glyph: &str) -> bool {
    (4..=5).contains(&glyph.len()) && u32::from_str_radix(glyph, 16).is_ok_and(|n| char::from_u32(n).is_some())
}

fn hotkey_ok(keys: &str) -> bool {
    let mut parts: Vec<&str> = keys.split('+').map(str::trim).collect();
    let key = parts.pop().unwrap_or("");
    let unique: HashSet<_> = parts.iter().collect();
    let named = matches!(key, "Space" | "Tab" | "Enter" | "Escape" | "Left" | "Right" | "Up" | "Down" | "Home" | "End" | "PageUp" | "PageDown" | "Insert" | "Delete");
    let function = key.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| (1..=24).contains(&n));
    let single = key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric();
    !parts.is_empty() && unique.len() == parts.len() && parts.iter().all(|p| matches!(*p, "Ctrl" | "Alt" | "Shift" | "Win")) && (named || function || single)
}
