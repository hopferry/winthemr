//! Ready-made behaviour: strolling, following, fleeing, paths, drifting; and
//! what happens in the air, on the way back and while asleep.
use super::{area::Area, body::{Body, Doing, Mood}, ease::{ease, follow, hill}, Stage, STEP};
use crate::{rules::Happening, scene::{Actor, Look, Move}};
use std::f32::consts::TAU;

/// Falling speeds up by this many stage heights per second, per second.
pub(super) const GRAVITY: f32 = 2.4;
/// How long a walker takes to reach its speed or to stop.
const START: f32 = 0.12;
/// Animals turn round first and walk then.
const TURN: f32 = 0.22;
/// Shaking takes this long, then rests until its time comes again.
pub(super) const SHAKE: f32 = 0.5;

impl Stage {
    pub(super) fn move_bodies(&mut self) {
        // Only looked at when somebody follows somebody.
        let spots: Vec<(usize, u32, (f32, f32))> = self.bodies.iter().filter(|b| self.is_on_stage(b)).map(|b| (b.actor, b.uid, b.center())).collect();
        self.taken.clear();
        self.taken.extend(self.bodies.iter().map(|b| { let p = b.goal.unwrap_or((b.x, b.y)); (b.uid, p.0, p.1) }));
        let scene = self.scene.clone();
        let mut bodies = std::mem::take(&mut self.bodies);
        for b in &mut bodies {
            // Other pages wait until they are opened again.
            if !self.is_on_page(b.actor) { continue; }
            let a = &scene.actors[b.actor];
            let before = (b.x, b.y);
            b.settle();
            match b.doing.clone() {
                Doing::Free => self.live(b, a, &spots),
                Doing::Held { .. } => {}
                Doing::Flying { vx, vy, ground, hit } => self.fly(b, a, vx, vy, ground, hit),
                Doing::Sliding { vx, vy } => self.slide(b, a, vx, vy),
                Doing::Going { from, to, at, seconds, ease: kind, back } => {
                    let at = at + STEP;
                    let k = ease(&kind, at / seconds);
                    (b.x, b.y) = (from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
                    // Something that falls also jumps back in an arc.
                    let jumps = back && a.grab.as_ref().is_some_and(|g| g.gravity);
                    b.lift = if jumps { hill(at / seconds) * (from.0 - to.0).hypot(from.1 - to.1).min(b.height * 2.0) * 0.3 } else { 0.0 };
                    if at >= seconds {
                        (b.x, b.y, b.doing, b.lift, b.rest) = (to.0, to.1, Doing::Free, 0.0, b.rest.max(0.6));
                        if jumps { b.feel_landing(); }
                    } else { b.doing = Doing::Going { from, to, at, seconds, ease: kind, back }; }
                }
            }
            if !b.is_in_hand() {
                b.swing -= b.swing * follow(STEP, 0.09);
                if b.swing.abs() < 0.05 { b.swing = 0.0; }
            }
            b.pace = (b.x - before.0).hypot(b.y - before.1) / STEP;
            self.look_at_pointer(b, a);
            b.animate(a, scene.animated);
        }
        self.bodies = bodies;
    }

    /// The nearest of what `target` names, and where the pointer is for "pointer".
    fn find(&self, target: &str, b: &Body, spots: &[(usize, u32, (f32, f32))]) -> Option<(f32, f32)> {
        if target == "pointer" { return self.pointer; }
        let c = b.center();
        let far = |p: &(f32, f32)| (p.0 - c.0).hypot(p.1 - c.1);
        spots.iter().filter(|(actor, uid, _)| *uid != b.uid && self.means(target, *actor)).map(|s| s.2).min_by(|p, q| far(p).total_cmp(&far(q)))
    }

    /// One step of its own life. Fleeing comes first, then following, paths and
    /// strolling; drifting is added to any of them.
    fn live(&mut self, b: &mut Body, a: &Actor, spots: &[(usize, u32, (f32, f32))]) {
        let sprite = matches!(a.look, Look::Sprite { .. });
        let busy = b.forced || b.mood.is_some();
        let c = b.center();
        let mut want = None;
        for m in &a.moves {
            if let Move::Flee { target, speed, distance } = m {
                let Some(p) = self.find(target, b, spots) else { b.scared = false; continue };
                let (dx, dy) = (c.0 - p.0, c.1 - p.1);
                let d = dx.hypot(dy);
                // A little further than needed, so it does not dither at the edge.
                b.scared = d < distance * if b.scared { 1.3 } else { 1.0 };
                if !b.scared { continue; }
                b.wake_up();
                (b.goal, b.rest) = (None, 0.8);
                let (dx, dy) = if d < 1.0 { (if b.left { -1.0 } else { 1.0 }, 0.0) } else { (dx / d, dy / d) };
                want = Some((dx * speed, dy * speed, *speed));
                break;
            }
        }
        if want.is_none() && !busy {
            for m in &a.moves {
                if let Move::Follow { target, speed, distance } = m {
                    let Some(p) = self.find(target, b, spots) else { b.following = false; continue };
                    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
                    let d = dx.hypot(dy);
                    let left = d - distance;
                    b.following = left > if b.following { 2.0 } else { 10.0 + distance * 0.12 };
                    if !b.following { continue; }
                    b.wake_up();
                    let v = speed.min(left * 3.0);
                    want = Some((dx / d * v, dy / d * v, *speed));
                    break;
                }
            }
        }
        let on_leash = want.is_some();
        if want.is_none() && !busy {
            want = a.moves.iter().find_map(|m| match m { Move::Path { points, speed, repeat } => walk_path(b, points, *speed, repeat), _ => None });
        }
        if want.is_none() {
            if let Some(Move::Wander { zone, speed, rest }) = a.moves.iter().find(|m| matches!(m, Move::Wander { .. })) {
                let area = zone.as_ref().and_then(|z| self.area(z)).or_else(|| self.homes[b.actor].clone());
                want = self.stroll(b, a, area.as_deref(), *speed, *rest, busy);
            }
        }
        let (tx, ty, gait) = want.unwrap_or((0.0, 0.0, b.gait));
        b.gait = gait;
        let k = follow(STEP, START);
        b.vx += (tx - b.vx) * k;
        b.vy += (ty - b.vy) * k;
        if want.is_none() && b.vx.hypot(b.vy) < 1.5 { (b.vx, b.vy) = (0.0, 0.0); }
        if tx.abs() > gait * 0.15 && !matches!(a.look, Look::Layers { .. }) { b.left = tx < 0.0; }
        let (mut x, mut y) = (b.x + b.vx * STEP, b.y + b.vy * STEP);
        if on_leash {
            // Runs along the fence instead of through it.
            let inside = |x: f32, y: f32| match &self.homes[b.actor] {
                Some(area) => area.contains(x, y) || !area.contains(b.x, b.y),
                None => (0.0..=self.scene.width).contains(&x) && (b.height.min(self.scene.height)..=self.scene.height).contains(&y),
            };
            if !inside(x, y) {
                if inside(x, b.y) { (y, b.vy) = (b.y, 0.0); } else if inside(b.x, y) { (x, b.vx) = (b.x, 0.0); } else { (x, y, b.vx, b.vy) = (b.x, b.y, 0.0, 0.0); }
            }
        }
        (b.x, b.y) = (x, y);
        for m in &a.moves { if let Move::Drift { x, y } = m { self.drift(b, *x, *y); } }
        if sprite { self.doze(b, a, want.is_some()); }
    }

    /// Leaves on one side and comes back on the other, never popping up in view.
    fn drift(&self, b: &mut Body, vx: f32, vy: f32) {
        b.x += vx * STEP;
        b.y += vy * STEP;
        // The part of a step that went too far is kept, so copies laid side by
        // side stay side by side.
        let half = b.width / 2.0;
        let (w, h) = ((self.scene.width + b.width).max(1.0), (self.scene.height + b.height).max(1.0));
        if vx > 0.0 && b.x + half > w || vx < 0.0 && b.x + half < 0.0 { b.x = (b.x + half).rem_euclid(w) - half; }
        if vy > 0.0 && b.y > h || vy < 0.0 && b.y < 0.0 { b.y = b.y.rem_euclid(h); }
    }

    fn stroll(&mut self, b: &mut Body, a: &Actor, area: Option<&Area>, speed: f32, rest: f32, busy: bool) -> Option<(f32, f32, f32)> {
        // An animal under the pointer waits, so it can be stroked and caught.
        if busy || b.asleep.is_some() || b.hovered { return None; }
        if b.rest > 0.0 {
            let before = b.rest;
            b.rest -= STEP;
            // Looks the other way now and then while it stands.
            let glance = rest * 0.6;
            if before > glance && b.rest <= glance && self.dice.chance(0.25) { b.left = !b.left; }
            return None;
        }
        let Some(goal) = b.goal else {
            let nearby = Area::rect(a.x - self.scene.width * 0.18, a.y - self.scene.height * 0.05, self.scene.width * 0.36, self.scene.height * 0.1);
            let goal = self.somewhere(b, area.unwrap_or(&nearby));
            b.goal = Some(goal);
            let left = goal.0 < b.x;
            if left != b.left { b.left = left; b.rest = TURN; }
            return None;
        };
        let (dx, dy) = (goal.0 - b.x, goal.1 - b.y);
        let d = dx.hypot(dy);
        if d < 2.0 || speed <= 0.0 {
            b.goal = None;
            b.rest = rest * (1.0 + self.dice.unit());
            return None;
        }
        // Slows down before it arrives.
        let v = speed.min(d * 2.0 + speed * 0.08);
        Some((dx / d * v, dy / d * v, speed))
    }

    /// A sensible place to walk to: reachable in a straight line, not too close,
    /// rather to the side than up or down, and not on top of somebody else.
    fn somewhere(&mut self, b: &Body, area: &Area) -> (f32, f32) {
        let size = (area.max.0 - area.min.0).hypot(area.max.1 - area.min.1).max(1.0);
        let inside = area.contains(b.x, b.y);
        let mut best = (f32::MIN, (b.x, b.y));
        for _ in 0..7 {
            let p = area.any_point(&mut self.dice);
            let (dx, dy) = (p.0 - b.x, p.1 - b.y);
            let d = dx.hypot(dy) / size;
            let mut score = -(d - 0.3).abs() * 2.0 - (dy.abs() / dx.abs().max(1.0)).min(3.0) * 0.25;
            if inside && !area.is_clear((b.x, b.y), p) { score -= 5.0; }
            // The nearer to somebody else's place, the worse.
            score -= self.taken.iter().filter(|t| t.0 != b.uid).map(|t| 1.0 - ((t.1 - p.0).abs() / (b.width * 1.2)).max((t.2 - p.1).abs() / (b.height * 0.6))).fold(0.0, f32::max) * 2.0;
            if score > best.0 { best = (score, p); }
        }
        best.1
    }

    /// Falls asleep after a while, sooner at night, and wakes up again.
    fn doze(&mut self, b: &mut Body, a: &Actor, moving: bool) {
        let Look::Sprite { animations, .. } = &a.look else { return };
        if !self.scene.animated || !animations.contains_key("sleep") { return; }
        let night = !(360.0..1320.0).contains(&self.minute);
        if let Some(t) = &mut b.asleep {
            *t += STEP;
            if *t > if night { 240.0 } else { 45.0 } * (0.7 + b.patience) { b.wake_up(); b.patience = self.dice.unit(); }
        } else if !moving && !b.forced && b.mood.is_none() && !b.hovered && b.goal.is_none() && b.alone > doze_after(b, night) {
            b.asleep = Some(0.0);
            b.goal = None;
        }
    }

    // ------------------------------------------------------- let go or thrown

    fn fly(&mut self, b: &mut Body, a: &Actor, mut vx: f32, mut vy: f32, ground: f32, hit: bool) {
        let bounce = a.grab.as_ref().map_or(0.3, |g| g.bounce);
        let h = self.scene.height;
        vy += GRAVITY * h * STEP;
        b.x += vx * STEP;
        b.y += vy * STEP;
        self.keep_on_stage(b, &mut vx, bounce);
        b.lift = 0.0;
        if b.y >= ground && vy > 0.0 {
            b.y = ground;
            if !hit {
                b.feel_landing();
                b.feel(Mood::Land, &a.look);
                let who = self.who(b);
                self.tell(Happening::Landed { who });
            }
            vy = -vy * bounce;
            vx *= 0.55;
            if vy > -h * 0.07 { return self.put_down(b, a); }
            b.doing = Doing::Flying { vx, vy, ground, hit: true };
        } else { b.doing = Doing::Flying { vx, vy, ground, hit }; }
    }

    fn slide(&mut self, b: &mut Body, a: &Actor, mut vx: f32, mut vy: f32) {
        let bounce = a.grab.as_ref().map_or(0.3, |g| g.bounce);
        let k = 1.0 - follow(STEP, 0.3);
        vx *= k;
        vy *= k;
        b.x += vx * STEP;
        b.y += vy * STEP;
        self.keep_on_stage(b, &mut vx, bounce);
        let (top, bottom) = (b.height * 0.5, self.scene.height + b.height * 0.5);
        if (b.y < top && vy < 0.0) || (b.y > bottom && vy > 0.0) { b.y = b.y.clamp(top, bottom); vy = -vy * bounce; }
        if vx.hypot(vy) < 14.0 {
            b.feel(Mood::Land, &a.look);
            let who = self.who(b);
            self.tell(Happening::Landed { who });
            self.put_down(b, a);
        } else { b.doing = Doing::Sliding { vx, vy }; }
    }

    /// Nothing can be thrown out of sight.
    fn keep_on_stage(&self, b: &mut Body, vx: &mut f32, bounce: f32) {
        let w = self.scene.width;
        if (b.x < 0.0 && *vx < 0.0) || (b.x > w && *vx > 0.0) { b.x = b.x.clamp(0.0, w); *vx = -*vx * bounce.max(0.2); }
    }

    /// It has come to rest. Where it may not be, it goes back.
    pub(super) fn put_down(&mut self, b: &mut Body, a: &Actor) {
        let area = a.grab.as_ref().and_then(|g| g.zone.as_ref()).and_then(|z| self.area(z));
        (b.goal, b.rest, b.vx, b.vy) = (None, b.rest.max(1.0), 0.0, 0.0);
        if area.is_some_and(|area| !area.contains(b.x, b.y)) { return self.go_back(b); }
        b.doing = Doing::Free;
        if a.grab.as_ref().is_some_and(|g| g.remember) { self.places_changed = true; }
    }
    pub(super) fn go_back(&mut self, b: &mut Body) {
        let (from, to) = ((b.x, b.y), b.home);
        let seconds = ((from.0 - to.0).hypot(from.1 - to.1) / self.scene.width * 1.4).clamp(0.25, 0.8);
        b.doing = Doing::Going { from, to, at: 0.0, seconds, ease: "smooth".into(), back: true };
    }

    // ------------------------------------------------------------------ gaze

    fn look_at_pointer(&self, b: &mut Body, a: &Actor) {
        let Some(amount) = a.moves.iter().find_map(|m| match m { Move::Look { amount } => Some(*amount), _ => None }) else { return };
        let want = self.gaze_target(b, amount);
        let k = follow(STEP, 0.09);
        if amount == 0.0 {
            // The short way round.
            let turn = (want.0 - b.gaze.0 + 540.0).rem_euclid(360.0) - 180.0;
            b.gaze.0 = if turn.abs() < 0.1 { want.0 } else { b.gaze.0 + turn * k };
        } else {
            for (now, want) in [(&mut b.gaze.0, want.0), (&mut b.gaze.1, want.1)] { *now = if (want - *now).abs() < 0.05 { want } else { *now + (want - *now) * k }; }
        }
    }
    fn gaze_target(&self, b: &Body, amount: f32) -> (f32, f32) {
        let Some(p) = self.pointer else { return (0.0, 0.0) };
        let c = b.center();
        let (dx, dy) = (p.0 - c.0, p.1 - c.1);
        let d = dx.hypot(dy);
        if d < 1.0 { return (0.0, 0.0); }
        if amount == 0.0 { return (dy.atan2(dx).to_degrees(), 0.0); }
        let k = (d / (b.width.max(b.height) * 1.5)).min(1.0) * amount / d;
        (dx * k, dy * k)
    }

    // ------------------------------------------------------------- stillness

    pub(super) fn body_quiet_for(&self, b: &Body) -> Option<f32> {
        if !b.is_settled() { return Some(0.0); }
        let a = &self.scene.actors[b.actor];
        let mut soon: Option<f32> = None;
        let mut at = |t: f32| soon = Some(soon.map_or(t, |s| s.min(t)));
        if let Some(t) = b.next_cell_in(&a.look, self.scene.animated) { at(t); }
        if let Some((_, left)) = b.mood { at(left); }
        if let Some(s) = &b.speech { at(if s.at < 0.2 || s.seconds - s.at < 0.2 { 0.0 } else { s.seconds - 0.2 - s.at }); }
        let awake = b.asleep.is_none() && !b.hovered && !b.forced && b.mood.is_none();
        for m in &a.moves {
            match m {
                Move::Wander { .. } => if awake { at(if b.goal.is_some() && b.rest <= 0.0 { 0.0 } else { b.rest.max(0.0) }); },
                Move::Path { points, .. } => if !b.forced && b.mood.is_none() && b.corner < points.len() { at(0.0); },
                Move::Follow { .. } => if b.following { at(0.0); },
                Move::Flee { .. } => if b.scared { at(0.0); },
                Move::Drift { x, y } => if *x != 0.0 || *y != 0.0 { at(0.0); },
                Move::Loop { kind, seconds, amount } => if *amount != 0.0 {
                    let t = (b.age / seconds + b.phase).fract() * seconds;
                    at(if kind == "shake" && t > SHAKE { seconds - t } else { 0.0 });
                },
                Move::Look { amount } => if b.gaze != self.gaze_target(b, *amount) { at(0.0); },
                Move::Dance { .. } => if self.level > 0.0 { at(0.0); },
            }
        }
        if let (Look::Sprite { animations, .. }, true) = (&a.look, self.scene.animated) {
            if animations.contains_key("sleep") {
                let night = !(360.0..1320.0).contains(&self.minute);
                // Never exactly due, so this looks again a moment later.
                at(match b.asleep { Some(_) => 5.0, None => (doze_after(b, night) - b.alone).max(0.5) });
            }
        }
        soon
    }
}

/// Seconds without company until it falls asleep.
fn doze_after(b: &Body, night: bool) -> f32 { if night { 20.0 + b.patience * 40.0 } else { 150.0 + b.patience * 200.0 } }

fn walk_path(b: &mut Body, points: &[[f32; 2]], speed: f32, repeat: &str) -> Option<(f32, f32, f32)> {
    let p = points.get(b.corner)?;
    if speed <= 0.0 { return None; }
    let (dx, dy) = (p[0] - b.x, p[1] - b.y);
    let d = dx.hypot(dy);
    let end = match repeat { "once" => b.corner + 1 == points.len(), "backAndForth" => if b.backwards { b.corner == 0 } else { b.corner + 1 == points.len() }, _ => false };
    // Corners are rounded, ends are reached exactly.
    if d < if end { 1.0 } else { (speed * 0.12).max(2.0) } {
        let last = points.len() - 1;
        match repeat {
            "once" => b.corner = if b.corner == last { usize::MAX } else { b.corner + 1 },
            "backAndForth" => {
                if b.corner == last { b.backwards = true; } else if b.corner == 0 { b.backwards = false; }
                b.corner = if last == 0 { usize::MAX } else if b.backwards { b.corner - 1 } else { b.corner + 1 };
            }
            _ => b.corner = if last == 0 { usize::MAX } else { (b.corner + 1) % points.len() },
        }
        return None;
    }
    let v = if end { speed.min(d * 2.0 + speed * 0.03) } else { speed };
    Some((dx / d * v, dy / d * v, speed))
}

/// What loops and music add right now.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sway { pub x: f32, pub y: f32, pub scale: f32, /** Around the feet. */ pub lean: f32, /** Around the middle. */ pub turn: f32 }

pub(super) fn sway(b: &Body, a: &Actor, level: f32) -> Sway {
    let mut s = Sway { x: 0.0, y: 0.0, scale: 1.0, lean: 0.0, turn: 0.0 };
    for m in &a.moves {
        match m {
            Move::Loop { kind, amount, seconds } => {
                let t = (b.age / seconds + b.phase).fract();
                let (sin, cos) = (t * TAU).sin_cos();
                match kind.as_str() {
                    "float" => s.y -= sin * amount,
                    "sway" => s.lean += sin * amount,
                    "spin" => s.turn += t * 360.0 * if *amount < 0.0 { -1.0 } else { 1.0 },
                    // `amount` is percent here.
                    "pulse" => s.scale *= (1.0 + amount / 100.0 * (0.5 - cos / 2.0)).max(0.0),
                    "bounce" => s.y -= hill((t * 2.0).fract()) * amount,
                    "orbit" => { s.x += cos * amount; s.y += sin * amount; }
                    "shake" => { let at = t * seconds; if at < SHAKE { s.x += (at * TAU * 9.0).sin() * amount * (1.0 - at / SHAKE); } }
                    _ => {}
                }
            }
            // Hops with the music, higher when it is louder.
            Move::Dance { amount } => { let beat = hill((b.age * 2.1 + b.phase).fract()); s.y -= amount * level * (0.35 + 0.65 * beat); s.scale *= 1.0 + 0.05 * level * beat; }
            _ => {}
        }
    }
    s
}
