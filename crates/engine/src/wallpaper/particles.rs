//! Particle wallpapers. Positions are a pure function of time, so a paused
//! wallpaper continues exactly where it was. The studio draws the same.
use super::{random::{hash, noise}, Frame, Next, Source};
use crate::render::{mix, with_alpha, ColorF, Painter, Shape, ThemeCtx, RectF};
use std::{collections::HashMap, time::Duration};
use windows::{core::Interface, Win32::Graphics::Direct2D::{ID2D1Bitmap1, ID2D1Brush, ID2D1SolidColorBrush, D2D1_DRAW_TEXT_OPTIONS_NONE, ID2D1RenderTarget}, Win32::Graphics::DirectWrite::IDWriteTextLayout};
use windows_numerics::{Matrix3x2, Vector2};
use winthemr_theme::{Particles, TextStyle};

const GLYPHS: &str = "アイウエオカキクケコサシスセソタチツテトナニヌネノ0123456789";
const WHITE: ColorF = ColorF { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };

pub struct ParticleField {
    p: Particles,
    colors: Vec<ColorF>,
    background: Vec<ColorF>,
    /// Characters of the matrix style, laid out once.
    glyphs: Vec<IDWriteTextLayout>,
    /// A soft dot per colour for the fireflies.
    glows: HashMap<usize, ID2D1Bitmap1>,
}

impl ParticleField {
    pub fn new(p: Particles, theme: &ThemeCtx) -> Self {
        let list = |colors: &[String], fallback: &str| -> Vec<ColorF> {
            if colors.is_empty() { vec![theme.color(fallback)] } else { colors.iter().map(|c| theme.color(c)).collect() }
        };
        Self { colors: list(&p.colors, "$accent"), background: list(&p.background, "$bg"), p, glyphs: vec![], glows: HashMap::new() }
    }

    /// Only the particles, to lie over a scene.
    pub fn over(p: Particles, theme: &ThemeCtx) -> Self { Self { background: vec![], ..Self::new(p, theme) } }

    fn color(&self, i: i32) -> ColorF {
        let at = hash(i, 91) * (self.colors.len() - 1) as f32;
        let n = at as usize;
        mix(self.colors[n], self.colors[(n + 1).min(self.colors.len() - 1)], at.fract())
    }
}

/// The numbers one frame needs.
struct View<'a> { p: &'a Particles, w: f32, h: f32, t: f32, boost: f32, mouse: Option<(f32, f32)> }

impl View<'_> {
    fn size(&self, i: i32) -> f32 { self.p.size * (0.5 + hash(i, 3)) * self.boost }
    fn count(&self) -> i32 { self.p.count.min(600) as i32 }
    fn drift(&self, i: i32, vx: f32, vy: f32) -> (f32, f32) {
        self.push((hash(i, 1) * self.w + self.t * vx * (hash(i, 4) - 0.5) * 2.0 + noise(self.t * 0.2, i) * 20.0).rem_euclid(self.w),
            (hash(i, 2) * self.h + self.t * vy * (hash(i, 5) - 0.5) * 2.0 + noise(self.t * 0.2, i + 999) * 20.0).rem_euclid(self.h))
    }
    fn fall(&self, i: i32, speed: f32, sway: f32) -> (f32, f32) {
        let tall = self.h + 60.0;
        self.push((hash(i, 1) * self.w + (self.t * 0.6 + i as f32).sin() * sway).rem_euclid(self.w),
            (hash(i, 2) * tall + self.t * speed * (0.5 + hash(i, 6))).rem_euclid(tall) - 30.0)
    }
    /// The mouse pushes particles away or pulls them closer.
    fn push(&self, x: f32, y: f32) -> (f32, f32) {
        let (Some(m), "repel" | "attract") = (self.mouse, self.p.mouse.as_str()) else { return (x, y) };
        let (dx, dy) = (x - m.0, y - m.1);
        let d = dx.hypot(dy).max(0.001);
        const REACH: f32 = 170.0;
        if d > REACH { return (x, y); }
        let k = (1.0 - d / REACH).powi(2) * 80.0 * if self.p.mouse == "repel" { 1.0 } else { -(d / 80.0).min(1.0) };
        (x + dx / d * k, y + dy / d * k)
    }
}

/// One brush for everything; changing its colour is much cheaper than a new one.
struct Pen<'a> { p: &'a Painter<'a>, brush: ID2D1SolidColorBrush, any: ID2D1Brush }
impl Pen<'_> {
    fn ink(&self, c: ColorF, alpha: f32) -> &ID2D1Brush { unsafe { self.brush.SetColor(&with_alpha(c, alpha)); } &self.any }
    fn disc(&self, x: f32, y: f32, r: f32, c: ColorF, alpha: f32) {
        let r = r.max(0.2);
        self.p.fill_brush(&Shape::Ellipse(RectF::new(x - r, y - r, r * 2.0, r * 2.0)), self.ink(c, alpha));
    }
    fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, c: ColorF, alpha: f32) {
        let ink = self.ink(c, alpha);
        unsafe { self.p.dc.DrawLine(Vector2 { x: a.0, y: a.1 }, Vector2 { x: b.0, y: b.1 }, ink, width, None); }
    }
}

