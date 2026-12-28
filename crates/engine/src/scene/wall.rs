//! Draws a scene on one monitor. Only what changed is drawn again.
use super::{art::{Art, Sheet}, cards::Surroundings, show::Show};
use crate::{apps, render::*, wallpaper::{Frame, Next, ParticleField, Source}};
use anyhow::Result;
use std::{cell::RefCell, f32::consts::TAU, hash::{Hash, Hasher}, rc::Rc};
use windows::{core::Interface, Win32::Graphics::Direct2D::{Common::*, *}};
use windows_numerics::{Matrix3x2, Vector2};
use winthemr_theme::{scene::{Look, Scene}, stage::{Bubble, Spark, View}, Fill, Fit, Shadow, TextStyle};

/// Pixel art keeps whole pixels as long as that makes it at most this much
/// larger than it needs to be.
const WHOLE: f32 = 1.34;
/// More separate areas than this are not worth it.
const MOST_PARTS: usize = 8;
/// From this share of the screen on, everything is drawn at once.
const MOST_AREA: f32 = 0.6;
const GLOW: f32 = 16.0;

/// Where the stage is on the monitor, in DIPs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout { /** DIPs per stage unit. */ pub k: (f32, f32), pub at: (f32, f32), size: (f32, f32) }
impl Layout {
    pub fn new(scene: &Scene, (w, h): (f32, f32), scale: f32) -> Self {
        let size = (scene.width.max(1.0), scene.height.max(1.0));
        let (kx, ky) = (w / size.0, h / size.1);
        let k = match scene.fit { Fit::Contain => kx.min(ky), Fit::Center => 1.0, _ => kx.max(ky) };
        let whole = |k: f32| {
            let exact = k * scale;
            let whole = if scene.fit == Fit::Contain { exact.floor() } else { exact.ceil() }.max(1.0);
            if scene.pixelated && (whole / exact).max(exact / whole) <= WHOLE { whole / scale } else { k }
        };
        let k = if scene.fit == Fit::Stretch { (kx, ky) } else { (whole(k), whole(k)) };
        // On whole pixels, or a sharp background would be soft everywhere.
        let snap = |v: f32| (v * scale).round() / scale;
        Self { k, at: (snap((w - size.0 * k.0) / 2.0), snap((h - size.1 * k.1) / 2.0)), size }
    }
    pub fn to_stage(self, (x, y): (f32, f32)) -> (f32, f32) { ((x - self.at.0) / self.k.0, (y - self.at.1) / self.k.1) }
    fn point(self, x: f32, y: f32) -> (f32, f32) { (self.at.0 + x * self.k.0, self.at.1 + y * self.k.1) }
    fn stage(self) -> RectF { RectF::new(self.at.0, self.at.1, self.size.0 * self.k.0, self.size.1 * self.k.1) }
}

/// Something that was drawn: where, and what it looked like.
#[derive(Clone, PartialEq)]
struct Mark { who: (u8, u32), area: RectF, look: u64 }

pub struct SceneWall {
    show: Rc<RefCell<Show>>,
    art: Rc<RefCell<Art>>,
    icons: Option<Rc<RefCell<apps::Icons>>>,
    weather: Option<ParticleField>,
    drawn: Option<(Vec<Mark>, Option<[f32; 4]>)>,
    seen: u64,
    changed: bool,
    shapes: Option<Shapes>,
}

/// Outlines for bursts, one unit large around the middle.
struct Shapes { heart: Shape, star: Shape, leaf: Shape }

impl SceneWall {
    pub fn new(show: Rc<RefCell<Show>>, art: Rc<RefCell<Art>>, icons: Option<Rc<RefCell<apps::Icons>>>, theme: &ThemeCtx) -> Self {
        let weather = show.borrow().stage.scene.weather.clone().map(|w| ParticleField::over(w, theme));
        Self { show, art, icons, weather, drawn: None, seen: 0, changed: true, shapes: None }
    }

