//! The maths of mouse effects. Every particle's place is a function of its
//! age, so nothing is stored between frames and a slow frame changes nothing.

/// More than this never looks better, only busier.
const MAX: usize = 220;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Dot,
    Star,
    Bubble,
    Flake,
    Heart,
    /// A flat ring that grows.
    Ring,
    /// A soft filled disc that grows under the ring.
    Ripple,
    Confetti,
    /// A short line pointing where it flies.
    Streak,
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub look: Look,
    /// Which of the theme's colours, and a random 0..1 for variety.
    pub color: usize,
    pub seed: f32,
    from: (f32, f32),
    speed: (f32, f32),
    gravity: f32,
    sway: f32,
    size: f32,
    born: f32,
    life: f32,
}

/// What to draw right now.
#[derive(Debug, Clone, Copy)]
pub struct Shown {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub alpha: f32,
    pub degrees: f32,
}

impl Particle {
    /// Dots come from trails and from bursts; only bursts fly.
    pub fn is_burst(&self) -> bool {
        self.look == Look::Dot && self.speed != (0.0, 0.0)
    }

    pub fn at(&self, now: f32) -> Option<Shown> {
        let age = now - self.born;
        let t = age / self.life;
        if !(0.0..1.0).contains(&t) {
            return None;
        }
        // Air slows things down: fast start, soft end.
        let glide = (1.0 - (-3.0 * t).exp()) / 3.0 * self.life;
        let x = self.from.0 + self.speed.0 * glide + self.sway * (age * 5.0 + self.seed * 6.28).sin();
        let y = self.from.1 + self.speed.1 * glide + 0.5 * self.gravity * age * age;
        let out = 1.0 - t;
        let (size, alpha, degrees) = match self.look {
            Look::Ring | Look::Ripple => (self.size * (1.0 - out.powi(3)), out * out, 0.0),
            Look::Star => (self.size * (t * 3.14).sin() * (0.7 + 0.3 * (age * 18.0 + self.seed * 9.0).sin()), out.min(0.5) * 2.0, self.seed * 90.0 + age * 60.0),
            Look::Bubble => (self.size * (0.6 + 0.4 * (t * 4.0).min(1.0)) * if t > 0.9 { 1.0 + (t - 0.9) * 5.0 } else { 1.0 }, if t > 0.9 { (1.0 - t) * 10.0 } else { 1.0 }, 0.0),
            Look::Heart => (self.size * (t * 6.0).min(1.0), out.min(0.4) * 2.5, 14.0 * (age * 4.0 + self.seed * 6.0).sin()),
            Look::Confetti => (self.size, out.min(0.3) / 0.3, self.seed * 360.0 + age * (400.0 + self.seed * 500.0)),
            Look::Streak => {
                let vy = self.speed.1 * (-3.0 * t).exp() + self.gravity * age;
                (self.size * out, 1.0, vy.atan2(self.speed.0 * (-3.0 * t).exp()).to_degrees())
            }
            Look::Flake => (self.size, out.min(0.3) / 0.3, age * 40.0 * (self.seed - 0.5)),
            Look::Dot => (self.size * out, 1.0, 0.0),
        };
        Some(Shown { x, y, size, alpha, degrees })
    }
}

/// Everything on screen: the path the pointer took, and loose particles.
#[derive(Default)]
pub struct Scene {
    /// Newest last: x, y, time.
    pub path: Vec<(f32, f32, f32)>,
    pub particles: Vec<Particle>,
    carry: f32,
    random: u32,
}

/// What a trail style leaves behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrailKind {
    Line,
    Comet,
    Rainbow,
    Loose(Look),
}

impl TrailKind {
    pub fn parse(style: &str) -> Self {
        match style {
            "line" => Self::Line,
            "rainbow" => Self::Rainbow,
            "dots" => Self::Loose(Look::Dot),
            "sparkle" => Self::Loose(Look::Star),
            "bubbles" => Self::Loose(Look::Bubble),
            "snow" => Self::Loose(Look::Flake),
            "hearts" => Self::Loose(Look::Heart),
            _ => Self::Comet,
        }
    }
}

impl Scene {
    fn random(&mut self) -> f32 {
        // xorshift: decoration does not need better.
        let mut x = self.random.max(1).wrapping_mul(0x9E37_79B9) | 1;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.random = x;
        (x >> 8) as f32 / (1 << 24) as f32
    }

    /// The pointer is now at `x`, `y`. `length` is how long the trail lasts.
    pub fn moved(&mut self, kind: TrailKind, x: f32, y: f32, now: f32, size: f32, length: f32) {
        let last = self.path.last().copied();
        let Some((lx, ly, _)) = last.filter(|l| (l.0, l.1) != (x, y)) else {
            if last.is_none() {
                self.path.push((x, y, now));
            }
            return;
        };
        let distance = (x - lx).hypot(y - ly);
        // A jump (touch, another monitor) is not a stroke.
        if distance > 900.0 {
            self.path.clear();
            self.path.push((x, y, now));
            return;
        }
        self.path.push((x, y, now));
        let TrailKind::Loose(look) = kind else { return };
        let step = match look {
            Look::Dot => size * 1.8,
            Look::Star => size * 2.2,
            _ => size * 4.5,
        }
        .max(4.0);
        self.carry += distance;
        while self.carry >= step {
            self.carry -= step;
            let back = self.carry / distance;
            let at = (x + (lx - x) * back, y + (ly - y) * back);
            self.leave(look, at, now, size, length);
        }
    }

