//! What the pointer does: hover, click, pick up, throw and put down.
use super::{body::{Body, Doing, Mood}, ease::follow, view::View, who_of, Stage, STEP};
use crate::rules::Happening;
use std::collections::VecDeque;

/// Pressing this long without moving picks it up.
const HOLD: f32 = 0.22;
/// Two clicks within this many seconds are one double click.
const DOUBLE: f64 = 0.4;
/// The throw is the speed of the hand over this last moment.
const REACH: f64 = 0.09;

struct Press { uid: u32, at: (f32, f32), age: f32, held: bool }

#[derive(Default)]
pub(super) struct Hand {
    over: Option<u32>,
    press: Option<Press>,
    last_click: Option<(u32, f64)>,
    trail: VecDeque<(f64, f32, f32)>,
}

impl Stage {
    /// What is under a point and reacts to the pointer. `solid` says whether a
    /// place of the picture, 0..1 each way, is more than empty.
    pub fn at(&self, (x, y): (f32, f32), solid: impl Fn(&View, f32, f32) -> bool) -> Option<u32> {
        self.boxes_at((x, y)).into_iter().find(|(v, u, w)| solid(v, *u, *w)).map(|(v, ..)| v.uid)
    }
    /// Everything that reacts to the pointer and whose box holds this point,
    /// front to back, with the place in its picture, 0..1 each way.
    pub fn boxes_at(&self, (x, y): (f32, f32)) -> Vec<(View, f32, f32)> {
        if self.page_change.is_some() { return vec![]; }
        self.views().into_iter().rev().filter(|v| self.live[v.actor] && v.opacity > 0.05).filter_map(|v| {
            let (sin, cos) = (-v.rotation.to_radians()).sin_cos();
            let (dx, dy) = (x - v.x, y - v.y);
            let (u, w) = ((dx * cos - dy * sin) / v.width.max(0.01) + 0.5, (dx * sin + dy * cos) / v.height.max(0.01) + 0.5);
            let u = if v.mirrored { 1.0 - u } else { u };
            ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&w)).then_some((v, u, w))
        }).collect()
    }

    pub fn hovered(&self) -> Option<u32> { self.hand.over }
    /// The actor that is in the hand or about to be.
    pub fn pressed(&self) -> Option<u32> { self.hand.press.as_ref().map(|p| p.uid) }
    /// It can be picked up.
    pub fn can_grab(&self, uid: u32) -> bool { self.body(uid).is_some_and(|b| self.scene.actors[b.actor].grab.is_some()) }

    /// The pointer is now over this one, or over nothing.
    pub fn hover(&mut self, uid: Option<u32>) {
        // Whatever is held keeps the pointer.
        if self.hand.press.is_some() || self.hand.over == uid { return; }
        let before = std::mem::replace(&mut self.hand.over, uid);
        for (uid, on) in [(before, false), (uid, true)] {
            let Some(i) = uid.and_then(|u| self.bodies.iter().position(|b| b.uid == u)) else { continue };
            self.bodies[i].hovered = on;
            if on { self.bodies[i].wake_up(); }
            let who = self.who(&self.bodies[i]);
            self.tell(if on { Happening::HoverStart { who } } else { Happening::HoverEnd { who } });
        }
    }

    /// `now` is any clock in seconds, for the speed of a throw.
    pub fn press(&mut self, uid: u32, at: (f32, f32), now: f64) {
        self.hover(Some(uid));
        self.hand.press = Some(Press { uid, at, age: 0.0, held: false });
        self.hand.trail = VecDeque::from([(now, at.0, at.1)]);
    }

    /// Also call this once per frame while the hand holds still, so a throw
    /// knows that it did. `slop` is how far a hand may shake during a click, in stage units.
    pub fn drag(&mut self, at: (f32, f32), now: f64, slop: f32) {
        self.hand.trail.push_back((now, at.0, at.1));
        while self.hand.trail.len() > 2 && now - self.hand.trail[1].0 > REACH { self.hand.trail.pop_front(); }
        let Some(p) = &self.hand.press else { return };
        if !p.held && (p.at.0 - at.0).hypot(p.at.1 - at.1) > slop { self.pick_up(); }
        self.follow_hand();
    }

    pub fn release(&mut self, at: (f32, f32), now: f64) {
        self.drag(at, now, f32::MAX);
        let Some(p) = self.hand.press.take() else { return };
        let Some(i) = self.bodies.iter().position(|b| b.uid == p.uid) else { return };
        if p.held { return self.let_go(i, at, now); }
        let who = self.who(&self.bodies[i]);
        let again = self.hand.last_click.take().is_some_and(|(uid, t)| uid == p.uid && now - t < DOUBLE) && who.iter().any(|n| self.double.contains(n));
        if !again { self.hand.last_click = Some((p.uid, now)); }
        let look = self.scene.actors[self.bodies[i].actor].look.clone();
        self.bodies[i].wake_up();
        self.bodies[i].feel(Mood::Happy, &look);
        self.tell(if again { Happening::DoubleClick { who } } else { Happening::Click { who } });
    }

    /// The pointer was taken away; whatever is held is put down where it is.
    pub fn cancel(&mut self) {
        let Some(p) = self.hand.press.take() else { return };
        self.hand.trail.clear();
        if let (true, Some(i)) = (p.held, self.bodies.iter().position(|b| b.uid == p.uid)) { let at = (self.bodies[i].x, self.bodies[i].y); self.let_go(i, at, 0.0); }
    }

    fn pick_up(&mut self) {
        let Some(p) = &mut self.hand.press else { return };
        let Some(b) = self.bodies.iter_mut().find(|b| b.uid == p.uid) else { return };
        if self.scene.actors[b.actor].grab.is_none() { return; }
        p.held = true;
        if let Some(home) = b.resting_place() { b.home = home; }
        b.doing = Doing::Held { dx: b.x - p.at.0, dy: b.y - b.lift - p.at.1 };
        b.wake_up();
        (b.goal, b.vx, b.vy, b.forced, b.mood) = (None, 0.0, 0.0, false, None);
        b.automatic.clear();
        b.tweens.retain(|t| t.property != "x" && t.property != "y");
        let who = who_of(&self.scene, b);
        self.tell(Happening::Grabbed { who });
    }

    fn follow_hand(&mut self) {
        let Some((_, x, y)) = self.hand.trail.back().copied() else { return };
        let Some(p) = self.hand.press.as_ref().filter(|p| p.held) else { return };
        if let Some(b) = self.bodies.iter_mut().find(|b| b.uid == p.uid) { if let Doing::Held { dx, dy } = b.doing { (b.x, b.y) = (x + dx, y + dy); } }
    }

    /// One time step of holding something.
    pub(super) fn hold_steady(&mut self) {
        let Some(p) = &mut self.hand.press else { return };
        p.age += STEP;
        let (uid, held) = (p.uid, p.held);
        if !held && p.age >= HOLD { self.pick_up(); }
        let speed = self.hand_speed(None).0 / self.scene.width;
        let Some(b) = self.bodies.iter_mut().find(|b| b.uid == uid && b.is_in_hand()) else { return };
        // Dangles behind the hand, and hangs a little above where it will land.
        let falls = self.scene.actors[b.actor].grab.as_ref().is_some_and(|g| g.gravity);
        b.swing += ((speed * 14.0).clamp(-16.0, 16.0) - b.swing) * follow(STEP, 0.1);
        b.lift += (if falls { b.height * 0.16 } else { 0.0 } - b.lift) * follow(STEP, 0.05);
    }

    /// Units per second over the last moment.
    fn hand_speed(&self, now: Option<f64>) -> (f32, f32) {
        let (Some(first), Some(last)) = (self.hand.trail.front(), self.hand.trail.back()) else { return (0.0, 0.0) };
        let seconds = (now.unwrap_or(last.0) - first.0) as f32;
        if seconds < 0.004 { return (0.0, 0.0); }
        let most = self.scene.width * 2.0;
        let v = ((last.1 - first.1) / seconds, (last.2 - first.2) / seconds);
        let k = (most / v.0.hypot(v.1).max(1.0)).min(1.0);
        (v.0 * k, v.1 * k)
    }

    fn let_go(&mut self, i: usize, at: (f32, f32), now: f64) {
        let scene = self.scene.clone();
        let a = &scene.actors[self.bodies[i].actor];
        let Some(grab) = &a.grab else { return };
        let (vx, vy) = if grab.throw { self.hand_speed(Some(now)) } else { (0.0, 0.0) };
        self.hand.trail.clear();
        let area = grab.zone.as_ref().and_then(|z| self.area(z));
        let b = &self.bodies[i];
        // The spot on the ground below it.
        let spot = if !grab.gravity { Some(b.y) } else {
            match &area { Some(area) if area.contains(b.x, b.y) => Some(b.y), Some(area) => area.below(b.x, b.y), None => (b.y <= b.home.1).then_some(b.home.1) }
        };
        let on = self.under(b, at, (b.x, spot.unwrap_or(b.y)));
        let who = self.who(b);
        self.tell(Happening::Dropped { who, on });
        let mut b = self.bodies[i].clone();
        b.rest = 1.0;
        let slow = scene.width * 0.04;
        match spot {
            Some(ground) if grab.gravity => {
                b.y -= b.lift;
                b.lift = 0.0;
                // Thrown towards us inside a meadow, it lands further down.
                let ground = match &area { Some(area) if vy > 0.0 && ground == b.y => { let g = ground + vy * 0.18; if area.contains(b.x, g) { g } else { ground } } _ => ground };
                b.doing = Doing::Flying { vx, vy: vy.min(scene.height), ground, hit: false };
            }
            // Below the ground it stood on: back up to it, at the same place.
            None if area.is_none() => { let (from, to) = ((b.x, b.y), (b.x.clamp(0.0, scene.width), b.home.1)); b.doing = Doing::Going { from, to, at: 0.0, seconds: 0.25, ease: "smooth".into(), back: true }; }
            None => self.go_back(&mut b),
            Some(_) if vx.hypot(vy) > slow => b.doing = Doing::Sliding { vx, vy },
            Some(_) => {
                self.put_down(&mut b, a);
                if b.is_free() { b.feel(Mood::Land, &a.look); let who = self.who(&b); self.tell(Happening::Landed { who }); }
            }
        }
        self.bodies[i] = b;
    }

    /// Names of the zones and actors at the place where something was let go.
    fn under(&self, held: &Body, at: (f32, f32), feet: (f32, f32)) -> Vec<String> {
        let mut on: Vec<String> = self.areas.iter().filter(|z| z.contains(feet.0, feet.1) || z.contains(at.0, at.1)).map(|z| z.id.clone()).collect();
        for b in self.bodies.iter().filter(|b| b.uid != held.uid && self.is_on_stage(b)) {
            let hit = |x: f32, y: f32| (x - b.x).abs() <= b.width / 2.0 && y <= b.y && y >= b.y - b.height;
            let c = held.center();
            if hit(at.0, at.1) || hit(c.0, c.1) || hit(feet.0, feet.1) { on.extend(self.who(b)); }
        }
        on
    }
}
