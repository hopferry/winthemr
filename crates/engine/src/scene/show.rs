//! One running scene: the stage, its rules and script, the texts on it and
//! what it remembers. Several monitors can show the same one.
use super::{cards::{self, Card}, memory::Notebook, script::{SceneScript, Seen}};
use crate::{render::*, rules::RuleSet, sources::{self, audio::BANDS}, widgets::values::Sample};
use serde_json::Value as Json;
use std::{borrow::Cow, collections::{BTreeMap, BTreeSet}, rc::Rc, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use winthemr_theme::{binding::{DateTime, Lookup, Names, Refresh, Template, Value}, rules::{from_json, Happening, Order}, scene::{Do, Scene}, stage::{changes_values, light_at, settle, Input, Keeper, Memory, Stage, View}, Action};

/// Live values as texts on the stage see them. `prop.` means the same as
/// `state.` here, so widgets can be moved onto a stage as they are.
pub struct Around<'a> { pub rules: Option<&'a RuleSet>, pub state: &'a BTreeMap<String, Json>, pub names: &'a Names, pub now: DateTime }
impl Lookup for Around<'_> {
    fn get(&self, source: &str) -> Option<Value> {
        if let Some(name) = source.strip_prefix("state.").or(source.strip_prefix("prop.")) { return from_json(self.state.get(name)?); }
        // Pictures for the gallery show made-up readings.
        match self.rules { Some(r) => r.value(source), None => Sample { props: self.state }.get(source) }
    }
    fn now(&self) -> DateTime { self.now }
    fn names(&self) -> Cow<'_, Names> { Cow::Borrowed(self.names) }
}

/// What makes a scene more than a picture. The gallery does without.
pub struct Life { pub names: Names, pub notebook: Notebook, pub script: Option<SceneScript>, pub seed: u32 }

pub struct Show {
    pub stage: Stage,
    pub cards: Vec<Option<Card>>,
    /// The colour of the time of day.
    pub light: Option<[f32; 4]>,
    /// In stage units.
    pub pointer: Option<(f32, f32)>,
    pub bands: Option<[f32; BANDS]>,
    pub hears: bool,
    /// Changes with everything that could look different.
    pub version: u64,
    visible: Vec<Option<Template>>,
    rules: Option<Rc<RuleSet>>,
    state: BTreeMap<String, Json>,
    keeper: Keeper,
    wants: BTreeSet<String>,
    names: Names,
    script: Option<SceneScript>,
    notebook: Option<Notebook>,
    began: Instant,
    last: Option<Instant>,
    refresh: Refresh,
    second: i64,
    minute: i64,
    /// Texts need another look.
    stale: bool,
    silent: bool,
    /// The button on a card that is being pressed.
    aim: Option<(u32, Action)>,
}

/// A quiet scene still looks at itself this often.
const NAP: f32 = 20.0;

impl Show {
    pub fn new(scene: &Scene, theme: &ThemeCtx, life: Option<Life>) -> Self {
        let memory = life.as_ref().map_or_else(Memory::default, |l| l.notebook.read());
        let mut stage = Stage::new(scene, life.as_ref().map_or(7, |l| l.seed));
        let (keeper, state) = Keeper::new(scene, &mut stage, &memory);
        let scene = stage.scene.clone();
        let cards: Vec<_> = scene.actors.iter().map(Card::new).collect();
        let visible: Vec<_> = scene.actors.iter().map(cards::condition).collect();
        let hears = stage.dances() || cards.iter().flatten().any(Card::hears) || scene.weather.as_ref().is_some_and(|w| w.audio > 0.0);
        let refresh = cards.iter().flatten().map(|c| c.refresh).chain(visible.iter().flatten().map(|v| v.refresh())).fold(Refresh::Never, Refresh::max);
        let mut wants = BTreeSet::new();
        for c in cards.iter().flatten() { c.sources(&mut wants); }
        wants.extend(visible.iter().flatten().flat_map(|v| v.sources()).map(String::from));
        if let Some(s) = &scene.script { wants.extend(crate::widgets::script::sources_in(s)); }
        let (names, script, notebook) = match life { Some(l) => (l.names, l.script, Some(l.notebook)), None => Default::default() };
        if let Some(s) = &script { for name in s.names() { stage.listen_to(&name); } }
        let mut show = Self { stage, cards, light: None, pointer: None, bands: None, hears, version: 0, visible, rules: None, state, keeper, wants, names, script, notebook, began: Instant::now(), last: None,
            refresh, second: 0, minute: 0, stale: true, silent: true, aim: None };
        show.look(true);
        show.shine(theme);
        show
    }

    /// Rules start with the first frame, when every other part is there.
    fn begin(&mut self) -> Vec<Order> {
        if self.rules.is_some() { return vec![]; }
        let rules = Rc::new(RuleSet::new(super::OWNER, &self.stage.scene.rules, self.state.clone()));
        rules.want(self.wants.iter().cloned());
        rules.set_page(Some(self.stage.page().into()));
        if let Some(s) = &self.script { s.connect(rules.clone()); }
        self.rules = Some(rules);
        self.ask_script(&[], |s, seen| s.start(seen))
    }
    pub fn rules_id(&self) -> Option<u32> { self.rules.as_ref().map(|r| r.id()) }

