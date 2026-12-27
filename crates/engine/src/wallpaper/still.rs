//! Colours, gradients, pictures and slideshows. These draw once and then rest.
use super::{Frame, Next, Source};
use crate::render::{fit, image, ColorF, Gfx, Painter, RectF, Shape, SurfaceWindow, ThemeCtx};
use anyhow::Result;
use std::time::Duration;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use winthemr_theme::{Fill, Fit, TextStyle, Wallpaper};

pub struct Still { wallpaper: Wallpaper, message: Option<(String, String)>, seen_mouse: Option<(f32, f32)>, painted: bool, offset: (f32, f32) }

/// How far, in DIPs, full parallax moves the picture.
const PARALLAX: f32 = 30.0;

impl Still {
    pub fn new(wallpaper: Wallpaper) -> Self { Self { wallpaper, message: None, seen_mouse: None, painted: false, offset: (0.0, 0.0) } }
    /// Stands in for a wallpaper that cannot be shown, and says why.
    pub fn broken(_theme: &ThemeCtx, title: &str, detail: &str) -> Self {
        let stops = vec!["$bg".into(), "$surface".into(), "$bg".into()];
        Self { message: Some((title.into(), detail.lines().next().unwrap_or("").chars().take(200).collect())), ..Self::new(Wallpaper::Gradient { stops, angle: 135.0, animate: false }) }
    }
    fn overscan(&self) -> f32 { match &self.wallpaper { Wallpaper::Image { parallax, .. } => parallax.clamp(0.0, 1.0) * PARALLAX, _ => 0.0 } }
}

impl Source for Still {
    fn paint(&mut self, f: &Frame, p: &Painter) {
        let area = f.area.inflate(self.overscan());
        let shape = Shape::Rect(area);
        p.fill_color(&shape, opaque(f.theme.color("$bg")));
        match &self.wallpaper {
            Wallpaper::Color { color } => p.fill_color(&shape, f.theme.color(color)),
            Wallpaper::Gradient { stops, angle, animate } => {
                let turn = if *animate { (f.time * 0.25).sin() * 40.0 } else { 0.0 };
                p.fill(&shape, &Fill::Linear { stops: stops.clone(), angle: angle + turn });
            }
            Wallpaper::Image { asset, fit, blur, dim, .. } => {
                if let Some(b) = load(f.gfx, f.theme, asset, area, p.scale, *fit) {
                    let b = if *blur > 0.0 { crate::render::blur(f.gfx, &b.0, blur * p.scale / b.1).map(|x| (x, b.1)).unwrap_or(b) } else { b };
                    draw_picture(p, &b, area, *fit, 1.0);
                }
                if *dim > 0.0 { p.fill_color(&shape, ColorF { r: 0.0, g: 0.0, b: 0.0, a: dim.min(1.0) }); }
            }
            _ => {}
        }
        if let Some((title, detail)) = &self.message {
            let center = |size: f32, color: &str| TextStyle { size, align: "center".into(), fill: Fill::Solid { color: color.into() }, ..Default::default() };
            let mid = area.y + area.h / 2.0;
            p.text(title, RectF::new(area.x + 40.0, mid - 30.0, area.w - 80.0, 32.0), &center(20.0, "$text"));
            p.text(detail, RectF::new(area.x + 40.0, mid + 4.0, area.w - 80.0, 24.0), &center(13.0, "$muted"));
        }
    }

    /// Parallax paints a larger picture once and lets the compositor move it.
    fn present(&mut self, f: &Frame, window: &SurfaceWindow) -> Result<()> {
        let margin = self.overscan();
        if margin == 0.0 { return window.paint(f.theme, None, |p| self.paint(f, p)); }
        if !self.painted {
            let px = (margin * f.scale).ceil();
            let r = window.rect();
            window.set_canvas(Some((r.w + px as i32 * 2, r.h + px as i32 * 2)));
            window.paint(f.theme, None, |p| p.with_offset(margin, margin, |p| self.paint(f, p)))?;
            self.painted = true;
        }
        self.seen_mouse = f.mouse.or(self.seen_mouse);
        let want = self.seen_mouse.map_or((0.0, 0.0), |(x, y)| ((0.5 - x / f.area.w) * 2.0 * margin, (0.5 - y / f.area.h) * 2.0 * margin));
        // Glide towards the target so quick mouse moves stay soft.
        self.offset.0 += (want.0 - self.offset.0) * 0.18;
        self.offset.1 += (want.1 - self.offset.1) * 0.18;
        window.set_placement((self.offset.0 - margin) * f.scale, (self.offset.1 - margin) * f.scale, 1.0, 1.0);
        Ok(())
    }