impl Source for ParticleField {
    fn paint(&mut self, f: &Frame, p: &Painter) {
        let (w, h) = (f.area.w, f.area.h);
        if self.background.is_empty() { /* Lies over something else. */ }
        else if self.background.len() == 1 { p.fill_color(&Shape::Rect(f.area), ColorF { a: 1.0, ..self.background[0] }); }
        else if let Some(b) = p.linear(&self.background, 163.0, f.area) { p.fill_brush(&Shape::Rect(f.area), &b); }
        let Some((brush, any)) = p.pen().and_then(|b| Some((b.clone(), b.cast().ok()?))) else { return };
        let pen = Pen { p, brush, any };
        let settings = self.p.clone();
        let v = View { p: &settings, w, h, t: f.time * settings.speed, boost: 1.0 + settings.audio * f.audio * 1.5, mouse: f.mouse };
        let all = 0..v.count();
        match settings.style.as_str() {
            "network" => {
                let points: Vec<_> = all.map(|i| (v.drift(i, 22.0, 22.0), self.color(i), v.size(i))).collect();
                for (at, c, s) in &points { pen.disc(at.0, at.1, s * 0.6, *c, 0.9); }
                let reach = ((w * h) / points.len().max(1) as f32).sqrt().min(126.0) * 1.35;
                let width = (settings.size * 0.28).max(0.6);
                let link = |a: (f32, f32), b: (f32, f32), c: ColorF, reach: f32| {
                    let d2 = (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);
                    if d2 < reach * reach { pen.line(a, b, width, c, (1.0 - d2.sqrt() / reach) * 0.55); }
                };
                let near = &points[..points.len().min(260)];
                for (i, a) in near.iter().enumerate() {
                    for b in &near[i + 1..] { link(a.0, b.0, a.1, reach); }
                    if let (Some(m), "link") = (f.mouse, settings.mouse.as_str()) { link(a.0, m, a.1, 220.0); }
                }
            }
            "snow" => for i in all {
                let (x, y) = v.fall(i, 38.0, 26.0);
                pen.disc(x, y, v.size(i) * 0.7, self.color(i), 0.35 + hash(i, 7) * 0.6);
            },
            "rain" => for i in all {
                let ((x, y), s) = (v.fall(i, 620.0, 0.0), v.size(i));
                let len = 12.0 + s * 5.0;
                pen.line((x, y), (x - len * 0.14, y + len), (s * 0.35).max(0.6), self.color(i), 0.2 + hash(i, 7) * 0.5);
            },
            "fireflies" => for i in all {
                let glow = (v.t * (0.6 + hash(i, 8)) + i as f32).sin().max(0.0).powi(2);
                if glow < 0.02 { continue; }
                let ((x, y), r) = (v.drift(i, 26.0, 16.0), v.size(i) * 5.0);
                // A handful of shades is enough, and each needs only one small picture.
                let shade = (hash(i, 91) * 7.0) as usize;
                if let std::collections::hash_map::Entry::Vacant(slot) = self.glows.entry(shade) {
                    let at = shade as f32 / 7.0 * (self.colors.len() - 1) as f32;
                    let c = mix(self.colors[at as usize], self.colors[(at as usize + 1).min(self.colors.len() - 1)], at.fract());
                    if let Some(b) = glow_picture(p, f.theme, c) { slot.insert(b); }
                }
                if let Some(b) = self.glows.get(&shade) { p.bitmap(b, RectF::new(x - r, y - r, r * 2.0, r * 2.0), winthemr_theme::Fit::Stretch, 0.0, glow); }
            },
            "bubbles" => for i in all {
                let ((x, y), r, c) = (v.fall(i, 34.0, 18.0), v.size(i) * 2.6, self.color(i));
                let y = h - y;
                pen.disc(x, y, r, c, 0.1);
                p.stroke_color(&Shape::Ellipse(RectF::new(x - r, y - r, r * 2.0, r * 2.0)), with_alpha(c, 0.6), 1.2);
                if let Some(shine) = p.arc((x, y), r * 0.68, 288.0, 63.0) { p.stroke_path(&shine, pen.ink(c, 0.6), 1.2); }
            },
            "stars" => for i in all {
                let x = (hash(i, 1) * w + v.t * 2.5 * (0.3 + hash(i, 3))).rem_euclid(w);
                let (x, y) = v.push(x, hash(i, 2) * h);
                pen.disc(x, y, v.size(i) * 0.42, self.color(i), 0.25 + 0.75 * (v.t * (0.3 + hash(i, 8) * 1.2) + i as f32 * 2.0).sin().abs());
            },
            "leaves" => {
                let Some(leaf) = p.path(|s| unsafe {
                    use windows::Win32::Graphics::Direct2D::{Common::*, D2D1_QUADRATIC_BEZIER_SEGMENT as Q};
                    s.BeginFigure(Vector2 { x: -1.0, y: 0.0 }, D2D1_FIGURE_BEGIN_FILLED);
                    s.AddQuadraticBezier(&Q { point1: Vector2 { x: 0.0, y: -1.0 }, point2: Vector2 { x: 1.0, y: 0.0 } });
                    s.AddQuadraticBezier(&Q { point1: Vector2 { x: 0.0, y: 1.0 }, point2: Vector2 { x: -1.0, y: 0.0 } });
                    s.EndFigure(D2D1_FIGURE_END_CLOSED);
                }).and_then(|g| g.cast().ok()) else { return };
                let shape = Shape::Path(leaf, RectF::default());
                for i in all {
                    let ((x, y), r) = (v.fall(i, 46.0, 70.0), v.size(i) * 2.6);
                    let flat = 0.35 + 0.65 * (v.t * 0.9 + i as f32).sin().abs();
                    let turn = (v.t * (hash(i, 8) - 0.5) * 2.0 + i as f32).to_degrees();
                    p.with_transform(Matrix3x2::scale(r, r * flat) * Matrix3x2::rotation(turn) * Matrix3x2::translation(x, y), |p| p.fill_brush(&shape, pen.ink(self.color(i), 0.9)));
                }
            }
            "matrix" => self.matrix(&v, &pen),
            _ => for i in all {
                let (x, y) = v.drift(i, 14.0, 14.0);
                pen.disc(x, y, v.size(i), self.color(i), 0.4 + hash(i, 7) * 0.55);
            },
        }
    }