    /// What is on screen now. Two equal lists look the same.
    fn marks(&self, show: &Show, views: &[View], layout: Layout) -> Vec<Mark> {
        let time = show.time().to_bits();
        let mut marks = vec![];
        for v in views {
            let (cx, cy) = layout.point(v.x, v.y);
            let (w, h) = (v.width * layout.k.0, v.height * layout.k.1);
            let box_ = if v.rotation == 0.0 { (w, h) } else { let (s, c) = v.rotation.to_radians().sin_cos(); (w * c.abs() + h * s.abs(), w * s.abs() + h * c.abs()) };
            let mut hash = std::hash::DefaultHasher::new();
            for f in [v.x, v.y, v.width, v.height, v.rotation, v.opacity, v.hover] { f.to_bits().hash(&mut hash); }
            (v.mirrored, v.cell).hash(&mut hash);
            let mut reach = 2.0;
            if let Some(card) = &show.cards[v.actor] {
                card.version.hash(&mut hash);
                let hovered = v.hover > 0.0 || show.stage.hovered() == Some(v.uid);
                hovered.hash(&mut hash);
                if card.moves(hovered) || (card.hears() && show.bands.is_some_and(|b| b.iter().any(|b| *b > 0.0))) { time.hash(&mut hash); }
                reach += card.overflow * layout.k.0.max(layout.k.1);
            }
            if v.hover > 0.0 { reach += GLOW * 2.0; }
            marks.push(Mark { who: (0, v.uid), area: RectF::new(cx - box_.0 / 2.0, cy - box_.1 / 2.0, box_.0, box_.1).inflate(reach), look: hash.finish() });
        }
        marks
    }

    fn sheet(&self, f: &Frame, show: &Show, layout: Layout, actor: usize) -> Option<Rc<Sheet>> {
        let a = &show.stage.scene.actors[actor];
        let size = (a.width * layout.k.0 * f.scale, a.height * layout.k.1 * f.scale);
        let (asset, grid) = match &a.look { Look::Picture { asset } => (asset, (1, 1)), Look::Sprite { asset, columns, rows, .. } => (asset, (*columns, *rows)), _ => return None };
        self.art.borrow_mut().sheet(f.gfx, f.theme, asset, grid, size, show.stage.scene.pixelated)
    }