    fn now(&self, now: Instant) -> f64 { now.saturating_duration_since(self.began).as_secs_f64() }
    pub fn time(&self) -> f32 { (self.stage.time() % 14_400.0) as f32 }

    /// Moves the scene on to `now`.
    pub fn update(&mut self, now: Instant, theme: &ThemeCtx, loudness: f32) {
        let left = self.begin();
        self.settle(left);
        let step = self.last.map_or(0.0, |l| now.saturating_duration_since(l).as_secs_f32());
        self.last = Some(now);
        self.silent = loudness < 0.004;
        let clock = sources::local_now();
        self.stage.advance(step, &Input { pointer: self.pointer, loudness, minute: (clock.hour * 60 + clock.minute) as f32 });
        self.settle(vec![]);
        let unix = clock.unix();
        let tick = std::mem::replace(&mut self.second, unix) != unix;
        let minute = std::mem::replace(&mut self.minute, unix / 60) != unix / 60;
        if tick && self.script.as_ref().is_some_and(SceneScript::ticks) { let orders = self.ask_script(&[], |s, seen| s.tick(seen)); self.settle(orders); }
        if self.stale || (tick && self.refresh >= Refresh::Second) || (minute && self.refresh > Refresh::Never) { self.look(tick); }
        if minute { self.shine(theme); }
        self.remember();
        self.version += 1;
    }
    fn remember(&mut self) { if let Some(m) = self.keeper.news(&mut self.stage, &self.state) { if let Some(n) = &mut self.notebook { n.note(m); } } }
    /// Writes everything down and stops remembering.
    pub fn close_notebook(&mut self) { self.remember(); self.notebook = None; }

    /// Nobody can see it. It goes on from here later and does not catch up.
    pub fn pause(&mut self) {
        if self.last.take().is_none() { return; }
        self.stage.cancel();
        self.stage.hover(None);
        if let Some(r) = &self.rules { r.pause(true); }
    }
    pub fn resume(&mut self) { if self.last.is_none() { self.stale = true; if let Some(r) = &self.rules { r.pause(false); } } }

    /// Lets a picture for the gallery get going before it is taken.
    pub fn warm_up(&mut self, seconds: f32) { self.stage.advance(seconds, &Input { minute: 720.0, loudness: 0.35, ..Default::default() }); }
    /// The same scene after a change in the studio.
    pub fn go_on_from(&mut self, old: &Show) { self.stage.go_on_from(&old.stage); }

    // ----------------------------------------------------- rules and script

    /// The rules did something by themselves, or because of the PC.
    pub fn receive(&mut self, orders: Vec<Order>) { self.settle(orders); }
    pub fn values_changed(&mut self) { self.stale = true; }

    /// Carries out orders and everything that follows from them. Sounds and
    /// actions are already on their way when orders get here.
    fn settle(&mut self, mut orders: Vec<Order>) {
        // A script may answer what it caused; a few times is plenty.
        for _ in 0..4 {
            if orders.iter().any(changes_values) { self.values(); }
            let page = self.stage.page().to_string();
            let mut heard: Vec<Happening> = orders.iter().filter_map(|o| match &o.what { Do::Signal { name } => Some(Happening::signal(name)), _ => None }).collect();
            let rules = &self.rules;
            let left = settle(&mut self.stage, orders, &mut |what, page| {
                heard.push(what.clone());
                let Some(r) = rules else { return vec![] };
                r.set_page(Some(page.into()));
                r.happen(what)
            });
            if let Some(r) = rules { if self.stage.page() != page { r.set_page(Some(self.stage.page().into())); } }
            if left.iter().any(changes_values) { self.values(); }
            if heard.is_empty() || self.script.is_none() { return; }
            orders = self.ask_script(&heard, |s, seen| for h in &heard { s.happen(h, seen.clone()); });
            if orders.is_empty() { return; }
        }
    }
    fn values(&mut self) { if let Some(r) = &self.rules { self.state = r.state(); } self.stale = true; }

    /// Runs the script and returns what it wants from the stage.
    fn ask_script(&mut self, heard: &[Happening], run: impl FnOnce(&mut SceneScript, Seen)) -> Vec<Order> {
        let Some(mut script) = self.script.take() else { return vec![] };
        let by = heard.last().map(Happening::who).unwrap_or_default().to_vec();
        run(&mut script, Seen::new(&self.stage, self.pointer, &self.state));
        let mut orders = script.take_orders(by);
        if let Some(r) = &self.rules {
            for (name, value) in script.changes(&self.state) { orders.extend(r.set_state(&name, value)); self.stale = true; }
            // Signals are for the rules.
            let signals: Vec<_> = orders.extract_if(.., |o| matches!(o.what, Do::Signal { .. })).collect();
            for s in signals { if let Do::Signal { name } = &s.what { orders.extend(r.happen(&Happening::signal(name))); } }
        }
        self.script = Some(script);
        if self.stale { self.values(); }
        orders
    }
    pub fn script(&mut self) -> Option<&mut SceneScript> { self.script.as_mut() }
    /// What a finished download gave the script.
    pub fn fetched(&mut self, callback: String, body: String) { let orders = self.ask_script(&[], |s, seen| s.fetched(callback, body, seen)); self.settle(orders); }

