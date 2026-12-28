//! The curves movements follow. All start at 0 and end at 1.
use std::f32::consts::{PI, TAU};

/// linear | smooth | bounce | spring. Anything else is smooth.
pub fn ease(kind: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match kind {
        "linear" => t,
        "bounce" => bounce(t),
        "spring" => if t >= 1.0 { 1.0 } else { 1.0 - (-6.0 * t).exp() * (t * TAU * 1.75).cos() * (1.0 - t) },
        _ => smooth(t),
    }
}

/// Starts and ends softly.
pub fn smooth(t: f32) -> f32 { if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 } }

/// Falls to the end and bounces three times, lower each time.
fn bounce(t: f32) -> f32 {
    const N: f32 = 7.5625;
    const D: f32 = 2.75;
    let part = |t: f32, add: f32| N * t * t + add;
    if t < 1.0 / D { part(t, 0.0) } else if t < 2.0 / D { part(t - 1.5 / D, 0.75) }
    else if t < 2.5 / D { part(t - 2.25 / D, 0.9375) } else { part(t - 2.625 / D, 0.984_375) }
}

/// Pops a little too large, then settles.
pub fn pop(t: f32) -> f32 { let u = t.clamp(0.0, 1.0) - 1.0; 1.0 + 2.7 * u * u * u + 1.7 * u * u }

/// Up and down again: 0 at both ends, 1 in the middle.
pub fn hill(t: f32) -> f32 { (t.clamp(0.0, 1.0) * PI).sin() }

/// How much of the way to a target is covered in `dt` when `time` is about how
/// long it should feel. The same at every frame rate.
pub fn follow(dt: f32, time: f32) -> f32 { 1.0 - (-dt / time).exp() }
