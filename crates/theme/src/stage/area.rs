//! Zones: named areas with straight edges.
use super::Dice;
use crate::scene::Zone;

#[derive(Debug, Clone)]
pub struct Area { pub id: String, points: Vec<(f32, f32)>, pub min: (f32, f32), pub max: (f32, f32) }

impl Area {
    pub fn new(zone: &Zone) -> Self {
        let points: Vec<(f32, f32)> = zone.points.iter().take(64).filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| (p[0], p[1])).collect();
        Self::from_points(zone.id.clone(), points)
    }
    pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Self { Self::from_points(String::new(), vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]) }
    fn from_points(id: String, points: Vec<(f32, f32)>) -> Self {
        let edge = |pick: fn(&(f32, f32)) -> f32, best: fn(f32, f32) -> f32| points.iter().map(pick).reduce(best).unwrap_or(0.0);
        let (min, max) = ((edge(|p| p.0, f32::min), edge(|p| p.1, f32::min)), (edge(|p| p.0, f32::max), edge(|p| p.1, f32::max)));
        Self { id, points, min, max }
    }
    /// Fewer than three corners enclose nothing.
    pub fn is_real(&self) -> bool { self.points.len() >= 3 && self.max.0 > self.min.0 && self.max.1 > self.min.1 }

    fn edges(&self) -> impl Iterator<Item = ((f32, f32), (f32, f32))> + '_ {
        (0..self.points.len()).map(|i| (self.points[i], self.points[(i + 1) % self.points.len()]))
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.edges().filter(|(a, b)| (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0).count() % 2 == 1
    }
    /// The first edge straight below a point: where something falling lands.
    pub fn below(&self, x: f32, y: f32) -> Option<f32> {
        self.edges().filter(|(a, b)| (a.0 > x) != (b.0 > x)).map(|(a, b)| a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)).filter(|e| *e >= y).reduce(f32::min)
    }
    /// The closest point inside.
    pub fn nearest(&self, x: f32, y: f32) -> (f32, f32) {
        if self.contains(x, y) || self.points.is_empty() { return (x, y); }
        let mut best = (f32::MAX, (x, y));
        for (a, b) in self.edges() {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            let p = (a.0 + dx * t, a.1 + dy * t);
            let far = (p.0 - x).hypot(p.1 - y);
            if far < best.0 { best = (far, p); }
        }
        // A hair further in, so that it counts as inside.
        let (cx, cy) = ((self.min.0 + self.max.0) / 2.0, (self.min.1 + self.max.1) / 2.0);
        let (px, py) = best.1;
        let d = (cx - px).hypot(cy - py).max(1.0);
        (px + (cx - px) / d, py + (cy - py) / d)
    }
    pub fn any_point(&self, random: &mut Dice) -> (f32, f32) {
        for _ in 0..24 {
            let p = (random.range(self.min.0, self.max.0), random.range(self.min.1, self.max.1));
            if self.contains(p.0, p.1) { return p; }
        }
        self.nearest((self.min.0 + self.max.0) / 2.0, (self.min.1 + self.max.1) / 2.0)
    }
    /// The straight way between two points stays inside.
    pub fn is_clear(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        (1..=8).all(|i| { let t = i as f32 / 8.0; self.contains(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) })
    }
}