    /// `part` = only this area is wanted. `glass` = cards may blur what is
    /// behind them, which is not possible while that blur itself is made.
    fn draw(&mut self, f: &Frame, p: &Painter, views: &[View], part: Option<RectF>, glass: bool) {
        let shared = self.show.clone();
        let show = shared.borrow();
        let scene = &show.stage.scene;
        let layout = Layout::new(scene, (f.area.w, f.area.h), f.scale);
        let stage = layout.stage();
        let wanted = |r: &RectF| part.is_none_or(|p| r.x < p.right() && p.x < r.right() && r.y < p.bottom() && p.y < r.bottom());

        let background = scene.background.as_ref().and_then(|b| self.art.borrow_mut().sheet(f.gfx, f.theme, b, (1, 1), (stage.w * f.scale, stage.h * f.scale), scene.pixelated));
        let covers = background.as_ref().is_some_and(|b| b.opaque) && stage.x <= 0.0 && stage.y <= 0.0 && stage.right() >= f.area.w && stage.bottom() >= f.area.h;
        if !covers { p.fill_color(&Shape::Rect(f.area), ColorF { a: 1.0, ..f.theme.color("$bg") }); p.fill(&Shape::Rect(f.area), &scene.fill); }
        if let Some(b) = &background { picture(p, b, &cut_to(b.source(0), stage), stage, 1.0); }

        let icon = |target: &str, px: f32| match self.icons.as_ref()?.borrow_mut().get(target, px) { apps::Icon::Ready(b) => Some(b.clone()), _ => None };
        let around = Surroundings { time: show.time(), bands: show.bands, icon: &icon };
        let marks = self.marks(&show, views, layout);
        for (v, mark) in views.iter().zip(&marks) {
            if v.opacity <= 0.003 || !wanted(&mark.area) { continue; }
            let a = &scene.actors[v.actor];
            let center = layout.point(v.x, v.y);
            let (w, h) = (v.width * layout.k.0, v.height * layout.k.1);
            let glow = a.hover.as_ref().and_then(|h| h.glow.as_ref()).filter(|_| v.hover > 0.01).map(|c| {
                let c = f.theme.color(c);
                let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
                Shadow { color: format!("#{:02X}{:02X}{:02X}{:02X}", byte(c.r), byte(c.g), byte(c.b), byte(c.a * v.hover)), blur: GLOW, x: 0.0, y: 0.0 }
            });
            if let Some(card) = &show.cards[v.actor] {
                if card.glass && !glass { continue; }
                let k = (v.width / a.width * layout.k.0, v.height / a.height * layout.k.1);
                p.with_opacity(v.opacity, |p| p.with_shadow(glow.as_ref(), |p| card.draw(p, center, k, v.rotation, &around, v.hover > 0.5 || show.stage.hovered() == Some(v.uid))));
                continue;
            }
            let Some(sheet) = self.sheet(f, &show, layout, v.actor) else {
                // A place without a picture shows a soft light when it may glow.
                if let (Look::Area, Some(g)) = (&a.look, &glow) {
                    let shape = Shape::Round(RectF::new(center.0 - w / 2.0, center.1 - h / 2.0, w, h), w.min(h) * 0.12);
                    p.fill_color(&shape, with_alpha(f.theme.color(&g.color), 0.22));
                    p.stroke_color(&shape, with_alpha(f.theme.color(&g.color), 0.8), 2.0);
                }
                continue;
            };
            let mut area = RectF::new(-w / 2.0, -h / 2.0, w, h);
            if sheet.hard && v.rotation == 0.0 {
                let snap = |v: f32| (v * f.scale).round() / f.scale;
                area = RectF::new(snap(center.0 + area.x) - center.0, snap(center.1 + area.y) - center.1, snap(w).max(1.0 / f.scale), snap(h).max(1.0 / f.scale));
            }
            let side = if v.mirrored { -1.0 } else { 1.0 };
            if v.mirrored { area.x = -area.right(); }
            let from = sheet.source(v.cell.unwrap_or(0));
            p.with_transform(Matrix3x2::scale(side, 1.0) * Matrix3x2::rotation(v.rotation) * Matrix3x2::translation(center.0, center.1), |p| p.with_shadow(glow.as_ref(), |p| picture(p, &sheet, &from, area, v.opacity)));
        }

        if self.shapes.is_none() && !show.stage.sparks().is_empty() { self.shapes = Shapes::new(p); }
        if let (Some(shapes), Some(pen)) = (&self.shapes, p.pen()) {
            if let Ok(any) = pen.cast::<ID2D1Brush>() { for s in show.stage.sparks().iter().filter(|s| wanted(&spark_area(s, layout))) { spark(p, shapes, s, layout, &pen, &any); } }
        }
        if let Some(w) = &mut self.weather { w.paint(&Frame { time: show.time(), mouse: show.pointer.map(|(x, y)| layout.point(x, y)), ..*f }, p); }
        if let Some([r, g, b, a]) = show.light { p.fill_color(&Shape::Rect(f.area), ColorF { r, g, b, a }); }
        for v in views {
            if let Some(b) = &v.bubble { let r = bubble(p, b, layout, f.area, false); if wanted(&r) { bubble(p, b, layout, f.area, true); } }
            let tip = scene.actors[v.actor].hover.as_ref().and_then(|h| h.tooltip.as_ref()).filter(|t| !t.is_empty() && v.hover > 0.01 && v.bubble.is_none() && !in_hand(&show, v));
            if let Some(text) = tip { tooltip(p, text, v, layout, f.area); }
        }
    }

    /// Areas that look different from what is on screen; `None` = draw all.
    fn differences(&mut self, f: &Frame, show: &Show, views: &[View]) -> Option<Vec<RectF>> {
        let layout = Layout::new(&show.stage.scene, (f.area.w, f.area.h), f.scale);
        let mut marks = self.marks(show, views, layout);
        for (i, s) in show.stage.sparks().iter().enumerate() { marks.push(Mark { who: (1, i as u32), area: spark_area(s, layout), look: u64::from(show.time().to_bits()) }); }
        for v in views {
            let tip = show.stage.scene.actors[v.actor].hover.as_ref().is_some_and(|h| h.tooltip.as_ref().is_some_and(|t| !t.is_empty())) && v.hover > 0.01;
            if v.bubble.is_none() && !tip { continue; }
            let mut hash = std::hash::DefaultHasher::new();
            for x in [v.x, v.y, v.height, v.hover, v.bubble.as_ref().map_or(0.0, |b| b.opacity)] { x.to_bits().hash(&mut hash); }
            v.bubble.as_ref().map(|b| &b.text).hash(&mut hash);
            in_hand(show, v).hash(&mut hash);
            // Measuring text needs a painter; this is room for the largest one.
            let (x, y) = layout.point(v.x, v.y - v.height / 2.0);
            let left = (x - BUBBLE).clamp(0.0, (f.area.w - BUBBLE * 2.0).max(0.0));
            marks.push(Mark { who: (2, v.uid), area: RectF::new(left, y - 180.0, BUBBLE * 2.0, 200.0), look: hash.finish() });
        }
        let before = self.drawn.replace((marks.clone(), show.light));
        let (old, light) = before?;
        if self.weather.is_some() || light != show.light { return None; }
        let mut parts: Vec<RectF> = vec![];
        let now: std::collections::HashMap<_, _> = marks.iter().map(|m| (m.who, m)).collect();
        let was: std::collections::HashMap<_, _> = old.iter().map(|m| (m.who, m)).collect();
        for m in &old { if now.get(&m.who).is_none_or(|n| *n != m) { join(&mut parts, m.area); } }
        for m in &marks { if was.get(&m.who).is_none_or(|o| *o != m) { join(&mut parts, m.area); } }
        let area: f32 = parts.iter().map(|r| r.w * r.h).sum();
        (area < f.area.w * f.area.h * MOST_AREA).then_some(parts)
    }
}

