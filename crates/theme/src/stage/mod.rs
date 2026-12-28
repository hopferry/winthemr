//! What lives on a scene: where every actor is, what it does and what the
//! pointer does to it. Nothing here knows about Windows or pictures, so the
//! engine, the studio (as WebAssembly) and the tests all run the same stage.
//!
//! ```ignore
//! let mut stage = Stage::new(&scene, seed);
//! stage.advance(0.033, &Input { pointer, loudness, minute });
//! for view in stage.views() { ... }           // everything to draw, back to front
//! for what in stage.take_happenings() { ... } // for the rules
//! stage.carry_out(&order.what, &order.by);
//! ```
//!
//! Time moves in fixed steps of [`STEP`]; the same seed and the same input give
//! the same scene. Behaviour and timing: crates/engine/src/scene/README.md.
mod acts;
mod area;
mod body;
pub mod ease;
mod hands;
mod light;
mod moves;
mod play;
pub mod sparks;
#[cfg(test)]
mod tests;
mod view;

pub use area::Area;
pub use body::Body;
pub use light::light_at;
pub use play::{changes_values, condition, settle, Inside, Keeper, Memory, Play};
pub use sparks::Spark;
pub use view::{Bubble, View};

use crate::{rules::{Happening, Random}, scene::{Actor, Grab, Look, Move, Scene, Trigger}};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet, HashSet}, rc::Rc};

/// Seconds per step.
pub const STEP: f32 = 1.0 / 60.0;
/// Scenes come from strangers, so there is an end to everything.
pub const MOST_BODIES: usize = 600;
const MOST_ACTORS: usize = 500;
const MOST_COPIES: u32 = 200;
/// Longest time one `advance` makes up for.
const MOST_SECONDS: f32 = 30.0;
/// A page change takes this long.
pub const PAGE_SECONDS: f32 = 0.45;

/// The shared random numbers, with a few helpers for movement.
#[derive(Debug, Clone)]
pub struct Dice(Random);
impl Dice {
    pub fn new(seed: u32) -> Self { Self(Random::new(seed)) }
    /// 0..1, never 1.
    pub fn unit(&mut self) -> f32 { (self.0.next() as f32).min(0.999_999) }
    pub fn range(&mut self, from: f32, to: f32) -> f32 { from + (to - from) * self.unit() }
    /// -1..1
    pub fn both(&mut self) -> f32 { self.unit() * 2.0 - 1.0 }
    pub fn chance(&mut self, p: f32) -> bool { self.unit() < p }
}

/// What is going on around the stage.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    /// In stage units; `None` when it is not over the scene.
    pub pointer: Option<(f32, f32)>,
    /// 0..1
    pub loudness: f32,
    /// Minute of the day, so animals sleep at night.
    pub minute: f32,
}

/// What stays after a restart, on this PC only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Places(pub BTreeMap<String, [f32; 2]>);

fn who_of(scene: &Scene, b: &Body) -> Vec<String> {
    let a = &scene.actors[b.actor];
    std::iter::once(a.id.clone()).chain(a.tags.iter().cloned()).chain([format!("#{}", b.uid)]).collect()
}

struct PageChange { from: String, at: f32, forward: bool }

pub struct Stage {
    pub scene: Rc<Scene>,
    areas: Vec<Rc<Area>>,
    /// Per actor: the zone it belongs to.
    homes: Vec<Option<Rc<Area>>>,
    bodies: Vec<Body>,
    sparks: Vec<Spark>,
    /// Where everybody stands or wants to go, so strollers keep their distance.
    taken: Vec<(u32, f32, f32)>,
    /// Ids and tags, with the actors they mean.
    names: BTreeMap<String, Vec<usize>>,
    /// Actors that take the pointer.
    live: Vec<bool>,
    double: BTreeSet<String>,
    dice: Dice,
    /// Time that did not fill a whole step yet.
    left_over: f32,
    /// Seconds this stage has been moving.
    time: f64,
    steps: u64,
    pointer: Option<(f32, f32)>,
    minute: f32,
    /// Smoothed, so music does not make things twitch.
    level: f32,
    /// Where parallax has got to, -1..1 each way.
    lean: (f32, f32),
    page: String,
    page_change: Option<PageChange>,
    hand: hands::Hand,
    happenings: Vec<Happening>,
    /// Pairs from rules that touch right now, and actors inside zones.
    touching: HashSet<(usize, u32, u32)>,
    watched: bool,
    next_uid: u32,
    places_changed: bool,
}

