//! Where widgets and their layers are on the screen. Matches the studio.
use crate::render::{Monitor, RectF, RectI};
use winthemr_theme::{Anchor, Animation, Layer, Widget};

fn shares(a: Anchor) -> (f32, f32) {
    use Anchor::*;
    let x = match a { TopLeft | Left | BottomLeft => 0.0, Top | Center | Bottom => 0.5, _ => 1.0 };
    let y = match a { TopLeft | Top | TopRight => 0.0, Left | Center | Right => 0.5, _ => 1.0 };
    (x, y)
}

/// The widget's box on its monitor in DIPs, before turning.
pub fn place(w: &Widget, screen: (f32, f32)) -> RectF {
    let (width, height) = (w.width * w.scale, w.height * w.scale);
    let (h, v) = shares(w.anchor);
    RectF::new((screen.0 - width) * h + w.x, (screen.1 - height) * v + w.y, width, height)
}
/// Sets `x` and `y` so the box ends up at this position, keeping the anchor.
pub fn move_to(w: &mut Widget, screen: (f32, f32), x: f32, y: f32) {
    let (h, v) = shares(w.anchor);
    w.x = ((x - (screen.0 - w.width * w.scale) * h) * 10.0).round() / 10.0;
    w.y = ((y - (screen.1 - w.height * w.scale) * v) * 10.0).round() / 10.0;
}

/// How far drawing may reach past a layer's own box.
pub fn overflow(l: &Layer) -> f32 {
    let shadow = l.shadow.as_ref().map_or(0.0, |s| s.blur * 1.5 + s.x.abs().max(s.y.abs()));
    let glow = match &l.content {
        winthemr_theme::Content::Text { style, .. } | winthemr_theme::Content::Note { style, .. } | winthemr_theme::Content::Calendar { style, .. } => style.glow * 1.5,
        _ => 0.0,
    };
    let motion = l.animation.as_ref().map_or(0.0, |a| travel(a, l.width.max(l.height)));
    shadow.max(glow) + motion + 2.0
}
fn travel(a: &Animation, size: f32) -> f32 {
    let amount = a.amount.abs();
    match a.kind.as_str() {
        "float" => if amount > 0.0 { amount } else { 6.0 },
        "bounce" => if amount > 0.0 { amount } else { 10.0 },
        "pulse" => size * if amount > 0.0 { amount } else { 0.06 } / 2.0,
        // A turning box needs the room of its circumscribed circle.
        "spin" => size * 0.21,
        "sway" => size * 0.1,
        _ => 0.0,
    }
}

/// The area a layer can touch, in the widget's own coordinates.
pub fn reach(l: &Layer) -> RectF {
    let r = RectF::new(l.x, l.y, l.width, l.height);
    let turned = if l.rotation == 0.0 { r } else { turn(r, l.rotation) };
    turned.inflate(overflow(l))
}
/// The upright box around `r` after turning it around `center`.
pub fn turned(r: RectF, center: (f32, f32), degrees: f32) -> RectF {
    let (s, c) = degrees.to_radians().sin_cos();
    let (x, y) = (r.center().0 - center.0, r.center().1 - center.1);
    let t = turn(r, degrees);
    RectF::new(center.0 + x * c - y * s - t.w / 2.0, center.1 + x * s + y * c - t.h / 2.0, t.w, t.h)
}
/// The upright box around a turned box.
fn turn(r: RectF, degrees: f32) -> RectF {
    let (s, c) = degrees.to_radians().sin_cos();
    let (w, h) = (r.w * c.abs() + r.h * s.abs(), r.w * s.abs() + r.h * c.abs());
    let (x, y) = r.center();
    RectF::new(x - w / 2.0, y - h / 2.0, w, h)
}

/// The window a widget needs: everything any layer can touch, turned and scaled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Physical screen pixels.
    pub window: RectI,
    /// The widget's centre inside the window, in DIPs.
    pub center: (f32, f32),
}

pub fn frame(w: &Widget, m: &Monitor) -> Frame {
    let screen = m.rect.to_dips(m.scale);
    let at = place(w, (screen.w, screen.h));
    let own = w.layers.iter().map(reach).fold(RectF::new(0.0, 0.0, w.width, w.height), |a, b| a.union(&b));
    // Relative to the widget's centre, scaled, then turned around it.
    let k = w.scale;
    let around = RectF::new((own.x - w.width / 2.0) * k, (own.y - w.height / 2.0) * k, own.w * k, own.h * k);
    let corners = [(around.x, around.y), (around.right(), around.y), (around.x, around.bottom()), (around.right(), around.bottom())];
    let (s, c) = w.rotation.to_radians().sin_cos();
    let mut b = RectF::new(0.0, 0.0, 0.0, 0.0);
    for (x, y) in corners { b = b.union(&RectF::new(x * c - y * s, x * s + y * c, 0.0, 0.0)); }
    let (cx, cy) = at.center();
    let x = m.rect.x + ((cx + b.x) * m.scale).floor() as i32;
    let y = m.rect.y + ((cy + b.y) * m.scale).floor() as i32;
    let window = RectI::new(x, y, (b.w * m.scale).ceil() as i32 + 1, (b.h * m.scale).ceil() as i32 + 1);
    Frame { window, center: (cx - (x - m.rect.x) as f32 / m.scale, cy - (y - m.rect.y) as f32 / m.scale) }
}

/// A point in the window to the widget's own coordinates.
pub fn to_widget(w: &Widget, f: &Frame, x: f32, y: f32) -> (f32, f32) {
    let (dx, dy) = (x - f.center.0, y - f.center.1);
    let (s, c) = (-w.rotation).to_radians().sin_cos();
    ((dx * c - dy * s) / w.scale + w.width / 2.0, (dx * s + dy * c) / w.scale + w.height / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn monitor() -> Monitor { Monitor { rect: RectI::new(0, 0, 1920, 1080), work: RectI::new(0, 0, 1920, 1032), scale: 1.5, primary: true } }
    #[test]
    fn anchors_and_back() {
        let mut w = Widget { anchor: Anchor::BottomRight, x: -20.0, y: -30.0, width: 200.0, height: 100.0, ..Default::default() };
        let r = place(&w, (1280.0, 720.0));
        assert_eq!((r.x, r.y), (1060.0, 590.0));
        move_to(&mut w, (1280.0, 720.0), 1000.0, 500.0);
        assert_eq!((w.x, w.y), (-80.0, -120.0));
    }
    #[test]
    fn a_turned_widget_gets_a_window_that_holds_it() {
        let w = Widget { width: 200.0, height: 100.0, rotation: 90.0, x: 100.0, y: 100.0, layers: vec![], ..Default::default() };
        let f = frame(&w, &monitor());
        assert!(f.window.w >= 150 && f.window.w <= 153, "{f:?}");
        assert!(f.window.h >= 300 && f.window.h <= 303, "{f:?}");
        let (x, y) = to_widget(&w, &f, f.center.0, f.center.1);
        assert!((x - 100.0).abs() < 0.01 && (y - 50.0).abs() < 0.01);
    }
}
