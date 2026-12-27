//! Draws trails and particles.
use super::particles::{Look, Particle, Scene, Shown, TrailKind};
use crate::render::{mix, with_alpha, ColorF, Painter, RectF, Shape};
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::ID2D1Geometry;
use windows_numerics::{Matrix3x2, Vector2};

/// Shapes one unit wide, made once and stretched to size.
#[derive(Default)]
pub struct Shapes {
    star: Option<ID2D1Geometry>,
    heart: Option<ID2D1Geometry>,
}

pub struct Style<'a> {
    pub trail: Option<(TrailKind, &'a [ColorF], f32, f32)>,
    pub click: &'a [ColorF],
}

/// The area the scene covers now, in DIPs. Only this part is drawn again.
pub fn bounds(scene: &Scene, now: f32, trail_size: f32) -> Option<RectF> {
    let path = scene.path.iter().map(|p| RectF::new(p.0, p.1, 0.0, 0.0).inflate(trail_size * 2.5 + 4.0));
    let loose = scene.particles.iter().filter_map(|p| p.at(now)).map(|s| RectF::new(s.x, s.y, 0.0, 0.0).inflate(s.size * 1.3 + 4.0));
    path.chain(loose).reduce(|a, b| a.union(&b))
}

pub fn paint(p: &Painter, scene: &Scene, style: &Style, shapes: &mut Shapes, now: f32) {
    if let Some((kind, colors, size, length)) = style.trail {
        if !matches!(kind, TrailKind::Loose(_)) { ribbon(p, scene, kind, colors, size, length, now); }
    }
    for particle in &scene.particles {
        let Some(shown) = particle.at(now) else { continue };
        let of_click = matches!(particle.look, Look::Ring | Look::Ripple | Look::Confetti | Look::Streak) || particle.is_burst();
        let colors = if of_click { style.click } else { style.trail.map_or(style.click, |t| t.1) };
        let Some(color) = colors.get(particle.color % colors.len().max(1)) else { continue };
        draw(p, particle, shown, with_alpha(*color, shown.alpha), shapes);
    }
}

fn draw(p: &Painter, particle: &Particle, s: Shown, color: ColorF, shapes: &mut Shapes) {
    let half = s.size / 2.0;
    let area = RectF::new(s.x - half, s.y - half, s.size, s.size);
    match particle.look {
        Look::Dot => p.fill_color(&Shape::Ellipse(area), color),
        Look::Ring => p.stroke_color(&Shape::Ellipse(area.inflate(half)), color, 2.5),
        Look::Ripple => p.fill_color(&Shape::Ellipse(area.inflate(half)), with_alpha(color, 0.35)),
        Look::Bubble => {
            let ball = area.inflate(half * 0.4);
            p.fill_color(&Shape::Ellipse(ball), with_alpha(color, 0.18));
            p.stroke_color(&Shape::Ellipse(ball), color, 1.3);
            let shine = ball.w * 0.22;
            p.fill_color(&Shape::Ellipse(RectF::new(ball.x + ball.w * 0.24, ball.y + ball.h * 0.2, shine, shine)), ColorF { r: 1.0, g: 1.0, b: 1.0, a: color.a * 0.8 });
        }
        Look::Confetti => p.with_spin((s.x, s.y), s.degrees, 1.0, |p| {
            // Turning in the air: the paper gets thinner and wider again.
            let flat = (s.degrees * 0.03).cos().abs().max(0.2);
            p.fill_color(&Shape::Round(RectF::new(s.x - half, s.y - half * 0.6 * flat, s.size, s.size * 0.6 * flat), 1.0), color);
        }),
        Look::Streak => {
            let (sin, cos) = s.degrees.to_radians().sin_cos();
            p.line((s.x - cos * half, s.y - sin * half), (s.x + cos * half, s.y + sin * half), color, 2.4);
        }
        Look::Flake => p.with_spin((s.x, s.y), s.degrees, 1.0, |p| {
            for arm in 0..3 {
                let (sin, cos) = (arm as f32 * 60f32.to_radians()).sin_cos();
                p.line((s.x - cos * half, s.y - sin * half), (s.x + cos * half, s.y + sin * half), color, (s.size * 0.12).max(1.0));
            }
        }),
        Look::Star => stretched(p, shapes.star.get_or_insert_with(|| star(p)), s, color),
        Look::Heart => stretched(p, shapes.heart.get_or_insert_with(|| heart(p)), s, color),
    }
}

fn stretched(p: &Painter, shape: &ID2D1Geometry, s: Shown, color: ColorF) {
    let m = Matrix3x2::scale(s.size * 2.0, s.size * 2.0) * Matrix3x2::rotation(s.degrees) * Matrix3x2::translation(s.x, s.y);
    p.with_transform(m, |p| p.fill_color(&Shape::Path(shape.clone(), RectF::new(-0.5, -0.5, 1.0, 1.0)), color));
}