fn within(v: f32, min: f32, max: f32, or: f32) -> f32 { if v.is_finite() { v.clamp(min, max) } else { or } }

/// Brings numbers from a stranger's file into a range that is safe to work with.
fn tame(scene: &Scene) -> Scene {
    let mut s = scene.clone();
    s.width = within(s.width, 16.0, 16_384.0, 1920.0);
    s.height = within(s.height, 16.0, 16_384.0, 1080.0);
    s.parallax = within(s.parallax, -1000.0, 1000.0, 0.0);
    s.actors.truncate(MOST_ACTORS);
    s.zones.truncate(100);
    s.pages.truncate(100);
    s.light.truncate(48);
    if !s.animated { s.weather = None; }
    const FAR: f32 = 40_000.0;
    for a in &mut s.actors {
        a.x = within(a.x, -FAR, FAR, 0.0);
        a.y = within(a.y, -FAR, FAR, 0.0);
        a.width = within(a.width, 1.0, 16_384.0, 128.0);
        a.height = within(a.height, 1.0, 16_384.0, 128.0);
        a.rotation = within(a.rotation, -36_000.0, 36_000.0, 0.0);
        a.opacity = within(a.opacity, 0.0, 1.0, 1.0);
        a.depth = within(a.depth, -4.0, 4.0, 0.0);
        a.z = a.z.map(|z| within(z, -1e6, 1e6, 0.0));
        a.count = a.count.min(MOST_COPIES);
        if !s.animated { a.moves.clear(); }
        a.moves.truncate(12);
        for m in &mut a.moves {
            let speed = |v: &mut f32| *v = within(*v, 0.0, 4000.0, 40.0);
            match m {
                Move::Wander { speed: s, rest, .. } => { speed(s); *rest = within(*rest, 0.0, 3600.0, 3.0); }
                Move::Path { speed: s, points, .. } => { speed(s); points.truncate(200); points.retain(|p| p[0].is_finite() && p[1].is_finite()); }
                Move::Follow { speed: s, distance, .. } | Move::Flee { speed: s, distance, .. } => { speed(s); *distance = within(*distance, 0.0, FAR, 100.0); }
                Move::Drift { x, y } => { *x = within(*x, -4000.0, 4000.0, 0.0); *y = within(*y, -4000.0, 4000.0, 0.0); }
                Move::Loop { amount, seconds, .. } => { *amount = within(*amount, -4000.0, 4000.0, 10.0); *seconds = within(*seconds, 0.1, 3600.0, 3.0); }
                Move::Look { amount } | Move::Dance { amount } => *amount = within(*amount, -4000.0, 4000.0, 10.0),
            }
        }
        if let Some(h) = &mut a.hover { h.scale = within(h.scale, 0.1, 4.0, 1.0); h.lift = within(h.lift, -1000.0, 1000.0, 0.0); }
        if let Some(g) = &mut a.grab { g.bounce = within(g.bounce, 0.0, 0.95, 0.3); }
        if let Look::Sprite { animations, columns, rows, .. } = &mut a.look {
            (*columns, *rows) = ((*columns).clamp(1, 256), (*rows).clamp(1, 256));
            let cells = *columns * *rows;
            animations.retain(|_, f| { f.frames.truncate(1000); f.frames.retain(|c| *c < cells); f.fps = within(f.fps, 0.05, 60.0, 6.0); !f.frames.is_empty() });
        }
    }
    s
}

