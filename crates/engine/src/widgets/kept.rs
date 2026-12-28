//! Pictures kept between frames, so that a tick redraws a hand and not the
//! dial, and so that no shadow is blurred twice.
//!
//! Layers that rarely change ("still") are flattened, run by run, into one
//! picture each. Layers that turn or move by themselves are drawn every time,
//! but their shadow is blurred once and turns along.
use super::{draw::{self, Scene}, place, values::{LayerValues, Shown}};
use crate::render::{Painter, RectF, RectI};
use std::{cell::RefCell, collections::HashMap, ops::Range};
use windows::Win32::Graphics::Direct2D::{Common::D2D1_COMPOSITE_MODE_SOURCE_OVER, ID2D1Bitmap1, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR};
use windows_numerics::Matrix3x2;
use winthemr_theme::{binding::Refresh, Content, Layer, Shadow, Widget};

type Look = (Shown, f32, f32);
fn look(v: &LayerValues) -> Look { (v.shown.clone(), v.turned, v.revealed) }

struct Run { hover: bool, looks: Vec<Look>, picture: ID2D1Bitmap1 }
/// A blurred shadow without its offset. `area` is where it goes, in the
/// layer's unturned coordinates; everything the layer draws is inside.
#[derive(Clone)]
struct Shade { shown: Shown, revealed: f32, picture: ID2D1Bitmap1, area: RectF }

/// Belongs to one window of one theme; made new when either changes.
#[derive(Default)]
pub struct Kept { runs: RefCell<HashMap<usize, Run>>, shades: RefCell<HashMap<usize, Shade>> }

/// Changes too often, or for reasons `LayerValues` does not know.
fn is_lively(l: &Layer, v: &LayerValues) -> bool {
    l.turn.is_some() || draw::moves(l, true) || v.refresh(l) >= Refresh::Second
        || matches!(l.content, Content::Visualizer { .. } | Content::Note { .. } | Content::Launcher { .. })
}
fn keeps_shade(l: &Layer) -> bool {
    (l.turn.is_some() || l.animation.is_some()) && matches!(l.content, Content::Image { .. } | Content::Icon { .. } | Content::Shape { .. })
}

/// The still layers worth flattening: runs with a shadow, in a widget where
/// something else moves.
pub fn runs(w: &Widget, values: &[LayerValues]) -> Vec<Range<usize>> {
    let lively: Vec<bool> = w.layers.iter().zip(values).map(|(l, v)| is_lively(l, v)).collect();
    if !lively.contains(&true) { return vec![]; }
    let mut out = vec![];
    let mut from = 0;
    for i in 0..=lively.len() {
        if i < lively.len() && !lively[i] { continue; }
        if w.layers[from..i].iter().any(|l| l.shadow.is_some()) { out.push(from..i); }
        from = i + 1;
    }
    out
}

impl Kept {
    pub fn clear(&self) { self.runs.borrow_mut().clear(); self.shades.borrow_mut().clear(); }

    /// Draws these still layers from their picture. `size` is the window in
    /// pixels, `place` puts the widget into it.
    pub fn run(&self, p: &Painter, w: &Widget, values: &[LayerValues], scene: &Scene, range: Range<usize>, place: Matrix3x2, size: RectI) -> bool {
        let looks: Vec<Look> = values[range.clone()].iter().map(look).collect();
        let mut runs = self.runs.borrow_mut();
        if !runs.get(&range.start).is_some_and(|r| r.hover == scene.hover && r.looks == looks) {
            let Ok(picture) = p.gfx.create_target(size.w.max(1) as u32, size.h.max(1) as u32) else { return false };
            let drawn = Painter::offscreen(p.gfx, p.theme, &picture, p.scale, p.origin, |p| p.with_transform(place, |p| {
                for i in range.clone() { draw::shown_layer(p, w, values, scene, i, None); }
            }));
            if drawn.is_err() { return false; }
            runs.insert(range.start, Run { hover: scene.hover, looks, picture });
        }
        let to = RectI::new(0, 0, size.w, size.h).to_dips(p.scale);
        // Pixel for pixel, so nothing gets softer.
        unsafe { p.dc.DrawBitmap(&runs[&range.start].picture, Some(&to.d2d()), 1.0, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None, None); }
        true
    }

