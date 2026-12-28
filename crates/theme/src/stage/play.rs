//! A stage together with its rules: the whole scene except pictures, sound and
//! opening things. The engine and the studio both run this.
use super::{Input, Places, Stage};
use crate::{binding::{DateTime, Lookup, Names, Template, Value}, rules::{from_json, Happening, Order, Rules, World}, scene::{Actor, Do, Scene}};
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::BTreeMap};

/// Kept after a restart, on this PC only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory { pub state: BTreeMap<String, serde_json::Value>, pub places: Places }

/// Knows what a scene wants to have remembered and what is written down already.
pub struct Keeper { remember: Vec<String>, saved: Memory }
impl Keeper {
    /// Puts things where they were left. Returns the values to start with too.
    pub fn new(scene: &Scene, stage: &mut Stage, memory: &Memory) -> (Self, BTreeMap<String, serde_json::Value>) {
        stage.set_places(&memory.places);
        let mut state = scene.state.clone();
        for name in &scene.remember { if let Some(v) = memory.state.get(name) { state.insert(name.clone(), v.clone()); } }
        (Self { remember: scene.remember.clone(), saved: memory.clone() }, state)
    }
    /// What to write down, if that changed since the last call.
    pub fn news(&mut self, stage: &mut Stage, state: &BTreeMap<String, serde_json::Value>) -> Option<Memory> {
        let state: BTreeMap<_, _> = self.remember.iter().filter_map(|n| Some((n.clone(), state.get(n)?.clone()))).collect();
        let places = if stage.take_places_changed() { stage.places() } else { self.saved.places.clone() };
        let now = Memory { state, places };
        (now != self.saved).then(|| { self.saved = now.clone(); now })
    }
}

/// Carries out orders on the stage and tells the rules what came of it, with
/// the open page. Returns what is left for others.
pub fn settle(stage: &mut Stage, mut orders: Vec<Order>, tell: &mut dyn FnMut(&Happening, &str) -> Vec<Order>) -> Vec<Order> {
    let mut outside = vec![];
    for _ in 0..ROUNDS {
        outside.extend(orders.drain(..).filter(|o| !stage.carry_out(&o.what, &o.by)));
        let news = stage.take_happenings();
        if news.is_empty() { break; }
        for what in news { orders.extend(tell(&what, stage.page())); }
    }
    outside
}

/// `Actor::visible`, parsed once.
pub fn condition(a: &Actor) -> Option<Template> { a.visible.as_deref().filter(|v| !v.trim().is_empty()).map(Template::parse_or_plain) }

pub struct Play { pub stage: Stage, pub rules: Rules, keeper: Keeper, visible: Vec<(usize, Template)> }

/// The world as the scene sees it: with its own page and `state.` values.
pub struct Inside<'a> { pub world: &'a dyn World, pub page: Option<String>, pub state: Option<&'a BTreeMap<String, serde_json::Value>> }
impl Lookup for Inside<'_> {
    fn get(&self, source: &str) -> Option<Value> {
        match (source.strip_prefix("state."), self.state) { (Some(name), Some(state)) => from_json(state.get(name)?), _ => self.world.get(source) }
    }
    fn now(&self) -> DateTime { self.world.now() }
    fn names(&self) -> Cow<'_, Names> { self.world.names() }
}
impl World for Inside<'_> {
    fn app_running(&self, app: &str) -> bool { self.world.app_running(app) }
    fn music_playing(&self) -> bool { self.world.music_playing() }
    fn full_screen(&self) -> bool { self.world.full_screen() }
    fn on_battery(&self) -> bool { self.world.on_battery() }
    fn page(&self) -> Option<String> { self.page.clone() }
    fn southern(&self) -> bool { self.world.southern() }
}

/// Rules may set each other off this often in one go.
const ROUNDS: usize = 16;

impl Play {
    /// `now` is any clock in seconds that only goes forward.
    pub fn new(scene: &Scene, memory: &Memory, seed: u32, now: f64, world: &dyn World) -> Self {
        let mut stage = Stage::new(scene, seed);
        let (keeper, state) = Keeper::new(scene, &mut stage, memory);
        let rules = Rules::new(&scene.rules, state, seed ^ 0x5bd1, now, &world.now());
        let visible = scene.actors.iter().enumerate().filter_map(|(i, a)| Some((i, condition(a)?))).collect();
        let mut play = Self { stage, rules, keeper, visible };
        play.look(world);
        play
    }

    /// Conditions of actors take over the live values.
    fn look(&mut self, world: &dyn World) {
        let seen = Inside { world, page: Some(self.stage.page().into()), state: Some(self.rules.state()) };
        for (actor, v) in &self.visible { self.stage.set_visible(*actor, v.is_on(&seen)); }
    }

    /// Moves the scene forward, does what is due, and returns what is left for
    /// others: sounds, music, actions, signals and changed values.
    pub fn advance(&mut self, seconds: f32, input: &Input, now: f64, world: &dyn World) -> Vec<Order> {
        self.stage.advance(seconds, input);
        let orders = self.rules.tick(now, &Inside { world, page: Some(self.stage.page().into()), state: None });
        self.settle(orders, now, world)
    }
    /// Something happened outside the stage, such as an app that opened.
    pub fn happen(&mut self, what: &Happening, now: f64, world: &dyn World) -> Vec<Order> {
        let orders = self.rules.happen(now, what, &Inside { world, page: Some(self.stage.page().into()), state: None });
        self.settle(orders, now, world)
    }
    pub fn values_changed(&mut self, now: f64, world: &dyn World) -> Vec<Order> {
        let orders = self.rules.values_changed(now, &Inside { world, page: Some(self.stage.page().into()), state: None });
        self.settle(orders, now, world)
    }
    pub fn set_state(&mut self, name: &str, value: serde_json::Value, now: f64, world: &dyn World) -> Vec<Order> {
        let orders = self.rules.set_state(name, value, now, &Inside { world, page: Some(self.stage.page().into()), state: None });
        self.settle(orders, now, world)
    }

    /// Carries out orders on the stage and tells the rules what came of it.
    pub fn settle(&mut self, orders: Vec<Order>, now: f64, world: &dyn World) -> Vec<Order> {
        let rules = &mut self.rules;
        let outside = settle(&mut self.stage, orders, &mut |what, page| rules.happen(now, what, &Inside { world, page: Some(page.into()), state: None }));
        self.look(world);
        outside
    }

    /// Seconds until something looks different or a rule is due.
    pub fn quiet_for(&self, now: f64, clock: &DateTime) -> Option<f32> {
        let rules = self.rules.due(now, clock).map(|at| (at - now).max(0.0) as f32);
        self.stage.quiet_for().into_iter().chain(rules).min_by(f32::total_cmp)
    }

    /// What to write down, if that changed since the last call.
    pub fn take_memory(&mut self) -> Option<Memory> { self.keeper.news(&mut self.stage, self.rules.state()) }
}

/// Changed values only concern texts that show them.
pub fn changes_values(o: &Order) -> bool { matches!(o.what, Do::Set { .. } | Do::Add { .. }) }
