//! One thing on the stage and what it is doing.
use super::{ease::follow, Dice, STEP};
use crate::scene::{Actor, Frames, Look};
use std::collections::BTreeMap;

/// Copies a rule added; they are not remembered.
pub const SPAWNED: u32 = u32::MAX;
const POP: f32 = 0.35;
const LEAVE: f32 = 0.22;
const FADE: f32 = 0.25;
/// How long the squash after a landing lasts.
const SQUASH: f32 = 0.28;

/// Who decides where it goes.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Doing {
    /// Its own moves.
    Free,
    /// In the hand: how far its feet are from the pointer.
    Held { dx: f32, dy: f32 },
    /// Falling, until it is on `ground`.
    Flying { vx: f32, vy: f32, ground: f32, hit: bool },
    /// Gliding to a stop after a throw.
    Sliding { vx: f32, vy: f32 },
    /// On its way to one place. `back` = it was put down where it may not be.
    Going { from: (f32, f32), to: (f32, f32), at: f32, seconds: f32, ease: String, back: bool },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Mood { Land, Happy }

#[derive(Debug, Clone)]
pub(super) struct Tween { pub property: String, pub from: f32, pub to: f32, pub at: f32, pub seconds: f32, pub ease: String }
#[derive(Debug, Clone)]
pub(super) struct Speech { pub text: String, pub at: f32, pub seconds: f32 }

#[derive(Debug, Clone, Default)]
pub(super) struct Clip { pub name: String, pub at: f32 }

#[derive(Debug, Clone)]
pub struct Body {
    pub uid: u32,
    /// Number of the actor in the scene.
    pub actor: usize,
    pub copy: u32,
    /// Where it stands: the middle of its bottom edge.
    pub x: f32,
    pub y: f32,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) rotation: f32,
    pub(super) opacity: f32,
    pub(super) doing: Doing,
    /// Its own walking speed, which eases in and out.
    pub(super) vx: f32,
    pub(super) vy: f32,
    /// How fast it really moved in the last step, and how fast it would like to.
    pub(super) pace: f32,
    pub(super) gait: f32,
    pub(super) left: bool,
    /// Pause before the next stroll.
    pub(super) rest: f32,
    pub(super) goal: Option<(f32, f32)>,
    pub(super) corner: usize,
    pub(super) backwards: bool,
    pub(super) scared: bool,
    pub(super) following: bool,
    /// Where it was picked up.
    pub(super) home: (f32, f32),
    pub(super) tweens: Vec<Tween>,
    pub(super) speech: Option<Speech>,
    pub(super) hovered: bool,
    pub(super) hover: f32,
    pub(super) clip: Clip,
    /// The automatic animation `clip` came from.
    pub(super) automatic: String,
    /// A rule plays this one.
    pub(super) forced: bool,
    pub(super) mood: Option<(Mood, f32)>,
    /// Seconds since anybody cared about it, and how long it has slept.
    pub(super) alone: f32,
    pub(super) asleep: Option<f32>,
    pub(super) patience: f32,
    /// Degrees it dangles in the hand.
    pub(super) swing: f32,
    /// Lifted off the ground by the hand.
    pub(super) lift: f32,
    pub(super) squash: f32,
    /// Eyes and noses: degrees turned, or units shifted.
    pub(super) gaze: (f32, f32),
    pub(super) age: f32,
    /// Makes copies move out of step.
    pub(super) phase: f32,
    pub(super) born: f32,
    pub(super) leaving: Option<f32>,
    pub(super) shown: bool,
    pub(super) bound: bool,
    pub(super) alpha: f32,
}

impl Body {
    pub(super) fn new(uid: u32, actor: usize, copy: u32, a: &Actor, (x, y): (f32, f32), pops: bool, dice: &mut Dice) -> Self {
        let phase = dice.unit();
        let wait = a.moves.iter().find_map(|m| match m { crate::scene::Move::Wander { rest, .. } => Some(*rest), _ => None }).unwrap_or(0.0);
        Self { uid, actor, copy, x, y, width: a.width, height: a.height, rotation: a.rotation, opacity: a.opacity, doing: Doing::Free, vx: 0.0, vy: 0.0, pace: 0.0, gait: 40.0,
            left: false, rest: 0.3 + wait * 2.0 * dice.unit(), goal: None, corner: 0, backwards: false, scared: false, following: false, home: (x, y), tweens: vec![], speech: None, hovered: false, hover: 0.0,
            clip: Clip::default(), automatic: String::new(), forced: false, mood: None, alone: 0.0, asleep: None, patience: dice.unit(), swing: 0.0, lift: 0.0, squash: 0.0, gaze: (0.0, 0.0), age: 0.0,
            // One actor alone keeps the timing its author sees in the studio.
            phase: if copy == 0 { 0.0 } else { phase }, born: if pops { 0.0 } else { POP }, leaving: None, shown: true, bound: true, alpha: 1.0 }
    }