impl Stage {
    pub fn new(scene: &Scene, seed: u32) -> Self {
        let scene = Rc::new(tame(scene));
        let mut names: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, a) in scene.actors.iter().enumerate() {
            for name in std::iter::once(&a.id).chain(a.tags.iter().take(32)).filter(|n| !n.is_empty()) {
                let list = names.entry(name.clone()).or_default();
                if list.last() != Some(&i) { list.push(i); }
            }
        }
        let areas = scene.zones.iter().map(Area::new).filter(Area::is_real).map(Rc::new).collect();
        let page = scene.pages.first().cloned().unwrap_or_default();
        let mut stage = Self { areas, homes: vec![], bodies: vec![], sparks: vec![], taken: vec![], live: vec![], double: BTreeSet::new(), dice: Dice::new(seed), left_over: 0.0, time: 0.0, steps: 0, pointer: None, minute: 720.0,
            level: 0.0, lean: (0.0, 0.0), page, page_change: None, hand: Default::default(), happenings: vec![], touching: HashSet::new(), watched: false, next_uid: 1, places_changed: false, names, scene };
        stage.homes = stage.scene.actors.iter().map(|a| stage.home_area(a)).collect();
        stage.live = (0..stage.scene.actors.len()).map(|i| stage.scene.interactive && stage.takes_pointer(&stage.scene.actors[i])).collect();
        stage.double = stage.scene.rules.iter().filter(|r| !r.off).flat_map(|r| &r.when).filter_map(|t| match t { Trigger::DoubleClick { actor } => Some(actor.clone()), _ => None }).collect();
        for i in 0..stage.scene.actors.len() {
            for copy in 0..stage.scene.actors[i].count {
                if stage.bodies.len() >= MOST_BODIES { break; }
                let a = &stage.scene.actors[i];
                // Copies are spread out; the first one stands where it was put.
                let at = if copy == 0 { (a.x, a.y) } else { stage.free_place(i) };
                stage.add(i, copy, at, false);
            }
        }
        stage
    }

    /// Goes on where an earlier version of the same scene was, so changing a
    /// colour in the studio does not send every animal back to its start.
    pub fn go_on_from(&mut self, old: &Stage) {
        if old.scene.pages == self.scene.pages { self.page = old.page.clone(); }
        for i in 0..self.bodies.len() {
            let b = &self.bodies[i];
            let a = &self.scene.actors[b.actor];
            let Some(before) = old.bodies.iter().find(|o| o.copy == b.copy && o.copy != body::SPAWNED && old.scene.actors[o.actor].id == a.id && !a.id.is_empty()) else { continue };
            let was = &old.scene.actors[before.actor];
            // Whoever was moved in the studio stands at the new place.
            if (was.x, was.y, &was.zone, &was.moves) != (a.x, a.y, &a.zone, &a.moves) { continue; }
            let at = before.resting_place().unwrap_or((before.x, before.y));
            let b = &mut self.bodies[i];
            (b.x, b.y, b.left) = (at.0, at.1, before.left);
        }
    }

    /// Actors the scene's script wants clicks for, by id or tag.
    pub fn listen_to(&mut self, name: &str) { if self.scene.interactive { for i in self.names.get(name).into_iter().flatten() { self.live[*i] = true; } } }

    fn takes_pointer(&self, a: &Actor) -> bool {
        let named = |name: &String| *name == a.id || a.tags.contains(name);
        let buttons = matches!(&a.look, Look::Layers { layers } if layers.iter().any(|l| l.on_click.as_ref().is_some_and(|c| *c != crate::model::Action::None)
            || matches!(l.content, crate::model::Content::Launcher { .. }) || l.animation.as_ref().is_some_and(|m| m.when == "hover")));
        let happy = matches!(&a.look, Look::Sprite { animations, .. } if animations.contains_key("happy"));
        a.grab.is_some() || a.hover.is_some() || buttons || happy || self.scene.rules.iter().filter(|r| !r.off).flat_map(|r| &r.when).any(|t| match t {
            Trigger::Click { actor } | Trigger::DoubleClick { actor } | Trigger::HoverStart { actor } | Trigger::HoverEnd { actor } | Trigger::Grabbed { actor } => named(actor),
            _ => false,
        })
    }

    /// A place in the actor's zone, away from everything else.
    fn free_place(&mut self, actor: usize) -> (f32, f32) {
        let a = &self.scene.actors[actor];
        let area = self.homes[actor].clone().unwrap_or_else(|| {
            // Without a zone: around the original, more to the sides than up and down.
            let (w, h) = (self.scene.width * 0.6, self.scene.height * 0.16);
            Rc::new(Area::rect(a.x - w / 2.0, a.y - h / 2.0, w, h))
        });
        let mut best = (-1.0, (a.x, a.y));
        for _ in 0..16 {
            let p = area.any_point(&mut self.dice);
            let gap = self.bodies.iter().map(|b| (b.x - p.0).hypot(b.y - p.1)).fold(f32::MAX, f32::min);
            if gap > best.0 { best = (gap, p); }
        }
        best.1
    }

    /// The zone an actor belongs to: its own, or the one it strolls in.
    fn home_area(&self, a: &Actor) -> Option<Rc<Area>> {
        let wander = a.moves.iter().find_map(|m| match m { Move::Wander { zone, .. } => zone.as_ref(), _ => None });
        a.zone.as_ref().or(wander).and_then(|id| self.area(id))
    }
    fn area(&self, id: &str) -> Option<Rc<Area>> { self.areas.iter().find(|a| a.id == id).cloned() }
    /// Whether an id or tag means this actor.
    fn means(&self, name: &str, actor: usize) -> bool { self.names.get(name).is_some_and(|list| list.contains(&actor)) }

    fn add(&mut self, actor: usize, copy: u32, at: (f32, f32), pops: bool) -> u32 {
        let uid = self.next_uid;
        self.next_uid = self.next_uid.wrapping_add(1);
        let a = &self.scene.actors[actor];
        let mut body = Body::new(uid, actor, copy, a, at, pops, &mut self.dice);
        body.animate(a, self.scene.animated);
        self.bodies.push(body);
        uid
    }

    // ------------------------------------------------------------------ time

    /// Moves everything forward. Uneven frames are fine.
    pub fn advance(&mut self, seconds: f32, input: &Input) {
        self.pointer = input.pointer.filter(|_| self.scene.interactive);
        self.minute = input.minute;
        self.left_over += within(seconds, 0.0, MOST_SECONDS, 0.0);
        while self.left_over >= STEP * 0.999 {
            self.left_over = (self.left_over - STEP).max(0.0);
            self.step(input.loudness);
        }
    }

    fn step(&mut self, loudness: f32) {
        self.time += f64::from(STEP);
        self.steps += 1;
        self.level += (within(loudness, 0.0, 1.0, 0.0) - self.level) * ease::follow(STEP, 0.06);
        if self.level < 0.004 { self.level = 0.0; }
        let want = self.lean_target();
        for (now, want) in [(&mut self.lean.0, want.0), (&mut self.lean.1, want.1)] {
            *now += (want - *now) * ease::follow(STEP, 0.16);
            if (want - *now).abs() < 0.002 { *now = want; }
        }
        if let Some(p) = &mut self.page_change { p.at += STEP; if p.at >= PAGE_SECONDS { self.page_change = None; } }
        self.hold_steady();
        self.move_bodies();
        sparks::step(&mut self.sparks, STEP);
        self.bodies.retain(|b| !b.is_gone());
        if self.steps % 4 == 0 { self.watch(); }
    }

    fn lean_target(&self) -> (f32, f32) {
        if self.scene.parallax == 0.0 { return (0.0, 0.0); }
        self.pointer.map_or((0.0, 0.0), |(x, y)| ((x / self.scene.width * 2.0 - 1.0).clamp(-1.0, 1.0), (y / self.scene.height * 2.0 - 1.0).clamp(-1.0, 1.0)))
    }

    /// Seconds until something looks different, 0 = now, `None` = never by
    /// itself. A pointer that moves changes that.
    pub fn quiet_for(&self) -> Option<f32> {
        if !self.sparks.is_empty() || self.page_change.is_some() || self.lean != self.lean_target() { return Some(0.0); }
        self.bodies.iter().filter(|b| self.is_on_stage(b)).filter_map(|b| self.body_quiet_for(b)).min_by(f32::total_cmp)
    }

    // ------------------------------------------------------------ happenings

    /// What happened since the last call, for the rules. The last name in `who`
    /// is `#` and the number of the copy.
    pub fn take_happenings(&mut self) -> Vec<Happening> { std::mem::take(&mut self.happenings) }
    fn tell(&mut self, what: Happening) { if self.happenings.len() < 200 { self.happenings.push(what); } }
    pub fn who(&self, b: &Body) -> Vec<String> { who_of(&self.scene, b) }

    /// Looks for actors that meet or enter a zone, but only for what rules ask.
    fn watch(&mut self) {
        let first = !std::mem::replace(&mut self.watched, true);
        let mut now = HashSet::new();
        let mut news = vec![];
        let mut budget = 40_000usize;
        let triggers = self.scene.rules.iter().filter(|r| !r.off).flat_map(|r| &r.when);
        for (n, t) in triggers.enumerate() {
            match t {
                Trigger::Enters { actor, zone } => {
                    let Some(area) = self.area(zone) else { continue };
                    for b in self.bodies.iter().filter(|b| self.is_on_stage(b) && !b.is_in_hand() && self.means(actor, b.actor)) {
                        if !area.contains(b.x, b.y) { continue; }
                        now.insert((n, b.uid, 0));
                        if !self.touching.contains(&(n, b.uid, 0)) { news.push(Happening::Enters { who: self.who(b), zone: zone.clone() }); }
                    }
                }
                Trigger::Meets { actor, other } => {
                    let list = |name: &str| self.bodies.iter().filter(|b| self.is_on_stage(b) && self.means(name, b.actor)).collect::<Vec<_>>();
                    let (left, right) = (list(actor), list(other));
                    for a in &left {
                        for b in &right {
                            budget = budget.saturating_sub(1);
                            if budget == 0 || a.uid == b.uid || !a.touches(b) { continue; }
                            let key = (n, a.uid, b.uid);
                            // The other way round is the same meeting.
                            if !self.touching.contains(&key) && !now.contains(&(n, b.uid, a.uid)) { news.push(Happening::Meets { who: self.who(a), other: self.who(b) }); }
                            now.insert(key);
                        }
                    }
                }
                _ => {}
            }
        }
        self.touching = now;
        // Where things stand at the start is not news.
        if !first { for n in news { if !self.happenings.contains(&n) { self.tell(n); } } }
    }

    // ------------------------------------------------------------- questions

    pub fn page(&self) -> &str { &self.page }
    pub fn time(&self) -> f64 { self.time }
    pub fn bodies(&self) -> &[Body] { &self.bodies }
    pub fn body(&self, uid: u32) -> Option<&Body> { self.bodies.iter().find(|b| b.uid == uid) }
    pub fn actor(&self, b: &Body) -> &Actor { &self.scene.actors[b.actor] }
    /// Reacts to the pointer at all.
    pub fn is_interactive(&self) -> bool { self.live.contains(&true) }
    /// Something watches the pointer without being touched by it.
    pub fn follows_pointer(&self) -> bool {
        self.scene.interactive && (self.scene.parallax != 0.0 && self.scene.actors.iter().any(|a| a.depth != 0.0)
            || self.scene.actors.iter().flat_map(|a| &a.moves).any(|m| matches!(m, Move::Look { .. }) || matches!(m, Move::Follow { target, .. } | Move::Flee { target, .. } if target == "pointer")))
    }
    pub fn dances(&self) -> bool { self.scene.actors.iter().flat_map(|a| &a.moves).any(|m| matches!(m, Move::Dance { .. })) }

    fn is_on_page(&self, actor: usize) -> bool { self.scene.actors[actor].page.as_ref().is_none_or(|p| p.is_empty() || *p == self.page) }
    fn is_on_stage(&self, b: &Body) -> bool { self.is_on_page(b.actor) && b.is_shown() }

    // ---------------------------------------------------------------- memory

    /// Where things with `remember` were left.
    pub fn places(&self) -> Places {
        Places(self.bodies.iter().filter(|b| self.remembers(b)).filter_map(|b| Some((self.place_key(b), b.resting_place()?))).map(|(k, p)| (k, [p.0, p.1])).collect())
    }
    /// Something with `remember` was put down since the last call.
    pub fn take_places_changed(&mut self) -> bool { std::mem::take(&mut self.places_changed) }
    pub fn set_places(&mut self, places: &Places) {
        for i in 0..self.bodies.len() {
            let b = &self.bodies[i];
            if !self.remembers(b) { continue; }
            if let Some([x, y]) = places.0.get(&self.place_key(b)).filter(|p| p[0].is_finite() && p[1].is_finite()) {
                let at = (x.clamp(0.0, self.scene.width), y.clamp(0.0, self.scene.height));
                let b = &mut self.bodies[i];
                (b.x, b.y, b.home) = (at.0, at.1, at);
            }
        }
    }
    fn remembers(&self, b: &Body) -> bool { matches!(&self.scene.actors[b.actor].grab, Some(Grab { remember: true, .. })) && b.copy != body::SPAWNED }
    fn place_key(&self, b: &Body) -> String { let id = &self.scene.actors[b.actor].id; if b.copy == 0 { id.clone() } else { format!("{id}#{}", b.copy) } }

    /// Whether the binding in `Actor::visible` says yes. Told by the caller,
    /// who knows the live values. Before the first step there is no fading.
    pub fn set_visible(&mut self, actor: usize, visible: bool) {
        for b in self.bodies.iter_mut().filter(|b| b.actor == actor) {
            b.bound = visible;
            if b.age == 0.0 { b.alpha = if b.shown && visible { 1.0 } else { 0.0 }; }
        }
    }
}
