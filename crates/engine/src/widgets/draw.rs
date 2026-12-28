//! Draws one widget: a stack of layers, bottom first.
use super::{charts, kept::{self, Kept}, pets, values::{LayerValues, Shown}};
use crate::dock::items::{self, Art};
use crate::render::{mix, ColorF, Painter, RectF, RectI, Shape};
use std::f32::consts::TAU;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows_numerics::Matrix3x2;
use winthemr_theme::{Action, Animation, Content, Fill, Fit, LaunchItem, Layer, TextStyle, Widget};

/// What is happening around the widget while it is drawn.
pub struct Scene<'a> {
    /// Seconds, for motion.
    pub time: f32,
    pub hover: bool,
    /// Hour of the day, so animals know when to sleep.
    pub hour: u32,
    pub bands: Option<[f32; crate::sources::audio::BANDS]>,
    /// The text the user wrote into a note layer.
    pub note: &'a dyn Fn(&str) -> Option<String>,
    pub icon: &'a dyn Fn(&str, f32) -> Option<ID2D1Bitmap1>,
}

/// Puts the widget's coordinates around `center`.
pub fn placed(w: &Widget, center: (f32, f32)) -> Matrix3x2 {
    Matrix3x2::translation(-w.width / 2.0, -w.height / 2.0) * Matrix3x2::scale(w.scale, w.scale) * Matrix3x2::rotation(w.rotation) * Matrix3x2::translation(center.0, center.1)
}

/// The whole widget around `center`.
pub fn widget(p: &Painter, w: &Widget, values: &[LayerValues], scene: &Scene, center: (f32, f32)) {
    p.with_transform(placed(w, center), |p| for i in 0..w.layers.len() { shown_layer(p, w, values, scene, i, None); });
}

/// The same in a window of its own, `size` pixels large, with the help of
/// pictures from the last frame.
pub fn widget_kept(p: &Painter, w: &Widget, values: &[LayerValues], scene: &Scene, center: (f32, f32), size: RectI, kept: &Kept) {
    let place = placed(w, center);
    let runs = kept::runs(w, values);
    let mut i = 0;
    while i < w.layers.len() {
        if let Some(run) = runs.iter().find(|r| r.start == i) {
            if kept.run(p, w, values, scene, run.clone(), place, size) { i = run.end; continue; }
        }
        p.with_transform(place, |p| shown_layer(p, w, values, scene, i, Some(kept)));
        i += 1;
    }
}

pub fn shown_layer(p: &Painter, w: &Widget, values: &[LayerValues], scene: &Scene, index: usize, kept: Option<&Kept>) {
    let (l, v) = (&w.layers[index], &values[index]);
    if v.shown != Shown::Hidden && (scene.hover || !l.hover_only) { layer(p, l, v, scene, kept.map(|k| (k, index, w.scale))); }
}

fn layer(p: &Painter, l: &Layer, v: &LayerValues, scene: &Scene, kept: Option<(&Kept, usize, f32)>) {
    let area = RectF::new(l.x, l.y, l.width, l.height);
    let motion = l.animation.as_ref().filter(|a| a.when != "hover" || scene.hover).map(|a| Motion::at(a, scene.time)).unwrap_or_default();
    p.with_offset(0.0, motion.lift, |p| p.with_spin(area.center(), l.rotation + v.turned + motion.turn, motion.size, |p| {
        p.with_opacity(l.opacity.clamp(0.0, 1.0) * motion.opacity, |p| {
            // Shadows fall the same way however the layer itself is turned.
            let (sin, cos) = (l.rotation + v.turned + motion.turn).to_radians().sin_cos();
            let shadow = l.shadow.as_ref().map(|s| winthemr_theme::Shadow { x: s.x * cos + s.y * sin, y: s.y * cos - s.x * sin, ..s.clone() });
            let inside = |p: &Painter| match l.reveal.as_ref().filter(|_| v.revealed < 1.0) {
                Some(r) => p.with_clip(&Shape::Rect(shown_part(area, &r.side, v.revealed)), |p| content(p, l, v, scene, area)),
                None => content(p, l, v, scene, area),
            };
            let draw = |p: &Painter| {
                if let (Some((kept, index, zoom)), Some(s)) = (kept, &shadow) {
                    if kept.shadow(p, index, l, v, s, zoom, &inside) {
                        return match kept.filled(index) { Some(part) => p.with_clip(&Shape::Rect(part), inside), None => inside(p) };
                    }
                }
                p.with_shadow(shadow.as_ref(), inside);
            };
            if motion.hue != 0.0 { p.with_hue(motion.hue, |p| draw(p)); } else { draw(p); }
        });
    }));
}

