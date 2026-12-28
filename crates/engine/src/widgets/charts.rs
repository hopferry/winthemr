//! Gauges, graphs, clocks, the music visualiser and the calendar.
use crate::render::{with_alpha, ColorF, Painter, RectF, Shape};
use std::{collections::VecDeque, f32::consts::{PI, TAU}};
use windows::Win32::Graphics::Direct2D::{Common::*, ID2D1Brush, ID2D1PathGeometry};
use windows_numerics::Vector2;
use windows::core::Interface;
use winthemr_theme::{binding::DateTime, Color, Fill, TextStyle};

fn ink(p: &Painter, fill: &Fill, area: RectF) -> Option<ID2D1Brush> { p.brush(fill, area) }

/// `level` is 0..1.
pub fn gauge(p: &Painter, area: RectF, level: f32, style: &str, fill: &Fill, track: Option<&Color>, thickness: f32) {
    let track = track.map_or_else(|| p.faded("$muted", 0.22), |c| p.theme.color(c));
    let Some(fill) = ink(p, fill, area) else { return };
    match style {
        "bar" => {
            let shape = Shape::Round(area, area.h / 2.0);
            p.fill_color(&shape, track);
            if level > 0.0 { p.with_clip(&shape, |p| p.fill_brush(&Shape::Round(RectF { w: (area.w * level).max(area.h), ..area }, area.h / 2.0), &fill)); }
        }
        "segments" => {
            let n = (area.w / (thickness * 1.6).max(6.0)).round().max(4.0);
            let gap = (thickness * 0.35).max(2.0);
            let w = (area.w - gap * (n - 1.0)) / n;
            for i in 0..n as i32 {
                let shape = Shape::Round(RectF::new(area.x + i as f32 * (w + gap), area.y, w, area.h), w.min(area.h) * 0.3);
                if (i as f32 + 0.5) / n <= level { p.fill_brush(&shape, &fill); } else { p.fill_color(&shape, track); }
            }
        }
        _ => {
            let radius = (area.w.min(area.h) / 2.0 - thickness / 2.0).max(1.0);
            let (from, sweep) = if style == "arc" { (225.0, 270.0) } else { (0.0, 360.0) };
            if let (Some(whole), Some(track)) = (p.arc(area.center(), radius, from, sweep), p.solid(track)) { p.stroke_path(&whole, &track, thickness); }
            if level > 0.0 { if let Some(part) = p.arc(area.center(), radius, from, sweep * level) { p.stroke_path(&part, &fill, thickness); } }
        }
    }
}

/// Points are 0..1, newest last. A young graph grows in from the right.
pub fn graph(p: &Painter, area: RectF, points: &VecDeque<f32>, samples: usize, style: &str, fill: &Fill) {
    let Some(fill) = ink(p, fill, area) else { return };
    let missing = samples.saturating_sub(points.len());
    if style == "bars" {
        let step = area.w / samples as f32;
        for (i, v) in points.iter().enumerate() {
            let h = (area.h * v).max(1.0);
            p.fill_brush(&Shape::Round(RectF::new(area.x + (missing + i) as f32 * step, area.bottom() - h, (step * 0.72).max(1.0), h), step * 0.3), &fill);
        }
        return;
    }
    if points.len() < 2 { return; }
    let at = |i: usize| (area.x + area.w * (missing + i) as f32 / (samples - 1) as f32, area.y + 2.0 + (area.h - 4.0) * (1.0 - points[i]));
    if style == "area" {
        if let Some(shape) = curve(p, points.len(), &at, Some(area.bottom())).and_then(|c| c.cast().ok()) {
            p.with_opacity(0.35, |p| p.fill_brush(&Shape::Path(shape, area), &fill));
        }
    }
    if let Some(line) = curve(p, points.len(), &at, None) { p.stroke_path(&line, &fill, 2.0); }
}