/// Adds an area to the list, together with whatever it touches.
fn join(parts: &mut Vec<RectF>, mut r: RectF) {
    let touches = |a: &RectF, b: &RectF| a.x <= b.right() && b.x <= a.right() && a.y <= b.bottom() && b.y <= a.bottom();
    while let Some(i) = parts.iter().position(|p| touches(p, &r)) { r = r.union(&parts.swap_remove(i)); }
    if parts.len() >= MOST_PARTS {
        // Together with the one that makes it grow least.
        let extra = |p: &RectF| { let u = p.union(&r); u.w * u.h - p.w * p.h };
        if let Some(i) = (0..parts.len()).min_by(|a, b| extra(&parts[*a]).total_cmp(&extra(&parts[*b]))) { let p = parts.swap_remove(i); return join(parts, p.union(&r)); }
    }
    parts.push(r);
}

impl Source for SceneWall {
    fn paint(&mut self, f: &Frame, p: &Painter) {
        let views = self.show.borrow().stage.views();
        self.draw(f, p, &views, None, f.preview);
    }

    fn present(&mut self, f: &Frame, window: &SurfaceWindow) -> Result<()> {
        let shared = self.show.clone();
        let show = shared.borrow();
        self.seen = show.version;
        let views = show.stage.views();
        let parts = self.differences(f, &show, &views);
        drop(show);
        self.changed = parts.as_ref().is_none_or(|p| !p.is_empty());
        let result = match parts {
            None => window.paint(f.theme, None, |p| self.draw(f, p, &views, None, true)),
            Some(parts) => parts.into_iter().try_for_each(|r| window.paint(f.theme, Some(r), |p| self.draw(f, p, &views, Some(r.inflate(1.0)), true))),
        };
        // Nobody knows what is on screen after an error.
        if result.is_err() { self.drawn = None; }
        result
    }

    fn next(&self, _: &Frame) -> Next { match self.show.borrow().quiet_for() { None => Next::Never, Some(d) if d.is_zero() => Next::Frame, Some(d) => Next::After(d) } }
    fn wants_audio(&self) -> bool { self.show.borrow().hears }
    fn is_stale(&self) -> bool { self.seen != self.show.borrow().version }
    fn changed(&self) -> bool { self.changed }
}

fn in_hand(show: &Show, v: &View) -> bool { show.stage.body(v.uid).is_some_and(|b| b.is_in_hand()) }