    pub(super) fn is_gone(&self) -> bool { self.leaving.is_some_and(|t| t >= LEAVE) }
    pub(super) fn is_shown(&self) -> bool { self.alpha > 0.0 || (self.shown && self.bound) }
    pub fn is_in_hand(&self) -> bool { matches!(self.doing, Doing::Held { .. }) }
    pub fn is_free(&self) -> bool { self.doing == Doing::Free }
    pub fn is_asleep(&self) -> bool { self.asleep.is_some() }
    /// The animation it plays now.
    pub fn animation(&self) -> &str { &self.clip.name }
    /// Where it will be when everything has settled.
    pub(super) fn resting_place(&self) -> Option<(f32, f32)> {
        match &self.doing { Doing::Free => Some((self.x, self.y)), Doing::Going { to, .. } => Some(*to), _ => Some(self.home) }
    }
    pub(super) fn center(&self) -> (f32, f32) { (self.x, self.y - self.height / 2.0) }
    pub(super) fn touches(&self, o: &Body) -> bool {
        (self.x - o.x).abs() < (self.width + o.width) * 0.38 && (self.y - o.y).abs() < self.height.max(o.height) * 0.4
    }
    pub(super) fn wake_up(&mut self) { self.asleep = None; self.alone = 0.0; }
    pub(super) fn pop_scale(&self) -> f32 {
        let born = if self.born >= POP { 1.0 } else { super::ease::pop(self.born / POP).max(0.0) };
        born * self.leaving.map_or(1.0, |t| (1.0 - t / LEAVE).clamp(0.0, 1.0))
    }
    /// -1..1: flat after a landing, then a little stretched.
    pub(super) fn squash_now(&self) -> f32 {
        if self.squash <= 0.0 { return 0.0; }
        let t = 1.0 - self.squash / SQUASH;
        (t * std::f32::consts::TAU).sin() * (1.0 - t)
    }
    pub(super) fn feel_landing(&mut self) { self.squash = SQUASH; }

    /// Everything that only needs time.
    pub(super) fn settle(&mut self) {
        self.age += STEP;
        self.alone += STEP;
        self.born = (self.born + STEP).min(POP);
        if let Some(t) = &mut self.leaving { *t += STEP; }
        self.squash = (self.squash - STEP).max(0.0);
        let want = if self.shown && self.bound { 1.0 } else { 0.0 };
        self.alpha = if want > self.alpha { (self.alpha + STEP / FADE).min(1.0) } else { (self.alpha - STEP / FADE).max(want) };
        let want = if self.hovered { 1.0 } else { 0.0 };
        self.hover += (want - self.hover) * follow(STEP, 0.07);
        if (want - self.hover).abs() < 0.01 { self.hover = want; }
        if let Some(s) = &mut self.speech { s.at += STEP; if s.at >= s.seconds { self.speech = None; } }
        if let Some((_, left)) = &mut self.mood { *left -= STEP; if *left <= 0.0 { self.mood = None; } }
        let mut tweens = std::mem::take(&mut self.tweens);
        tweens.retain_mut(|t| {
            t.at += STEP;
            let k = super::ease::ease(&t.ease, t.at / t.seconds);
            if let Some(v) = self.property(&t.property) { *v = t.from + (t.to - t.from) * k; }
            t.at < t.seconds
        });
        self.tweens = tweens;
    }
    pub(super) fn property(&mut self, name: &str) -> Option<&mut f32> {
        Some(match name { "x" => &mut self.x, "y" => &mut self.y, "width" => &mut self.width, "height" => &mut self.height, "rotation" => &mut self.rotation, "opacity" => &mut self.opacity, _ => return None })
    }
    /// Nothing about its shape is changing.
    pub(super) fn is_settled(&self) -> bool {
        self.born >= POP && self.leaving.is_none() && self.squash <= 0.0 && self.tweens.is_empty() && self.doing == Doing::Free && self.vx == 0.0 && self.vy == 0.0
            && self.swing == 0.0 && self.lift == 0.0 && self.alpha == if self.shown && self.bound { 1.0 } else { 0.0 } && self.hover == if self.hovered { 1.0 } else { 0.0 }
    }