fn empty(p: &Painter) -> ID2D1Geometry {
    // Only when Windows is out of memory: draw nothing rather than fail.
    unsafe { p.gfx.d2d_factory.cast::<windows::Win32::Graphics::Direct2D::ID2D1Factory>().unwrap().CreateRectangleGeometry(&RectF::default().d2d()).unwrap().cast().unwrap() }
}

/// Four thin points, like light catching glass.
fn star(p: &Painter) -> ID2D1Geometry {
    let points: Vec<(f32, f32)> = (0..8).map(|i| {
        let (sin, cos) = (i as f32 * 45f32.to_radians()).sin_cos();
        let r = if i % 2 == 0 { 0.5 } else { 0.11 };
        (sin * r, -cos * r)
    }).collect();
    p.polyline(&points, true).and_then(|g| g.cast().ok()).unwrap_or_else(|| empty(p))
}

fn heart(p: &Painter) -> ID2D1Geometry {
    let v = |x: f32, y: f32| Vector2 { x, y };
    let curve = |a, b, c| D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: c };
    p.path(|sink| unsafe {
        sink.BeginFigure(v(0.0, 0.45), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddBezier(&curve(v(-0.62, 0.05), v(-0.5, -0.45), v(-0.22, -0.42)));
        sink.AddBezier(&curve(v(-0.08, -0.42), v(0.0, -0.3), v(0.0, -0.2)));
        sink.AddBezier(&curve(v(0.0, -0.3), v(0.08, -0.42), v(0.22, -0.42)));
        sink.AddBezier(&curve(v(0.5, -0.45), v(0.62, 0.05), v(0.0, 0.45)));
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    }).and_then(|g| g.cast().ok()).unwrap_or_else(|| empty(p))
}

/// A line that follows the pointer and thins out towards its end.
fn ribbon(p: &Painter, scene: &Scene, kind: TrailKind, colors: &[ColorF], size: f32, length: f32, now: f32) {
    let (Some(first), Some(last)) = (colors.first(), colors.last()) else { return };
    let points = smooth(&scene.path);
    for pair in points.windows(2) {
        let age = ((now - pair[1].2) / length).clamp(0.0, 1.0);
        let left = 1.0 - age;
        let (color, width) = match kind {
            TrailKind::Rainbow => (rainbow(age * 300.0 + now * 140.0), size * left),
            TrailKind::Line => (with_alpha(*first, left.min(0.3) / 0.3), size * 0.6 * left.powf(0.4)),
            _ => (mix(*last, *first, left), size * left.powf(1.3)),
        };
        if width > 0.2 { p.line((pair[0].0, pair[0].1), (pair[1].0, pair[1].1), color, width); }
    }
    if let (TrailKind::Comet, Some(head)) = (kind, points.last()) {
        let fresh = (1.0 - (now - head.2) / length).clamp(0.0, 1.0);
        let glow = RectF::new(head.0, head.1, 0.0, 0.0).inflate(size * 2.2);
        if let Some(brush) = p.radial(&[with_alpha(*first, 0.55 * fresh), with_alpha(*first, 0.0)], glow) { p.fill_brush(&Shape::Ellipse(glow), &brush); }
    }
}

/// Rounds the corners a fast hand leaves between two frames (Catmull-Rom).
fn smooth(path: &[(f32, f32, f32)]) -> Vec<(f32, f32, f32)> {
    let mut out = Vec::with_capacity(path.len() * 4);
    for i in 0..path.len().saturating_sub(1) {
        let (a, b, c, d) = (path[i.saturating_sub(1)], path[i], path[i + 1], path[(i + 2).min(path.len() - 1)]);
        let steps = ((c.0 - b.0).hypot(c.1 - b.1) / 7.0).clamp(1.0, 8.0) as usize;
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let at = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1), b.2 + (c.2 - b.2) * t));
        }
    }
    out.extend(path.last());
    out
}

fn rainbow(degrees: f32) -> ColorF {
    let channel = |shift: f32| {
        let h = ((degrees + shift).rem_euclid(360.0)) / 60.0;
        (2.0 - (h - 3.0).abs().min(3.0) + 0.0).clamp(0.0, 1.0) * 0.85 + 0.15
    };
    ColorF { r: channel(180.0), g: channel(60.0), b: channel(300.0), a: 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothing_keeps_the_ends() {
        let path = [(0.0, 0.0, 0.0), (40.0, 0.0, 0.1), (40.0, 40.0, 0.2)];
        let s = smooth(&path);
        assert_eq!((s[0], s[s.len() - 1]), (path[0], path[2]));
        assert!(s.len() > 8 && s.iter().all(|p| p.0 > -8.0 && p.0 < 48.0));
    }

    #[test]
    fn the_rainbow_has_all_colours() {
        let red = rainbow(0.0);
        let green = rainbow(120.0);
        let blue = rainbow(240.0);
        assert!(red.r > 0.9 && red.g < 0.3 && red.b < 0.3, "{red:?}");
        assert!(green.g > 0.9 && green.r < 0.3, "{green:?}");
        assert!(blue.b > 0.9 && blue.g < 0.3, "{blue:?}");
    }
}