    // --------------------------------------------------------------- picture

    /// Texts and conditions take over the live values.
    fn look(&mut self, tick: bool) {
        self.stale = false;
        let around = Around { rules: self.rules.as_deref(), state: &self.state, names: &self.names, now: sources::local_now() };
        for c in self.cards.iter_mut().flatten() { c.update(&around, tick); }
        for (i, v) in self.visible.iter().enumerate() { if let Some(v) = v { self.stage.set_visible(i, v.is_on(&around)); } }
    }
    fn shine(&mut self, theme: &ThemeCtx) {
        let clock = sources::local_now();
        self.light = light_at(&self.stage.scene.light, (clock.hour * 60 + clock.minute) as f32, |c| theme.rgba(c)).filter(|l| l[3] > 0.002);
    }

    fn is_hovered(&self, actor: usize) -> bool { self.stage.hovered().and_then(|u| self.stage.body(u)).is_some_and(|b| b.actor == actor) }
    /// Until it has to be drawn again; zero = keeps moving.
    pub fn quiet_for(&self) -> Option<Duration> {
        if self.stage.scene.weather.is_some() || self.stage.pressed().is_some() || (self.hears && !self.silent) || self.stale { return Some(Duration::ZERO); }
        if self.cards.iter().enumerate().any(|(i, c)| c.as_ref().is_some_and(|c| c.moves(self.is_hovered(i)))) { return Some(Duration::ZERO); }
        let mut soon = self.stage.quiet_for().map(|s| Duration::from_secs_f32(s.clamp(0.0, NAP)));
        let mut at = |d: Duration| soon = Some(soon.map_or(d, |s| s.min(d)));
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let until = |step: u64| Duration::from_millis(step - ms % step + 4);
        if self.refresh >= Refresh::Second || self.script.as_ref().is_some_and(SceneScript::ticks) { at(until(1000)); }
        else if self.refresh > Refresh::Never || self.stage.scene.light.len() > 1 { at(until(60_000)); }
        // Nobody tells us when silence ends.
        if self.hears { at(Duration::from_millis(400)); }
        soon
    }

    // --------------------------------------------------------------- pointer

    pub fn is_playable(&self) -> bool { self.stage.is_interactive() || self.stage.follows_pointer() }
    /// What reacts to the pointer at a place in stage units.
    pub fn hit(&self, at: (f32, f32), solid: impl Fn(&View, f32, f32) -> bool) -> Option<u32> {
        self.stage.at(at, |v, u, w| match &self.cards[v.actor] {
            Some(card) => { let a = &self.stage.scene.actors[v.actor]; card.is_solid(u * a.width, w * a.height) }
            None => solid(v, u, w),
        })
    }
    fn button_under(&self, uid: u32, at: (f32, f32)) -> Option<Action> {
        let (v, u, w) = self.stage.boxes_at(at).into_iter().find(|b| b.0.uid == uid)?;
        let a = &self.stage.scene.actors[v.actor];
        self.cards[v.actor].as_ref()?.action_at(u * a.width, w * a.height)
    }
    pub fn press(&mut self, uid: u32, at: (f32, f32), now: Instant) {
        self.aim = self.button_under(uid, at).map(|a| (uid, a));
        self.stage.press(uid, at, self.now(now));
    }
    pub fn drag(&mut self, at: (f32, f32), now: Instant, slop: f32) { self.stage.drag(at, self.now(now), slop); }
    /// Lets go. Returns what a click on a button or shortcut does.
    pub fn release(&mut self, at: (f32, f32), now: Instant) -> Option<Action> {
        let held = self.stage.pressed().and_then(|u| self.stage.body(u)).is_some_and(|b| b.is_in_hand());
        let aim = self.aim.take().filter(|(uid, a)| !held && self.button_under(*uid, at).as_ref() == Some(a));
        self.stage.release(at, self.now(now));
        aim.map(|a| a.1)
    }

    pub fn write_memory(&mut self, now: Instant) -> Option<Instant> { self.notebook.as_mut()?.write(now) }
    pub fn has_launcher(&self) -> bool { self.cards.iter().flatten().any(Card::has_launcher) }
    /// Icons of shortcuts have arrived.
    pub fn icons_changed(&mut self) { for c in self.cards.iter_mut().flatten().filter(|c| c.has_launcher()) { c.version += 1; } }
}