fn shown_part(a: RectF, side: &str, k: f32) -> RectF {
    match side {
        "top" => RectF { h: a.h * k, ..a },
        "left" => RectF { w: a.w * k, ..a },
        "right" => RectF { x: a.x + a.w * (1.0 - k), w: a.w * k, ..a },
        _ => RectF { y: a.y + a.h * (1.0 - k), h: a.h * k, ..a },
    }
}

struct Motion { lift: f32, turn: f32, size: f32, opacity: f32, hue: f32 }
impl Default for Motion { fn default() -> Self { Self { lift: 0.0, turn: 0.0, size: 1.0, opacity: 1.0, hue: 0.0 } } }
impl Motion {
    fn at(a: &Animation, time: f32) -> Self {
        let t = (time / if a.seconds > 0.0 { a.seconds.max(0.1) } else { 3.0 }).fract();
        let swing = (t * TAU).sin();
        let amount = |normal: f32| if a.amount == 0.0 { normal } else { a.amount };
        let mut m = Self::default();
        match a.kind.as_str() {
            "float" => m.lift = swing * amount(6.0),
            "pulse" => m.size = 1.0 + (0.5 + swing / 2.0) * amount(0.06),
            "spin" => m.turn = t * 360.0 * if a.amount < 0.0 { -1.0 } else { 1.0 },
            "sway" => m.turn = swing * amount(4.0),
            "fade" => m.opacity = 1.0 - (0.5 + swing / 2.0) * amount(0.6).min(1.0),
            "bounce" => m.lift = -swing.abs() * amount(10.0),
            "hue" => m.hue = t * 360.0,
            _ => {}
        }
        m
    }
}

fn content(p: &Painter, l: &Layer, v: &LayerValues, scene: &Scene, area: RectF) {
    let text = if let Shown::Text(t) = &v.shown { t.as_str() } else { "" };
    match &l.content {
        Content::Text { style, .. } => words(p, text, area, style),
        Content::Shape { shape, fill, stroke, radius } => {
            if shape == "line" {
                let width = stroke.as_ref().map(|s| s.width).filter(|w| *w > 0.0).unwrap_or(area.w.min(area.h)).max(0.5);
                let (cx, cy) = area.center();
                let ends = if area.w >= area.h { ((area.x, cy), (area.right(), cy)) } else { ((cx, area.y), (cx, area.bottom())) };
                if let Some(b) = p.brush(fill, area) { p.line_brush(ends.0, ends.1, &b, width); }
                return;
            }
            let outline = match shape.as_str() { "ellipse" => Shape::Ellipse(area), "pill" => Shape::Round(area, area.h), _ => Shape::Round(area, *radius) };
            p.fill(&outline, fill);
            if let Some(s) = stroke { p.stroke(&outline, s); }
        }
        Content::Image { asset, fit, radius, tint } => {
            let reference = if matches!(v.shown, Shown::Text(_)) { text } else { asset };
            let tint = tint.as_ref().map(|t| p.theme.color(t));
            if !picture(p, reference, area, *fit, *radius, tint) {
                p.fill_color(&Shape::Round(area, *radius), p.faded("$muted", 0.18));
                let s = area.w.min(area.h).min(32.0);
                let (cx, cy) = area.center();
                p.icon("E8B9", RectF::new(cx - s / 2.0, cy - s / 2.0, s, s), p.theme.color("$muted"));
            }
        }
        Content::Icon { color, .. } => p.icon(text, area, p.theme.color_or(color.as_ref(), "$text")),
        Content::Gauge { style, fill, track, thickness, .. } => {
            let level = if let Shown::Level(n) = v.shown { n as f32 / 1000.0 } else { 0.0 };
            charts::gauge(p, area, level, style, fill, track.as_ref(), *thickness);
        }
        Content::Graph { style, fill, samples, .. } => charts::graph(p, area, &v.history, (*samples).clamp(2, 240) as usize, style, fill),
        Content::AnalogClock { face, hands, seconds, ticks } => {
            if let Shown::Clock(h, m, s) = v.shown { charts::clock(p, area, (h, m, s), face, hands.as_ref(), seconds.as_ref(), *ticks); }
        }
        Content::Visualizer { style, bars, fill } => charts::visualizer(p, area, scene.bands.as_ref(), scene.time, style, *bars, fill),
        Content::Calendar { style, today, mark } => if let Shown::Day(y, m, d) = v.shown { charts::calendar(p, area, (y, m, d), style, today.as_ref(), mark.as_deref()); },
        Content::Note { style, .. } => {
            let style = TextStyle { valign: "top".into(), ..style.clone() };
            match (scene.note)(&l.id).filter(|t| !t.is_empty()) {
                Some(written) => p.with_clip(&Shape::Rect(area), |p| p.text_wrapped(&written, area, &style)),
                None => p.with_opacity(0.6, |p| p.text_wrapped(text, area, &style)),
            }
        }
        Content::Launcher { items, icon_size, columns } => for (item, r) in launcher_cells(items, *icon_size, *columns, area) { launch_icon(p, item, r, scene); },
        Content::Pet { kind, speed } => pets::draw(p, kind, scene.time * speed, area),
        Content::Sprite { asset, columns, rows, animations, speed } => pets::sprite(p, asset, (*columns, *rows), animations, scene.time * speed, scene.hour, area),
    }
}