fn picture(p: &Painter, sheet: &Sheet, from: &RectF, to: RectF, opacity: f32) {
    let mode = if sheet.hard { D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { D2D1_INTERPOLATION_MODE_LINEAR };
    unsafe { p.dc.DrawBitmap(&sheet.bitmap, Some(&to.d2d()), opacity, mode, Some(&from.d2d()), None); }
}

/// The middle part of a picture that has the shape of `to`.
fn cut_to(from: RectF, to: RectF) -> RectF {
    let k = (from.w / to.w.max(1.0)).min(from.h / to.h.max(1.0));
    let (w, h) = (to.w * k, to.h * k);
    RectF::new(from.x + (from.w - w) / 2.0, from.y + (from.h - h) / 2.0, w, h)
}

// ------------------------------------------------------------------- words

/// Half of the widest bubble with its shadow, in DIPs.
const BUBBLE: f32 = 150.0;
const WIDEST: f32 = 230.0;

/// Text on a small rounded card, above or over a point. Returns its place.
fn card(p: &Painter, text: &str, style: &TextStyle, pad: (f32, f32), (x, bottom): (f32, f32), screen: RectF, draw: Option<(&Fill, f32)>) -> RectF {
    let (w, h) = p.text_size(text, style, Some(WIDEST));
    // Never higher than what `differences` leaves room for.
    let (w, h) = ((w + 1.0).min(WIDEST) + pad.0 * 2.0, h.min(130.0) + pad.1 * 2.0);
    let left = (x - w / 2.0).clamp(8.0, (screen.w - w - 8.0).max(8.0));
    let r = RectF::new(left, (bottom - h).max(8.0), w, h);
    let Some((fill, opacity)) = draw else { return r };
    p.with_opacity(opacity, |p| {
        let shadow = Shadow { color: "#00000040".into(), blur: 14.0, x: 0.0, y: 3.0 };
        p.panel(r, 14.0_f32.min(h / 2.0), fill, None, Some(&shadow));
        p.text_wrapped(text, RectF::new(r.x + pad.0, r.y + pad.1, r.w - pad.0 * 2.0 + 1.0, r.h - pad.1 * 2.0), style);
    });
    r
}

fn bubble(p: &Painter, b: &Bubble, layout: Layout, screen: RectF, draw: bool) -> RectF {
    let (x, y) = layout.point(b.x, b.y);
    let paper = Fill::Solid { color: "#FFFFFFF5".into() };
    let style = TextStyle { size: 14.0, weight: 600, align: "center".into(), fill: Fill::Solid { color: "#22252B".into() }, ..Default::default() };
    let r = card(p, &b.text, &style, (14.0, 9.0), (x, y - 12.0), screen, draw.then_some((&paper, b.opacity)));
    if draw {
        let tip = x.clamp(r.x + 16.0, (r.right() - 16.0).max(r.x + 16.0));
        if let Some(tail) = p.polyline(&[(tip - 6.0, r.bottom() - 0.5), (tip + 6.0, r.bottom() - 0.5), (tip, r.bottom() + 7.0)], true).and_then(|g| g.cast().ok()) {
            p.with_opacity(b.opacity, |p| p.fill(&Shape::Path(tail, r), &paper));
        }
    }
    r.inflate(20.0)
}

fn tooltip(p: &Painter, text: &str, v: &View, layout: Layout, screen: RectF) {
    let (x, y) = layout.point(v.x, v.y - v.height / 2.0);
    let style = TextStyle { size: 12.5, weight: 500, align: "center".into(), fill: Fill::Solid { color: "#FFFFFF".into() }, ..Default::default() };
    card(p, text, &style, (11.0, 6.0), (x, y - 8.0), screen, Some((&Fill::Solid { color: "#1C1E24E0".into() }, v.hover * v.opacity)));
}

// ------------------------------------------------------------------- bursts

impl Shapes {
    fn new(p: &Painter) -> Option<Self> {
        let at = |x: f32, y: f32| Vector2 { x, y };
        let shape = |build: &dyn Fn(&ID2D1GeometrySink)| Some(Shape::Path(p.path(|s| build(s))?.cast().ok()?, RectF::new(-0.5, -0.5, 1.0, 1.0)));
        let curve = |s: &ID2D1GeometrySink, a: Vector2, b: Vector2, c: Vector2| unsafe { s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: c }) };
        Some(Self {
            heart: shape(&|s| unsafe {
                s.BeginFigure(at(0.0, 0.48), D2D1_FIGURE_BEGIN_FILLED);
                curve(s, at(-0.75, -0.02), at(-0.42, -0.62), at(0.0, -0.22));
                curve(s, at(0.42, -0.62), at(0.75, -0.02), at(0.0, 0.48));
                s.EndFigure(D2D1_FIGURE_END_CLOSED);
            })?,
            star: shape(&|s| unsafe {
                // Four points with hollow sides: a twinkle rather than a badge.
                s.BeginFigure(at(0.0, -0.55), D2D1_FIGURE_BEGIN_FILLED);
                for (x, y) in [(0.55, 0.0), (0.0, 0.55), (-0.55, 0.0), (0.0, -0.55)] { s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: at(0.0, 0.0), point2: at(x, y) }); }
                s.EndFigure(D2D1_FIGURE_END_CLOSED);
            })?,
            leaf: shape(&|s| unsafe {
                s.BeginFigure(at(-0.5, 0.0), D2D1_FIGURE_BEGIN_FILLED);
                s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: at(0.0, -0.45), point2: at(0.5, 0.0) });
                s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: at(0.0, 0.45), point2: at(-0.5, 0.0) });
                s.EndFigure(D2D1_FIGURE_END_CLOSED);
            })?,
        })
    }
}