    // ------------------------------------------------------------ animations

    pub(super) fn play(&mut self, name: &str, all: &BTreeMap<String, Frames>) {
        self.forced = all.contains_key(name);
        // An unknown or empty name gives the choice back.
        self.automatic.clear();
        self.clip = Clip { name: if self.forced { name.into() } else { String::new() }, at: 0.0 };
    }
    pub(super) fn feel(&mut self, mood: Mood, look: &Look) {
        let Look::Sprite { animations, .. } = look else { return };
        let Some(f) = animations.get(match mood { Mood::Land => "land", Mood::Happy => "happy" }) else { return };
        let seconds = if f.repeat { 1.2 } else { (f.frames.len() as f32 / f.fps).clamp(0.15, 4.0) };
        self.mood = Some((mood, seconds));
        self.automatic.clear();
    }

    /// Picks the animation that fits and moves it on.
    pub(super) fn animate(&mut self, a: &Actor, animated: bool) {
        let Look::Sprite { animations, .. } = &a.look else { return };
        if animations.is_empty() { return; }
        if !self.forced {
            let has = |n: &str| animations.contains_key(n);
            let hover = a.hover.as_ref().and_then(|h| h.animation.as_deref()).filter(|n| self.hovered && has(n));
            let name = if self.is_in_hand() && has("held") { "held" }
                else if let Some((Mood::Land, _)) = self.mood { "land" }
                else if let Some((Mood::Happy, _)) = self.mood { "happy" }
                else if let Some(n) = hover { n }
                else if self.pace > 3.0 && matches!(self.doing, Doing::Free | Doing::Going { .. }) && has("walk") { "walk" }
                else if self.asleep.is_some() && has("sleep") { "sleep" }
                else if has("idle") { "idle" } else { animations.keys().next().map_or("", |k| k) };
            if self.automatic != name {
                self.automatic = name.into();
                // Copies standing around must not blink all at once.
                let at = if name == "idle" { self.phase * 7.0 } else { 0.0 };
                self.clip = Clip { name: name.into(), at };
            }
        }
        let Some(f) = animations.get(&self.clip.name) else { self.forced = false; return };
        // Without animation only what the pointer or a rule starts is played.
        if !animated && matches!(self.clip.name.as_str(), "idle" | "sleep") && !self.forced { return; }
        self.clip.at += STEP * self.clip_speed();
        if !f.repeat && self.clip.at * f.fps >= f.frames.len() as f32 {
            let next = f.then.as_deref().filter(|n| animations.contains_key(*n));
            match next {
                // These come by themselves when they fit.
                Some("idle" | "walk" | "sleep") | None if self.forced => { self.forced = false; self.automatic.clear(); }
                Some(next) => self.clip = Clip { name: next.into(), at: 0.0 },
                None => self.clip.at = f.frames.len() as f32 / f.fps,
            }
        }
        if f.repeat {
            // Small numbers stay exact.
            let length = f.frames.len() as f32 / f.fps;
            if self.clip.at >= length { self.clip.at %= length; }
        }
    }
    /// Feet keep up with the ground while it starts and stops.
    pub(super) fn clip_speed(&self) -> f32 {
        if self.clip.name == "walk" && !self.forced { (self.pace / self.gait.max(1.0)).clamp(0.45, 1.5) } else { 1.0 }
    }
    pub(super) fn cell(&self, look: &Look) -> Option<u32> {
        let Look::Sprite { animations, .. } = look else { return None };
        let Some(f) = animations.get(&self.clip.name).or_else(|| animations.get("idle")).or_else(|| animations.values().next()) else { return Some(0) };
        let n = (self.clip.at * f.fps + 1e-3) as usize;
        f.frames.get(if f.repeat { n % f.frames.len() } else { n.min(f.frames.len() - 1) }).copied()
    }
    /// Seconds until the next picture of the animation.
    pub(super) fn next_cell_in(&self, look: &Look, animated: bool) -> Option<f32> {
        let Look::Sprite { animations, .. } = look else { return None };
        let f = animations.get(&self.clip.name)?;
        if !animated && matches!(self.clip.name.as_str(), "idle" | "sleep") && !self.forced { return None; }
        let n = self.clip.at * f.fps + 1e-3;
        if f.repeat && f.frames.len() < 2 || !f.repeat && n >= f.frames.len() as f32 && !self.forced { return None; }
        Some(((n.floor() + 1.0 - n) / f.fps / self.clip_speed()).max(0.0))
    }
}
