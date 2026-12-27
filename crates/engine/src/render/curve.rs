//! Easing curves and a tiny tween. Everything takes and returns plain f32.
use std::time::{Duration, Instant};

pub type Curve = fn(f32) -> f32;

pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

pub fn linear(t: f32) -> f32 { t }
pub fn ease_out(t: f32) -> f32 { 1.0 - (1.0 - t).powi(3) }
pub fn ease_in(t: f32) -> f32 { t * t * t }
pub fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}
/// Goes a little past the end, then settles. Good for things that pop in.
pub fn back_out(t: f32) -> f32 {
    let (c1, u) = (1.70158, t - 1.0);
    1.0 + (c1 + 1.0) * u * u * u + c1 * u * u
}
/// A damped spring that ends at 1.
pub fn spring(t: f32) -> f32 {
    if t >= 1.0 { 1.0 } else { 1.0 - (-6.0 * t).exp() * (t * 12.0).cos() }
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
    /// Heads for a new target from wherever it is now.
    pub fn retarget(&mut self, to: f32, now: Instant) {
        if self.to != to { *self = Self { from: self.value(now), to, start: now, ..*self }; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_start_at_zero_and_end_at_one() {
        for c in [linear, ease_in, ease_out, ease_in_out, back_out, spring] as [Curve; 6] {
            assert!(c(0.0).abs() < 1e-4 && (c(1.0) - 1.0).abs() < 1e-4);
        }
    }
    #[test]
    fn retarget_continues_from_the_current_value() {
        let start = Instant::now();
        let mut t = Tween::new(0.0, 10.0, start, Duration::from_secs(1), linear);
        let half = start + Duration::from_millis(500);
        t.retarget(0.0, half);
        assert!((t.value(half) - 5.0).abs() < 0.01);
        assert_eq!(t.value(half + Duration::from_secs(1)), 0.0);
    }
}