    fn next(&self, _: &Frame) -> Next {
        // Letters jump from cell to cell, so more frames would look the same.
        if self.p.style == "matrix" { Next::After(Duration::from_millis(70)) } else { Next::Frame }
    }
    fn wants_audio(&self) -> bool { self.p.audio > 0.0 }
}

impl ParticleField {
    fn matrix(&mut self, v: &View, pen: &Pen) {
        let cell = (v.p.size * 5.0).max(10.0);
        if self.glyphs.is_empty() {
            let style = TextStyle { font: "Cascadia Mono".into(), size: cell * 0.9, weight: 600, align: "center".into(), ..Default::default() };
            self.glyphs = GLYPHS.chars().filter_map(|c| pen.p.layout(&c.to_string(), cell, cell, &style)).collect();
        }
        let Ok(target) = pen.p.dc.cast::<ID2D1RenderTarget>() else { return };
        if self.glyphs.is_empty() { return; }
        let columns = (v.w / cell).ceil() as i32;
        let lanes = columns.min((v.p.count as i32).max(8));
        for n in 0..lanes {
            let column = if lanes < columns { (hash(n, 1) * columns as f32) as i32 } else { n };
            let length = 8 + (hash(n, 2) * 16.0) as i32;
            let rows = (v.h / cell).ceil() as i32 + length;
            let head = (hash(n, 3) * rows as f32 + v.t * (6.0 + hash(n, 4) * 10.0)).rem_euclid(rows as f32) as i32;
            let color = self.color(n);
            for k in 0..length {
                let y = (head - k) as f32 * cell;
                if y < 0.0 || y > v.h + cell { continue; }
                let (ink, alpha) = if k == 0 { (mix(color, WHITE, 0.6), 1.0) } else { (color, (1.0 - k as f32 / length as f32) * 0.85) };
                let glyph = (hash(n * 57 + head - k, (v.t * 0.7 + k as f32 * 0.1) as i32) * self.glyphs.len() as f32) as usize;
                unsafe { target.DrawTextLayout(Vector2 { x: column as f32 * cell, y: y - cell * 0.8 }, &self.glyphs[glyph.min(self.glyphs.len() - 1)], pen.ink(ink, alpha), D2D1_DRAW_TEXT_OPTIONS_NONE); }
            }
        }
    }
}

fn glow_picture(p: &Painter, theme: &ThemeCtx, c: ColorF) -> Option<ID2D1Bitmap1> {
    let picture = p.gfx.create_target(48, 48).ok()?;
    let r = RectF::new(0.0, 0.0, 48.0, 48.0);
    Painter::offscreen(p.gfx, theme, &picture, 1.0, (0, 0), |q| {
        // Bright core, then a wide soft halo.
        let stops = [c, with_alpha(c, 0.45), with_alpha(c, 0.18), with_alpha(c, 0.05), with_alpha(c, 0.0)];
        if let Some(b) = q.radial(&stops, r) { q.fill_brush(&Shape::Ellipse(r), &b); }
    }).ok()?;
    Some(picture)
}