fn spark_area(s: &Spark, layout: Layout) -> RectF {
    let (x, y) = layout.point(s.x, s.y);
    let r = s.size * layout.k.0.max(layout.k.1) * 0.8 + 2.0;
    RectF::new(x - r, y - r, r * 2.0, r * 2.0)
}

fn spark(p: &Painter, shapes: &Shapes, s: &Spark, layout: Layout, pen: &ID2D1SolidColorBrush, any: &ID2D1Brush) {
    let (x, y) = layout.point(s.x, s.y);
    let size = s.size * layout.k.0.max(layout.k.1);
    if size < 0.3 { return; }
    let color = p.theme.color(&s.color);
    unsafe { pen.SetColor(&with_alpha(color, s.opacity)); }
    let place = Matrix3x2::scale(size, size) * Matrix3x2::rotation(s.turn) * Matrix3x2::translation(x, y);
    p.with_transform(place, |p| match s.style {
        "hearts" => p.fill_brush(&shapes.heart, any),
        "stars" | "sparks" => p.fill_brush(&shapes.star, any),
        "leaves" => p.fill_brush(&shapes.leaf, any),
        // Paper turns over while it falls.
        "confetti" => { let flat = 0.3 + 0.7 * (s.turn / 360.0 * TAU * 0.7).cos().abs(); p.fill_brush(&Shape::Round(RectF::new(-0.35, -0.5 * flat, 0.7, flat), 0.08), any); }
        "notes" => {
            p.fill_brush(&Shape::Ellipse(RectF::new(-0.4, 0.12, 0.46, 0.34)), any);
            p.fill_brush(&Shape::Rect(RectF::new(-0.02, -0.5, 0.08, 0.8)), any);
            p.fill_brush(&Shape::Round(RectF::new(-0.02, -0.5, 0.34, 0.16), 0.06), any);
        }
        _ => p.fill_brush(&Shape::Ellipse(RectF::new(-0.5, -0.5, 1.0, 1.0)), any),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pixel_art_gets_whole_pixels_when_they_fit() {
        let mut scene = Scene { width: 480.0, height: 270.0, pixelated: true, ..Default::default() };
        let l = Layout::new(&scene, (1920.0, 1080.0), 1.0);
        assert_eq!((l.k, l.at), ((4.0, 4.0), (0.0, 0.0)));
        // 5.33 pixels each: six and a little cut off at the sides.
        let l = Layout::new(&scene, (1706.667, 960.0), 1.5);
        assert!((l.k.0 * 1.5 - 6.0).abs() < 0.001 && l.at.0 < 0.0);
        // A small screen would lose too much.
        let l = Layout::new(&scene, (600.0, 338.0), 1.0);
        assert!((l.k.0 - 1.252).abs() < 0.01, "{l:?}");
        scene.fit = Fit::Contain;
        let l = Layout::new(&scene, (2560.0, 1600.0), 1.0);
        assert_eq!((l.k.0, l.at.1), (5.0, 125.0));
        assert_eq!(l.to_stage((80.0, 125.0)), (0.0, 0.0));
    }
    #[test]
    fn areas_that_touch_become_one() {
        let mut parts = vec![];
        for i in 0..40 { join(&mut parts, RectF::new((i % 20) as f32 * 100.0, (i / 20) as f32 * 300.0, 40.0, 40.0)); }
        assert!(parts.len() <= MOST_PARTS);
        let mut two = vec![RectF::new(0.0, 0.0, 10.0, 10.0), RectF::new(20.0, 0.0, 10.0, 10.0)];
        join(&mut two, RectF::new(5.0, 0.0, 20.0, 5.0));
        assert_eq!(two, [RectF::new(0.0, 0.0, 30.0, 10.0)]);
    }
}