    /// Draws a turning layer's shadow from its picture. `draw` paints the layer
    /// where it is without turning.
    pub fn shadow(&self, p: &Painter, index: usize, l: &Layer, v: &LayerValues, s: &Shadow, zoom: f32, draw: &dyn Fn(&Painter)) -> bool {
        if !keeps_shade(l) { return false; }
        let mut shades = self.shades.borrow_mut();
        if !shades.get(&index).is_some_and(|k| k.shown == v.shown && k.revealed == v.revealed) {
            let Some(shade) = blurred(p, l, v, s, zoom, draw) else { return false };
            shades.insert(index, shade);
        }
        let k = &shades[&index];
        unsafe { p.dc.DrawBitmap(&k.picture, Some(&k.area.offset(s.x, s.y).d2d()), 1.0, D2D1_INTERPOLATION_MODE_LINEAR, None, None); }
        true
    }

    /// What changes when a layer turns: only the box around the hand itself,
    /// not the whole circle. Needs a picture of its shadow.
    pub fn swept(&self, index: usize, l: &Layer, v: &LayerValues, before: f32) -> Option<RectF> {
        if draw::moves(l, true) { return None; }
        let shades = self.shades.borrow();
        let k = shades.get(&index).filter(|k| k.shown == v.shown && k.revealed == v.revealed)?;
        let s = l.shadow.as_ref()?;
        let center = (l.x + l.width / 2.0, l.y + l.height / 2.0);
        let at = |degrees: f32| { let r = place::turned(k.area, center, l.rotation + degrees); r.union(&r.offset(s.x, s.y)) };
        Some(at(before).union(&at(v.turned)).inflate(1.5))
    }

    /// The part of the unturned layer that is not empty.
    pub fn filled(&self, index: usize) -> Option<RectF> { self.shades.borrow().get(&index).map(|k| k.area) }
}

fn blurred(p: &Painter, l: &Layer, v: &LayerValues, s: &Shadow, zoom: f32, draw: &dyn Fn(&Painter)) -> Option<Shade> {
    let room = s.blur.max(0.0) * 1.5 + 2.0;
    let area = RectF::new(l.x, l.y, l.width, l.height).inflate(room);
    let px = p.scale * zoom;
    let (w, h) = ((area.w * px).ceil().max(1.0) as u32, (area.h * px).ceil().max(1.0) as u32);
    let whole = p.gfx.create_target(w, h).ok()?;
    let flat = Shadow { x: 0.0, y: 0.0, ..s.clone() };
    Painter::offscreen(p.gfx, p.theme, &whole, px, p.origin, |p| p.with_offset(-area.x, -area.y, |p| p.shadow_only(&flat, draw))).ok()?;
    // Keep only the part with something in it: a hand is mostly empty.
    let (w, h, pixels) = p.gfx.read_pixels(&whole).ok()?;
    let (x, y, right, bottom) = filled(w, h, &pixels)?;
    let picture = p.gfx.create_target(right - x, bottom - y).ok()?;
    p.gfx.draw_to(&picture, |dc| {
        unsafe { dc.DrawImage(&whole, Some(&windows_numerics::Vector2 { x: -(x as f32), y: -(y as f32) }), None, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, D2D1_COMPOSITE_MODE_SOURCE_OVER); }
        Ok(())
    }).ok()?;
    let area = RectF::new(area.x + x as f32 / px, area.y + y as f32 / px, (right - x) as f32 / px, (bottom - y) as f32 / px);
    Some(Shade { shown: v.shown.clone(), revealed: v.revealed, picture, area })
}

/// The box around all pixels that are not empty, with one pixel to spare:
/// left, top, right, bottom.
fn filled(w: u32, h: u32, bgra: &[u8]) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (i, _) in bgra.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 0) {
        let (x, y) = (i as u32 % w, i as u32 / w);
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
    }
    (x1 > x0).then(|| (x0.saturating_sub(1), y0.saturating_sub(1), (x1 + 1).min(w), (y1 + 1).min(h)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset(id: &str) -> (Widget, Vec<LayerValues>) {
        let w = winthemr_theme::builtin::widgets().iter().find(|p| p.id == id).unwrap().widget.clone();
        let v = w.layers.iter().map(LayerValues::new).collect();
        (w, v)
    }

    #[test]
    fn only_the_dial_is_flattened() {
        let (w, v) = preset("station-clock");
        assert_eq!(runs(&w, &v), [0..1]);
        let (w, v) = preset("boiler-gauge");
        assert_eq!(runs(&w, &v), [0..1]);
        // Nothing moves on a shelf, so there is nothing to gain.
        let (w, v) = preset("shelf");
        assert!(runs(&w, &v).is_empty());
    }

    #[test]
    fn finds_the_filled_part() {
        let mut p = vec![0u8; 10 * 8 * 4];
        assert_eq!(filled(10, 8, &p), None);
        for (x, y) in [(4, 3), (5, 6)] { p[(y * 10 + x) * 4 + 3] = 9; }
        assert_eq!(filled(10, 8, &p), Some((3, 2, 7, 8)));
    }
}