    fn next(&self, f: &Frame) -> Next {
        match &self.wallpaper {
            Wallpaper::Gradient { animate: true, .. } => Next::After(Duration::from_millis(100)),
            Wallpaper::Image { .. } if self.overscan() > 0.0 => {
                let margin = self.overscan();
                let still = f.mouse.is_none_or(|(x, y)| {
                    let want = ((0.5 - x / f.area.w) * 2.0 * margin, (0.5 - y / f.area.h) * 2.0 * margin);
                    (want.0 - self.offset.0).abs() < 0.2 && (want.1 - self.offset.1).abs() < 0.2
                });
                if still { Next::After(Duration::from_millis(120)) } else { Next::Frame }
            }
            _ => Next::Never,
        }
    }
}

fn opaque(c: ColorF) -> ColorF { ColorF { a: 1.0, ..c } }

/// Decodes a picture at the size it will have on screen. Also returns how many
/// screen pixels one picture pixel covers.
fn load(gfx: &Gfx, theme: &ThemeCtx, asset: &str, area: RectF, scale: f32, how: Fit) -> Option<(ID2D1Bitmap1, f32)> {
    let exact = matches!(how, Fit::Center | Fit::Tile);
    let (w, h) = if exact { (u32::MAX, u32::MAX) } else { ((area.w * scale) as u32, (area.h * scale) as u32) };
    let result = theme.asset(asset).and_then(|(bytes, _)| image::decode(gfx, &bytes, w, h));
    let bitmap = result.inspect_err(|e| crate::log!("wallpaper {asset}: {e:#}")).ok()?;
    let size = unsafe { bitmap.GetPixelSize() };
    let k = if exact { scale } else { fit((size.width as f32, size.height as f32), area, how).w * scale / size.width as f32 };
    Some((bitmap, k))
}
fn draw_picture(p: &Painter, picture: &(ID2D1Bitmap1, f32), area: RectF, how: Fit, opacity: f32) { p.bitmap(&picture.0, area, how, 0.0, opacity); }

pub struct Slideshow { assets: Vec<String>, seconds: f32, how: Fit, now: Option<(usize, ID2D1Bitmap1, f32)>, before: Option<(ID2D1Bitmap1, f32)> }

const CROSSFADE: f32 = 1.2;

impl Slideshow {
    pub fn new(assets: Vec<String>, seconds: f32, how: Fit) -> Self { Self { assets, seconds: seconds.max(CROSSFADE * 2.0), how, now: None, before: None } }
    fn fading(&self, f: &Frame) -> bool { self.before.is_some() && f.time % self.seconds < CROSSFADE }
}

impl Source for Slideshow {
    fn paint(&mut self, f: &Frame, p: &Painter) {
        let shape = Shape::Rect(f.area);
        p.fill_color(&shape, opaque(f.theme.color("$bg")));
        if self.assets.is_empty() { return; }
        let index = (f.time / self.seconds) as usize % self.assets.len();
        if self.now.as_ref().map(|n| n.0) != Some(index) {
            let fresh = load(f.gfx, f.theme, &self.assets[index], f.area, f.scale, self.how);
            self.before = self.now.take().map(|n| (n.1, n.2));
            self.now = fresh.map(|(b, k)| (index, b, k));
        }
        let k = if self.fading(f) { f.time % self.seconds / CROSSFADE } else { self.before = None; 1.0 };
        if let Some(b) = &self.before { draw_picture(p, b, f.area, self.how, 1.0); }
        if let Some((_, b, s)) = &self.now { draw_picture(p, &(b.clone(), *s), f.area, self.how, k); }
    }
    fn next(&self, f: &Frame) -> Next {
        if self.assets.len() < 2 { Next::Never } else if self.fading(f) { Next::Frame }
        else { Next::After(Duration::from_secs_f32(self.seconds - f.time % self.seconds + 0.01)) }
    }
}
