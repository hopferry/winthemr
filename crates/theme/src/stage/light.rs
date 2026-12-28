//! The colour of the light by time of day.
use crate::{color::Rgba, rules::minutes, scene::Light};

/// Red, green, blue and strength, 0..1 each. Blends from one entry to the next,
/// also past midnight. `now` is the minute of the day.
pub fn light_at(lights: &[Light], now: f32, color: impl Fn(&str) -> Rgba) -> Option<[f32; 4]> {
    const DAY: f32 = 1440.0;
    let mut all: Vec<(f32, &Light)> = lights.iter().take(48).filter_map(|l| Some((minutes(&l.at)? as f32, l))).collect();
    if all.is_empty() { return None; }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let next = all.iter().position(|l| l.0 > now).unwrap_or(0);
    let (from, to) = (all[(next + all.len() - 1) % all.len()], all[next]);
    let length = (to.0 - from.0).rem_euclid(DAY);
    let t = if length == 0.0 { 0.0 } else { (now - from.0).rem_euclid(DAY) / length };
    let (a, b) = (color(&from.1.color).to_f32(), color(&to.1.color).to_f32());
    // Mixed premultiplied, so a colourless entry does not tint the way there.
    let alpha = a[3] + (b[3] - a[3]) * t;
    let mix = |i: usize| if alpha <= 0.0 { 0.0 } else { (a[i] * a[3] * (1.0 - t) + b[i] * b[3] * t) / alpha };
    Some([mix(0), mix(1), mix(2), alpha])
}
