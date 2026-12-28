//! Bursts: hearts, confetti, dust... Small, short and never in the way.
use super::Dice;
use crate::model::Color;
use serde::Serialize;
use std::f32::consts::TAU;

/// More than this at once is noise, and work.
pub const LIMIT: usize = 400;
/// The styles a burst can have.
pub const STYLES: [&str; 8] = ["hearts", "stars", "confetti", "dust", "splash", "sparks", "notes", "leaves"];

#[derive(Debug, Clone, Serialize)]
pub struct Spark {
    pub style: &'static str,
    /// The middle.
    pub x: f32, pub y: f32,
    pub size: f32,
    /// Degrees.
    pub turn: f32,
    pub opacity: f32,
    pub color: Color,
    #[serde(skip)] motion: Motion,
}
#[derive(Debug, Clone, Default)]
struct Motion { vx: f32, vy: f32, fall: f32, drag: f32, sway: f32, spin: f32, grow: f32, age: f32, life: f32, phase: f32, size: f32 }

fn colors(style: &str) -> &'static [&'static str] {
    match style {
        "hearts" => &["#FF6B8B", "#FF8FA6", "#FFB3C1"],
        "stars" => &["#FFD75E", "#FFE9A3", "#FFFFFF"],
        "confetti" => &["$accent", "$accent2", "#FFD75E", "#FF6B8B", "#7BE0AD"],
        "dust" => &["#CDBFA6B0", "#E4D9C4B0"],
        "splash" => &["#9ADCF5", "#D3F2FC"],
        "sparks" => &["#FFE29A", "#FFB347"],
        "leaves" => &["#8DBF67", "#C9B458", "#6FA35A"],
        _ => &["$accent", "$accent2"],
    }
}

/// `size` is how large the thing is that bursts; the parts scale with it.
/// `x`, `y` is where it stands.
pub fn burst(out: &mut Vec<Spark>, random: &mut Dice, style: &str, wanted: &[Color], (x, y): (f32, f32), size: f32) {
    let style = STYLES.iter().copied().find(|s| *s == style).unwrap_or("stars");
    let s = size.clamp(24.0, 400.0);
    let count = match style { "hearts" => 7, "notes" => 5, "dust" => 9, "leaves" => 9, "splash" => 14, "sparks" => 16, "stars" => 12, _ => 26 };
    for i in 0..count {
        if out.len() >= LIMIT { return; }
        let around = (i as f32 + random.unit()) / count as f32 * TAU;
        let r = |random: &mut Dice, a: f32, b: f32| random.range(a, b) * s;
        let m = match style {
            "hearts" | "notes" => Motion { vx: r(random, -0.35, 0.35), vy: r(random, -1.1, -0.6), drag: 1.0, sway: r(random, 0.05, 0.12), life: random.range(0.9, 1.5), size: r(random, 0.12, 0.2), ..Default::default() },
            "stars" => Motion { vx: around.cos() * r(random, 1.0, 1.8), vy: around.sin() * r(random, 1.0, 1.8), drag: 3.5, spin: random.both() * 200.0, life: random.range(0.5, 0.9), size: r(random, 0.08, 0.16), ..Default::default() },
            "dust" => Motion { vx: r(random, -1.1, 1.1), vy: r(random, -0.3, -0.05), drag: 3.0, grow: 1.2, life: random.range(0.4, 0.8), size: r(random, 0.08, 0.16), ..Default::default() },
            "splash" => Motion { vx: r(random, -0.9, 0.9), vy: r(random, -2.4, -1.2), fall: s * 6.0, life: random.range(0.5, 0.8), size: r(random, 0.04, 0.09), ..Default::default() },
            "sparks" => Motion { vx: around.cos() * r(random, 1.5, 3.2), vy: around.sin() * r(random, 1.5, 3.2), fall: s * 1.5, drag: 3.0, life: random.range(0.25, 0.55), size: r(random, 0.05, 0.1), ..Default::default() },
            "leaves" => Motion { vx: r(random, -0.8, 0.8), vy: r(random, -0.8, -0.1), fall: s * 0.8, drag: 1.6, sway: r(random, 0.1, 0.25), spin: random.both() * 160.0, life: random.range(1.2, 2.0), size: r(random, 0.1, 0.17), ..Default::default() },
            _ => Motion { vx: r(random, -1.6, 1.6), vy: r(random, -3.2, -1.4), fall: s * 4.5, drag: 1.4, spin: random.both() * 500.0, life: random.range(1.1, 1.8), size: r(random, 0.06, 0.11), ..Default::default() },
        };
        let color = if wanted.is_empty() { let c = colors(style); c[i % c.len()].to_string() } else { wanted[i % wanted.len()].clone() };
        let low = matches!(style, "dust" | "splash");
        out.push(Spark { style, x: x + random.both() * s * 0.25, y: if low { y } else { y - s * random.range(0.3, 0.8) }, size: 0.0, turn: random.both() * 20.0, opacity: 1.0, color,
            motion: Motion { phase: random.unit() * TAU, ..m } });
    }
}

pub fn step(all: &mut Vec<Spark>, dt: f32) {
    all.retain_mut(|p| {
        let m = &mut p.motion;
        m.age += dt;
        let k = (-m.drag * dt).exp();
        m.vx *= k;
        m.vy = m.vy * k + m.fall * dt;
        p.x += (m.vx + (m.age * 5.0 + m.phase).cos() * m.sway * 5.0) * dt;
        p.y += m.vy * dt;
        p.turn += m.spin * dt;
        let t = m.age / m.life;
        // Appears quickly, fades away softly.
        p.size = m.size * (t * 8.0).min(1.0) * (1.0 + m.grow * t);
        p.opacity = ((1.0 - t) * 2.5).clamp(0.0, 1.0);
        t < 1.0
    });
}