/// A soft line through the points, closed down to `floor` for an area.
fn curve(p: &Painter, n: usize, at: &dyn Fn(usize) -> (f32, f32), floor: Option<f32>) -> Option<ID2D1PathGeometry> {
    let v = |x: f32, y: f32| Vector2 { x, y };
    p.path(|s| unsafe {
        let first = at(0);
        s.BeginFigure(v(first.0, floor.unwrap_or(first.1)), if floor.is_some() { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
        if floor.is_some() { s.AddLine(v(first.0, first.1)); }
        for i in 1..n {
            let (a, b) = (at(i - 1), at(i));
            let mid = (a.0 + b.0) / 2.0;
            s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(mid, a.1), point2: v(mid, b.1), point3: v(b.0, b.1) });
        }
        if let Some(y) = floor { s.AddLine(v(at(n - 1).0, y)); }
        s.EndFigure(if floor.is_some() { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
    })
}

pub fn clock(p: &Painter, area: RectF, (hour, minute, second): (u32, u32, u32), face: &Fill, hands: Option<&Color>, seconds: Option<&Color>, ticks: bool) {
    let r = area.w.min(area.h) / 2.0;
    let (cx, cy) = area.center();
    p.fill(&Shape::Ellipse(RectF::new(cx - r, cy - r, r * 2.0, r * 2.0)), face);
    let hands = p.theme.color_or(hands, "$text");
    let ray = |turn: f32, from: f32, to: f32, width: f32, color: ColorF| {
        let (s, c) = (turn * TAU).sin_cos();
        p.line((cx + s * r * from, cy - c * r * from), (cx + s * r * to, cy - c * r * to), color, r * width);
    };
    if ticks {
        for i in 0..12 {
            let big = i % 3 == 0;
            ray(i as f32 / 12.0, if big { 0.8 } else { 0.86 }, 0.91, if big { 0.03 } else { 0.018 }, with_alpha(hands, if big { 0.9 } else { 0.45 }));
        }
    }
    let (h, m, s) = (hour as f32, minute as f32, second as f32);
    ray(((h % 12.0) + m / 60.0) / 12.0, -0.08, 0.5, 0.065, hands);
    ray((m + s / 60.0) / 60.0, -0.08, 0.74, 0.045, hands);
    let accent = p.theme.color_or(seconds, "$accent");
    ray(s / 60.0, -0.16, 0.82, 0.018, accent);
    let dot = r * 0.045;
    p.fill_color(&Shape::Ellipse(RectF::new(cx - dot, cy - dot, dot * 2.0, dot * 2.0)), accent);
}

pub fn visualizer(p: &Painter, area: RectF, heard: Option<&[f32; crate::sources::audio::BANDS]>, time: f32, style: &str, bars: u32, fill: &Fill) {
    let Some(fill) = ink(p, fill, area) else { return };
    let n = bars.clamp(3, 128) as usize;
    let level = |i: usize| {
        let Some(bands) = heard else { return 0.0 };
        // Between two bands when there are more bars than bands.
        let at = i as f32 / (n - 1) as f32 * (bands.len() - 1) as f32;
        let k = at as usize;
        bands[k] + (bands[(k + 1).min(bands.len() - 1)] - bands[k]) * at.fract()
    };
    match style {
        "wave" => {
            let points: Vec<_> = (0..=n).map(|i| {
                let edge = (i as f32 / n as f32 * PI).sin();
                (area.x + area.w * i as f32 / n as f32, area.y + area.h / 2.0 + (i as f32 * 0.9 + time * 5.0).sin() * level(i.min(n - 1)) * area.h * 0.45 * edge)
            }).collect();
            if let Some(line) = p.polyline(&points, false) { p.stroke_path(&line, &fill, 3.0); }
        }
        "ring" => {
            let r = area.w.min(area.h) / 2.0;
            let (cx, cy) = area.center();
            let width = (TAU * r * 0.62 / n as f32 * 0.55).max(1.5);
            for i in 0..n {
                let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
                let far = r * (0.62 + 0.38 * level(if i < n / 2 { i * 2 } else { ((n - i) * 2 - 1).min(n - 1) }));
                p.line_brush((cx + s * r * 0.6, cy - c * r * 0.6), (cx + s * far, cy - c * far), &fill, width);
            }
        }
        _ => {
            let step = area.w / n as f32;
            let w = (step * 0.62).max(1.0);
            for i in 0..n {
                let h = (area.h * level(i)).max(w);
                let x = area.x + i as f32 * step + (step - w) / 2.0;
                if style == "dots" {
                    let mut y = area.bottom() - w;
                    while y >= area.bottom() - h - 0.01 { p.fill_brush(&Shape::Ellipse(RectF::new(x, y, w, w)), &fill); y -= w * 1.5; }
                } else { p.fill_brush(&Shape::Round(RectF::new(x, area.bottom() - h, w, h), w / 2.0), &fill); }
            }
        }
    }
}

pub fn calendar(p: &Painter, area: RectF, (year, month, day): (i32, u32, u32), style: &TextStyle, today: Option<&Color>, mark: Option<&str>) {
    let first = DateTime { year, month, day: 1, hour: 0, minute: 0, second: 0, offset: 0 }.weekday();
    let days = DateTime::days_in_month(year, month);
    let rows = (first + days as usize).div_ceil(7);
    let (cw, ch) = (area.w / 7.0, area.h / (rows + 1) as f32);
    let style = TextStyle { align: "center".into(), valign: "middle".into(), ..style.clone() };
    let cell = |column: usize, row: usize| RectF::new(area.x + cw * column as f32, area.y + ch * row as f32, cw, ch);
    p.with_opacity(0.55, |p| for (i, name) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() { p.text(name, cell(i, 0), &style); });
    for d in 1..=days {
        let at = first + d as usize - 1;
        let r = cell(at % 7, at / 7 + 1);
        if d != day { p.text(&d.to_string(), r, &style); continue; }
        let color = today.map_or("$accent", |c| c.as_str());
        if let Some(mark) = mark {
            // A ring drawn by hand is a little larger than its cell.
            let size = cw.min(ch) * 1.35;
            let (cx, cy) = r.center();
            p.image(mark, RectF::new(cx - size / 2.0, cy - size / 2.0, size, size), winthemr_theme::Fit::Contain, 0.0, None);
            p.text(&d.to_string(), r, &style);
            continue;
        }
        let size = cw.min(ch) * 0.92;
        let (cx, cy) = r.center();
        p.fill_color(&Shape::Ellipse(RectF::new(cx - size / 2.0, cy - size / 2.0, size, size)), p.theme.color(color));
        // The number on the coloured dot must stay readable in every theme.
        let back = p.theme.rgba(color);
        let white = winthemr_theme::Rgba { r: 255, g: 255, b: 255, a: 255 };
        let ink = if back.contrast(white) >= 3.0 { "#FFFFFF" } else { "#101214" };
        p.text(&d.to_string(), r, &TextStyle { fill: Fill::Solid { color: ink.into() }, ..style.clone() });
    }
}