    fn leave(&mut self, look: Look, at: (f32, f32), now: f32, size: f32, length: f32) {
        let (a, b, c) = (self.random(), self.random(), self.random());
        let mut p = Particle { look, color: self.random as usize >> 4, seed: a, from: at, speed: (0.0, 0.0), gravity: 0.0, sway: 0.0, size, born: now, life: length };
        match look {
            Look::Star => {
                p.from = (at.0 + (a - 0.5) * size * 3.0, at.1 + (b - 0.5) * size * 3.0);
                p.speed = ((b - 0.5) * 30.0, (c - 0.5) * 30.0);
                (p.gravity, p.size, p.life) = (40.0, size * (0.8 + c * 1.2), length * (0.8 + b));
            }
            Look::Bubble => {
                p.speed = ((b - 0.5) * 30.0, -40.0 - c * 50.0);
                (p.sway, p.size, p.life) = (3.0, size * (0.7 + c * 1.3), length * (1.5 + b * 1.5));
            }
            Look::Flake => {
                p.from.0 += (b - 0.5) * size * 3.0;
                p.speed = ((c - 0.5) * 20.0, 30.0 + b * 30.0);
                (p.sway, p.size, p.life) = (5.0, size * (0.7 + c * 0.9), length * (2.0 + b * 2.0));
            }
            Look::Heart => {
                p.speed = ((b - 0.5) * 50.0, -50.0 - c * 50.0);
                (p.sway, p.size, p.life) = (2.0, size * (1.2 + c), length * (1.5 + b));
            }
            _ => {}
        }
        self.add(p);
    }

    /// A mouse button went down.
    pub fn clicked(&mut self, style: &str, x: f32, y: f32, now: f32, size: f32) {
        let base = Particle { look: Look::Ring, color: 0, seed: 0.0, from: (x, y), speed: (0.0, 0.0), gravity: 0.0, sway: 0.0, size, born: now, life: 0.55 };
        match style {
            "ring" => self.add(Particle { life: 0.4, ..base }),
            "burst" => self.spray(base, Look::Dot, 14, size * 5.0, 0.0, size * 0.11, 0.5),
            "confetti" => self.spray(base, Look::Confetti, 26, size * 7.0, 620.0, size * 0.16, 1.1),
            "spark" => self.spray(base, Look::Streak, 18, size * 7.0, 500.0, size * 0.32, 0.55),
            _ => {
                self.add(Particle { look: Look::Ripple, ..base });
                self.add(base);
                self.add(Particle { born: now + 0.09, size: size * 0.65, color: 1, ..base });
            }
        }
    }

    fn spray(&mut self, base: Particle, look: Look, count: usize, speed: f32, gravity: f32, size: f32, life: f32) {
        for i in 0..count {
            let (a, b, c) = (self.random(), self.random(), self.random());
            let angle = (i as f32 + a * 0.8) / count as f32 * std::f32::consts::TAU;
            let speed = speed * (0.55 + 0.45 * b);
            // Things that fall look better when they are thrown up first.
            let lift = if gravity > 0.0 { speed * 0.45 } else { 0.0 };
            self.add(Particle { look, color: i, seed: a, speed: (angle.cos() * speed, angle.sin() * speed - lift), gravity, size: size * (0.7 + 0.6 * c), life: life * (0.7 + 0.3 * b), ..base });
        }
    }

    fn add(&mut self, p: Particle) {
        if self.particles.len() < MAX {
            self.particles.push(p);
        }
    }

    /// Forgets what has faded. Returns false when nothing is left to draw.
    pub fn tidy(&mut self, now: f32, length: f32) -> bool {
        self.path.retain(|p| now - p.2 < length);
        self.particles.retain(|p| now - p.born < p.life);
        !self.path.is_empty() || !self.particles.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fades_away() {
        for style in ["line", "dots", "sparkle", "comet", "rainbow", "bubbles", "snow", "hearts"] {
            let mut scene = Scene::default();
            let kind = TrailKind::parse(style);
            for i in 0..60 {
                scene.moved(kind, i as f32 * 12.0, 100.0, i as f32 / 60.0, 6.0, 0.4);
            }
            assert!(scene.tidy(1.0, 0.4), "{style} shows something");
            assert_eq!(scene.particles.is_empty(), !matches!(kind, TrailKind::Loose(_)), "{style}");
            assert!(!scene.tidy(5.0, 0.4), "{style} ends");
        }
        for style in ["ripple", "burst", "ring", "confetti", "spark"] {
            let mut scene = Scene::default();
            scene.clicked(style, 50.0, 50.0, 0.0, 48.0);
            assert!(scene.particles.iter().any(|p| p.at(0.1).is_some()), "{style}");
            assert!(!scene.tidy(3.0, 0.4), "{style} ends");
        }
    }

    #[test]
    fn stays_small_however_wild_the_mouse() {
        let mut scene = Scene::default();
        for i in 0..5000 {
            scene.moved(TrailKind::Loose(Look::Star), (i % 2) as f32 * 800.0, 0.0, 0.0, 4.0, 1.0);
            scene.clicked("confetti", 0.0, 0.0, 0.0, 48.0);
        }
        assert!(scene.particles.len() <= MAX);
    }

    #[test]
    fn a_jump_is_not_a_stroke() {
        let mut scene = Scene::default();
        scene.moved(TrailKind::Line, 0.0, 0.0, 0.0, 6.0, 0.4);
        scene.moved(TrailKind::Line, 2000.0, 0.0, 0.01, 6.0, 0.4);
        assert_eq!(scene.path.len(), 1);
    }
}
