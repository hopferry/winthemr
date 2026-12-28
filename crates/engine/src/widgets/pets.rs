//! The little creatures, on a 100 x 100 stage with their feet at y = 92,
//! looking right. The studio draws the same ones.
use super::path;
use crate::render::{mix, ColorF, Painter, RectF, Shape};
use std::{collections::BTreeMap, time::Duration};
use windows::core::Interface;
use windows_numerics::Matrix3x2;
use winthemr_theme::{scene::Frames, Content, Layer};

const WHITE: ColorF = ColorF { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
const INK: ColorF = ColorF { r: 0.094, g: 0.086, b: 0.133, a: 1.0 };
const ORANGE: ColorF = ColorF { r: 1.0, g: 0.588, b: 0.157, a: 1.0 };

struct Stage<'a, 'b> { p: &'a Painter<'b>, blink: f32, gait: f32 }

impl Stage<'_, '_> {
    fn fill(&self, c: ColorF, d: &str) {
        if let Some(g) = path::build(self.p, d, true).and_then(|g| g.cast().ok()) { self.p.fill_color(&Shape::Path(g, RectF::default()), c); }
    }
    fn line(&self, c: ColorF, width: f32, d: &str) {
        if let (Some(g), Some(b)) = (path::build(self.p, d, false), self.p.solid(c)) { self.p.stroke_path(&g, &b, width); }
    }
    fn oval(&self, c: ColorF, x: f32, y: f32, rx: f32, ry: f32) { self.p.fill_color(&Shape::Ellipse(RectF::new(x - rx, y - ry, rx * 2.0, ry * 2.0)), c); }
    fn eye(&self, x: f32, y: f32, r: f32) {
        self.oval(INK, x, y, r, r * 1.25 * self.blink);
        if self.blink == 1.0 { self.oval(WHITE, x + r * 0.35, y - r * 0.5, r * 0.34, r * 0.34); }
    }
    fn legs(&self, c: ColorF, xs: [f32; 4], top: f32) {
        for (i, x) in xs.iter().enumerate() { self.p.line((*x, top), (x + self.gait * if i % 2 == 1 { 5.0 } else { -5.0 }, 88.0), c, 8.0); }
    }
}

/// What a painted animal does at a moment: its place 0..1 along the layer,
/// whether it looks left, and the animation with the time spent in it.
struct Doing { along: f32, left: bool, what: &'static str, since: f32 }

/// Walks across, rests for a while, walks back. The studio does the same.
fn doing(animations: &BTreeMap<String, Frames>, time: f32, hour: u32, room: f32) -> Doing {
    let has = |name: &str| animations.contains_key(name);
    if has("sleep") && !(6..23).contains(&hour) { return Doing { along: 0.0, left: false, what: "sleep", since: time }; }
    const PACE: f32 = 26.0;
    const REST: f32 = 34.0;
    let walk = if room > 1.0 && has("walk") { room / PACE } else { 0.0 };
    let t = time % ((walk + REST) * 2.0);
    let (back, t) = (t >= walk + REST, t % (walk + REST));
    let along = |k: f32| if back { 1.0 - k } else { k };
    if t < walk { return Doing { along: along(t / walk), left: back, what: "walk", since: t }; }
    let t = t - walk;
    // It looks around first, sits down, and gets up before leaving.
    let (what, since) = if has("sit") && t > 3.0 && t < REST - 2.0 { ("sit", t - 3.0) } else { ("idle", t) };
    Doing { along: if walk > 0.0 { along(1.0) } else { 0.0 }, left: back, what, since }
}

fn cell_size(area: RectF) -> f32 { area.h.min(area.w) }

pub fn sprite(p: &Painter, asset: &str, grid: (u32, u32), animations: &BTreeMap<String, Frames>, time: f32, hour: u32, area: RectF) {
    let size = cell_size(area);
    let room = area.w - size;
    let now = doing(animations, time, hour, room);
    let index = animations.get(now.what).or(animations.get("idle")).filter(|a| !a.frames.is_empty()).map_or(0, |a| {
        let n = (now.since * a.fps.max(0.1)) as usize;
        a.frames[if a.repeat { n % a.frames.len() } else { n.min(a.frames.len() - 1) }]
    });
    p.cell(asset, grid, index, RectF::new(area.x + room * now.along, area.bottom() - size, size, size), now.left);
}

/// How long the picture stays the same; `None` while it walks.
pub fn pause(l: &Layer, time: f32, hour: u32) -> Option<Duration> {
    let Content::Sprite { animations, speed, .. } = &l.content else { return None };
    let speed = speed.max(0.05);
    let area = RectF::new(l.x, l.y, l.width, l.height);
    let now = doing(animations, time * speed, hour, area.w - cell_size(area));
    if now.what == "walk" { return None; }
    let fps = animations.get(now.what).or(animations.get("idle")).map_or(1.0, |a| a.fps) * speed;
    Some(Duration::from_secs_f32(1.0 / fps.clamp(0.5, 15.0)))
}

/// `time` in seconds, already multiplied by the pet's speed.
pub fn draw(p: &Painter, kind: &str, time: f32, area: RectF) {
    let t = time;
    let size = area.h.min(area.w);
    let room = area.w - size;
    // Strolls to and fro, stopping for a look around now and then.
    let phase = (t * 0.12) % 2.0;
    let going = phase < 1.0;
    let step = if going { phase } else { 2.0 - phase };
    let walk = (step * 1.4 - 0.2).clamp(0.0, 1.0);
    let moving = walk > 0.0 && walk < 1.0 && room > 1.0;
    let (x, y) = (area.x + room * walk, area.y + area.h - size);
    let (main, second) = (p.theme.color("$accent"), p.theme.color("$accent2"));
    let k = size / 100.0;
    let place = Matrix3x2::translation(-50.0, 0.0) * Matrix3x2::scale(if going { k } else { -k }, k) * Matrix3x2::translation(x + size / 2.0, y);
    let blink = if crate::wallpaper::noise(t * 1.3, 3) > 0.82 { 0.12 } else { 1.0 };
    let gait = if moving { (t * 9.0).sin() } else { 0.0 };
    let (shade, light) = (mix(main, INK, 0.25), mix(main, WHITE, 0.55));
    p.with_transform(place, |p| {
        let s = Stage { p, blink, gait };
        match kind {
            "slime" => {
                let q = (t * if moving { 7.0 } else { 2.4 }).sin() * if moving { 7.0 } else { 2.5 };
                s.fill(ColorF { a: 0.92, ..main }, &format!("M{} 92C{} {} 26 {} 50 {}S{} {} {} 92Z", 14.0 - q, 8.0 - q, 58.0 + q, 34.0 + q * 1.4, 34.0 + q * 1.4, 92.0 + q, 58.0 + q, 86.0 + q));
                s.fill(light, &format!("M28 {}C30 {} 38 {} 46 {}C38 {} 34 {} 33 {}Z", 62.0 + q, 50.0 + q, 44.0 + q, 43.0 + q, 50.0 + q, 56.0 + q, 64.0 + q));
                s.eye(56.0, 66.0 + q, 4.0); s.eye(73.0, 66.0 + q, 4.0);
                s.line(INK, 2.4, &format!("M61 {}q4 4 8 0", 75.0 + q));
            }
            "ghost" => {
                let (f, w) = ((t * 2.0).sin() * 4.0 - 4.0, (t * 3.0).sin() * 3.0);
                s.fill(ColorF { a: 0.94, ..mix(main, WHITE, 0.8) }, &format!("M22 {0}V{1}C22 {2} 78 {2} 78 {1}V{0}q-7 {3} -14 0q-7 {4} -14 0q-7 {3} -14 0q-7 {4} -14 0Z", 90.0 + f, 50.0 + f, 16.0 + f, -9.0 + w, 9.0 - w));
                s.eye(50.0, 48.0 + f, 4.4); s.eye(68.0, 48.0 + f, 4.4);
                s.oval(second, 43.0, 58.0 + f, 4.0, 2.4); s.oval(second, 73.0, 58.0 + f, 4.0, 2.4); s.oval(INK, 59.0, 60.0 + f, 3.0, 3.6);
            }
            "duck" => {
                let b = -gait.abs() * 3.0;
                s.line(ORANGE, 4.0, &format!("M44 80L{} 90h6", 44.0 + gait * 5.0));
                s.line(ORANGE, 4.0, &format!("M58 80L{} 90h6", 58.0 - gait * 5.0));
                s.fill(main, &format!("M14 {0}C24 {1} 34 {2} 44 {2}H60C82 {2} 84 84 54 84C30 84 16 76 14 {0}Z", 52.0 + b, 60.0 + b, 54.0 + b));
                s.oval(main, 66.0, 38.0 + b, 17.0, 17.0);
                s.fill(ORANGE, &format!("M80 {}q16 2 14 8q-8 4 -16 0Z", 34.0 + b));
                s.fill(shade, &format!("M32 {}q16 -6 26 2q-6 12 -18 10q-8 -2 -8 -12Z", 62.0 + b));
                s.eye(71.0, 33.0 + b, 3.2);
            }
            "fox" => {
                let (w, b) = ((t * if moving { 8.0 } else { 3.0 }).sin() * 6.0, -gait.abs() * 2.0);
                s.fill(main, &format!("M26 {}C4 {} 0 {} 8 {}C20 {} 32 50 34 60Z", 66.0 + b, 66.0 + w, 44.0 + w, 32.0 + w, 42.0 + w));
                s.fill(WHITE, &format!("M8 {}C4 {} 6 {} 10 {}L18 {}Z", 32.0 + w, 40.0 + w, 48.0 + w, 52.0 + w, 42.0 + w));
                s.legs(shade, [34.0, 42.0, 58.0, 66.0], 74.0);
                s.fill(main, &format!("M26 {0}C26 {1} 40 {1} 58 {1}H72V80H34C28 80 26 76 26 {0}Z", 70.0 + b, 54.0 + b));
                s.fill(main, &format!("M54 {0}L62 {1}H76L86 {2}L86 {3}C86 {4} 78 {5} 71 {5}S54 {4} 54 {3}Z", 24.0 + b, 32.0 + b, 22.0 + b, 44.0 + b, 56.0 + b, 62.0 + b));
                s.fill(WHITE, &format!("M54 {0}C60 {0} 66 {1} 71 {2}C76 {1} 82 {0} 86 {0}C85 {2} 78 {3} 71 {3}S55 {2} 54 {0}Z", 46.0 + b, 50.0 + b, 56.0 + b, 62.0 + b));
                s.eye(63.0, 44.0 + b, 2.8); s.eye(78.0, 44.0 + b, 2.8); s.oval(INK, 71.0, 55.0 + b, 3.0, 2.2);
            }
            _ => {
                let (w, b) = ((t * 2.4).sin() * 8.0, -gait.abs() * 2.0);
                s.line(main, 7.0, &format!("M28 {}C12 {} 16 {} {} {}", 66.0 + b, 62.0 + b, 46.0 + w, 8.0 + w * 0.4, 36.0 + w * 0.5));
                s.legs(shade, [33.0, 41.0, 57.0, 65.0], 74.0);
                s.fill(main, &format!("M24 {0}C24 {1} 40 {2} 56 {2}H70V80H34C27 80 24 78 24 {0}Z", 72.0 + b, 54.0 + b, 52.0 + b));
                s.fill(main, &format!("M52 {0}L61 {1}H76L85 {0}V{2}C85 {3} 52 {3} 52 {2}Z", 24.0 + b, 31.0 + b, 46.0 + b, 64.0 + b));
                s.fill(second, &format!("M55 {0}l5 5l-4 4Z M82 {0}l-5 5l4 4Z", 29.0 + b));
                s.eye(62.0, 44.0 + b, 3.2); s.eye(76.0, 44.0 + b, 3.2);
                s.fill(second, &format!("M67 {}h4l-2 3Z", 50.0 + b));
                s.line(INK, 1.6, &format!("M65 {}q2 2 4 0q2 2 4 0", 55.0 + b));
                s.line(light, 1.0, &format!("M52 {0}h-8M52 {1}l-7 3M85 {0}h7", 50.0 + b, 53.0 + b));
                s.line(shade, 3.0, &format!("M38 {}v6M46 {}v6", 54.0 + b, 53.0 + b));
            }
        }
    });
}
