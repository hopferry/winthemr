//! What there is to draw, with everything worked out.
use super::{ease::smooth, moves::sway, sparks::Spark, Stage, PAGE_SECONDS};
use crate::scene::Look;
use serde::Serialize;

/// One actor, ready to draw. The place is that of its middle; it is turned
/// around that point. All in stage units.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub uid: u32,
    /// Number of the actor in the scene.
    pub actor: usize,
    pub copy: u32,
    pub x: f32, pub y: f32,
    pub width: f32, pub height: f32,
    /// Degrees, clockwise.
    pub rotation: f32,
    pub opacity: f32,
    pub mirrored: bool,
    /// For sprites: the animation and its cell.
    pub animation: String,
    pub cell: Option<u32>,
    /// 0..1: how much of the hover effect shows. For the glow.
    pub hover: f32,
    pub bubble: Option<Bubble>,
}

/// Words above an actor. `x`, `y` is the tip of the bubble's tail.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Bubble { pub text: String, pub x: f32, pub y: f32, pub opacity: f32 }

impl Stage {
    /// Everything on the open page, back to front. During a page change also
    /// the page that leaves.
    pub fn views(&self) -> Vec<View> {
        let mut all: Vec<(f32, View)> = self.bodies.iter().filter_map(|b| {
            let a = &self.scene.actors[b.actor];
            let page = a.page.as_deref().filter(|p| !p.is_empty());
            let change = match (page, &self.page_change) {
                (None, _) => None,
                (Some(p), None) => if p == self.page { None } else { return None },
                (Some(p), Some(c)) => { let t = smooth(c.at / PAGE_SECONDS); if p == self.page { Some((t, true, c.forward)) } else if p == c.from { Some((t, false, c.forward)) } else { return None } }
            };
            if !b.is_shown() { return None; }
            let s = sway(b, a, self.level);
            let hover = a.hover.as_ref().map_or(1.0, |h| 1.0 + (h.scale - 1.0) * b.hover);
            let k = hover * s.scale * b.pop_scale();
            let flat = b.squash_now() * 0.14;
            let (w, h) = (b.width * k * (1.0 + flat), b.height * k * (1.0 - flat));
            let lean = s.lean + b.swing;
            let (sin, cos) = lean.to_radians().sin_cos();
            // Animals stand on their feet; buttons and pictures grow from the middle.
            let feet = b.y + if matches!(a.look, Look::Sprite { .. }) { 0.0 } else { (h - b.height) / 2.0 };
            let look = a.moves.iter().find_map(|m| match m { crate::scene::Move::Look { amount } => Some(*amount), _ => None });
            let (gx, gy, gturn) = match look { Some(0.0) => (0.0, 0.0, b.gaze.0), Some(_) => (b.gaze.0, b.gaze.1, 0.0), None => (0.0, 0.0, 0.0) };
            let lift = a.hover.as_ref().map_or(0.0, |h| h.lift * b.hover) + b.lift;
            let far = self.scene.parallax * a.depth;
            let mut v = View { uid: b.uid, actor: b.actor, copy: b.copy, x: b.x + s.x + gx - self.lean.0 * far + sin * h / 2.0, y: feet + s.y + gy - lift - self.lean.1 * far - cos * h / 2.0,
                width: w, height: h, rotation: b.rotation + s.turn + gturn + lean, opacity: (b.opacity * smooth(b.alpha)).clamp(0.0, 1.0), mirrored: a.flip != b.left,
                animation: b.animation().into(), cell: b.cell(&a.look), hover: b.hover, bubble: None };
            if let Some((t, arrives, forward)) = change { turn_page(&mut v, &self.scene.page_change, t, arrives, forward, (self.scene.width, self.scene.height)); }
            if let Some(s) = &b.speech {
                let opacity = (s.at / 0.18).min((s.seconds - s.at) / 0.18).clamp(0.0, 1.0) * v.opacity;
                v.bubble = Some(Bubble { text: s.text.clone(), x: v.x, y: v.y - v.height / 2.0, opacity });
            }
            // Something in the air still belongs to its place on the ground.
            let order = if b.is_in_hand() { f32::MAX } else { a.z.unwrap_or(match b.doing { super::body::Doing::Flying { ground, .. } => ground, _ => b.y }) };
            Some((order, v))
        }).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|v| v.1).collect()
    }
    pub fn sparks(&self) -> &[Spark] { &self.sparks }
}

fn turn_page(v: &mut View, how: &str, t: f32, arrives: bool, forward: bool, (w, h): (f32, f32)) {
    let side = if forward { 1.0 } else { -1.0 };
    let zoom = |v: &mut View, k: f32| {
        (v.x, v.y) = (w / 2.0 + (v.x - w / 2.0) * k, h / 2.0 + (v.y - h / 2.0) * k);
        (v.width, v.height) = (v.width * k, v.height * k);
    };
    match how {
        "none" => {}
        "slide" => v.x += w * side * if arrives { 1.0 - t } else { -t },
        "zoom" => { zoom(v, if arrives { 0.9 + 0.1 * t } else { 1.0 + 0.12 * t }); v.opacity *= if arrives { t } else { 1.0 - t }; }
        // The old page is gone before the new one is all there, which looks calmer.
        _ => v.opacity *= if arrives { (t * 1.6 - 0.6).max(0.0) } else { (1.0 - t * 1.6).max(0.0) },
    }
}
