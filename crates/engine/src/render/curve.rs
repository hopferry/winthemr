//! Easing curves and a tiny tween. Everything takes and returns plain f32.
use std::time::{Duration, Instant};

pub type Curve = fn(f32) -> f32;

pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

pub fn ease_out(t: f32) -> f32 { 1.0 - (1.0 - t).powi(3) }
/// Goes a little past the end, then settles. Good for things that pop in.
pub fn back_out(t: f32) -> f32 {
    let (c1, u) = (1.70158, t - 1.0);
    1.0 + (c1 + 1.0) * u * u * u + c1 * u * u
}
/// One value moving from `from` to `to`.
#[derive(Debug, Clone, Copy)]
pub struct Tween { pub from: f32, pub to: f32, pub start: Instant, pub length: Duration, pub curve: Curve }

impl Tween {
    pub fn new(from: f32, to: f32, start: Instant, length: Duration, curve: Curve) -> Self { Self { from, to, start, length, curve } }
    pub fn value(&self, now: Instant) -> f32 {
        if self.done(now) { return self.to; }
        let t = now.saturating_duration_since(self.start).as_secs_f32() / self.length.as_secs_f32();
        lerp(self.from, self.to, (self.curve)(t))
    }
    pub fn done(&self, now: Instant) -> bool { now >= self.start + self.length }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_start_at_zero_and_end_at_one() {
        for c in [ease_out, back_out] as [Curve; 2] {
            assert!(c(0.0).abs() < 1e-4 && (c(1.0) - 1.0).abs() < 1e-4);
        }
    }
}