/// Wraps only when there is room for a second line; otherwise long text ends
/// in an ellipsis instead of being cut in half.
fn words(p: &Painter, text: &str, area: RectF, style: &TextStyle) {
    let line = style.size * if style.line_height > 0.0 { style.line_height } else { 1.33 };
    if text.contains('\n') || (area.h >= line * 1.9 && p.text_size(text, style, None).0 > area.w) { p.text_wrapped(text, area, style); }
    else if p.text_size(text, style, None).0 <= area.w + 1.0 {
        // Exact fits must not lose their last letter to rounding.
        p.text(text, RectF::new(area.x, area.y, area.w + 1.0, area.h), style);
    } else { p.text(text, area, style); }
}

/// Bindings may also give a full path, such as the cover of the current song.
fn picture(p: &Painter, reference: &str, area: RectF, how: Fit, radius: f32, tint: Option<ColorF>) -> bool {
    if reference.is_empty() { return false; }
    p.image(reference, area, how, radius, tint)
}

/// Every shortcut with its icon's place.
pub fn launcher_cells(items: &[LaunchItem], size: f32, columns: u32, area: RectF) -> Vec<(&LaunchItem, RectF)> {
    if items.is_empty() { return vec![]; }
    let n = items.len();
    let columns = if columns > 0 { columns as usize } else { (((area.w + 8.0) / (size + 8.0)) as usize).clamp(1, n) };
    let rows = n.div_ceil(columns);
    let (cw, ch) = (area.w / columns as f32, area.h / rows as f32);
    items.iter().enumerate().map(|(i, item)| {
        let (x, y) = (area.x + cw * (i % columns) as f32, area.y + ch * (i / columns) as f32);
        (item, RectF::new(x + (cw - size) / 2.0, y + (ch - size) / 2.0, size, size))
    }).collect()
}

fn launch_icon(p: &Painter, item: &LaunchItem, r: RectF, scene: &Scene) {
    if let Art::Asset(icon) = items::art(item, None, items::pack_of(&p.theme.theme)) { if p.image(&icon, r, Fit::Contain, 0.0, None) { return; } }
    if let Action::Open { target } = &item.action {
        if let Some(b) = (scene.icon)(target, r.w * p.scale) { return p.bitmap(&b, r, Fit::Contain, 0.0, 1.0); }
    }
    // A coloured tile, so a shortcut without a picture still looks intended.
    let seed: u32 = item.name.chars().map(|c| c as u32).sum();
    let from = mix(p.theme.color("$accent"), p.theme.color("$accent2"), (seed % 5) as f32 / 4.0);
    let to = mix(from, ColorF { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, 0.28);
    let shape = Shape::Round(r, r.w * 0.26);
    if let Some(b) = p.linear(&[from, to], 180.0, r) { p.fill_brush(&shape, &b); }
    let light = 0.3 * from.r + 0.59 * from.g + 0.11 * from.b < 0.62;
    let ink = if light { "#FFFFFF" } else { "#14161A" };
    let style = TextStyle { size: r.w * 0.5, weight: 600, align: "center".into(), fill: Fill::Solid { color: ink.into() }, ..Default::default() };
    let letter: String = item.name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "?".into());
    p.text(&letter, r, &style);
}

/// The layer keeps moving by itself.
pub fn moves(l: &Layer, hover: bool) -> bool {
    matches!(l.content, Content::Pet { .. } | Content::Sprite { .. }) || l.animation.as_ref().is_some_and(|a| !a.kind.is_empty() && (a.when != "hover" || hover))
}
pub fn uses_glass(w: &Widget) -> bool {
    w.layers.iter().any(|l| matches!(&l.content, Content::Shape { fill: Fill::Glass { .. }, .. } | Content::AnalogClock { face: Fill::Glass { .. }, .. }))
}
/// Reacts to a click, so its window has to catch the mouse.
pub fn is_interactive(l: &Layer) -> bool {
    l.hover_only || l.on_click.as_ref().is_some_and(|a| *a != Action::None) || matches!(l.content, Content::Note { .. } | Content::Launcher { .. }) || l.animation.as_ref().is_some_and(|a| a.when == "hover")
}
