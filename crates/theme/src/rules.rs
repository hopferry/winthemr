//! The rule engine: *when* this, *if* that, *do* these things. Pure logic, so
//! theme rules, scenes and the studio all behave the same.
//!
//! ```ignore
//! let mut rules = Rules::new(&theme.rules, state, seed, now, &clock);
//! for order in rules.happen(now, &Happening::click("duck", &["animal"]), &world) { ... }
//! // Sleep until `rules.due(now, &clock)`, then:
//! for order in rules.tick(now, &world) { ... }
//! ```
//!
//! - `now` is any clock in seconds that only goes forward. Wall time comes from
//!   `World::now`.
//! - An [`Order`] is one thing to carry out. Bindings in it are already filled
//!   in, one sound is already picked, and `by` names what set it off.
//! - `Set`, `Add` and `Signal` have been done here already. They are still
//!   returned, so the caller can redraw or tell others.
//! - After a live value changed, call `values_changed` for `Becomes`.
//! - `needs` says which events, values and facts these rules use; nothing else
//!   has to be watched.
//!
//! Chance comes from [`Random`] (mulberry32), which is a few lines in any
//! language. Test cases for other implementations: `tests/rule-cases.json`.
use crate::{binding::{self, DateTime, Lookup, Part, Template}, scene::{Condition, Do, Rule, Trigger}};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::{borrow::Cow, collections::{BTreeMap, BTreeSet, VecDeque}};

/// Every event `Trigger::System` knows, and what it means.
pub const EVENTS: &[(&str, &str)] = &[
    ("themeStart", "This theme appears, also after signing in"),
    ("themeChange", "You switch to this theme from another one"),
    ("signIn", "You sign in to Windows"),
    ("lock", "The PC is locked"),
    ("unlock", "The PC is unlocked"),
    ("sleep", "The PC goes to sleep"),
    ("wake", "The PC wakes up"),
    ("appOpen", "An app opens its first window"),
    ("appClose", "An app closes its last window"),
    ("windowFocus", "You switch to another window"),
    ("windowMinimize", "A window is minimised"),
    ("windowMaximize", "A window is maximised"),
    ("windowRestore", "A window comes back to its normal size"),
    ("startOpen", "The Start menu opens"),
    ("startClose", "The Start menu closes"),
    ("dockClick", "You click something in the dock"),
    ("dockHover", "The pointer reaches another dock icon"),
    ("widgetClick", "You click a widget"),
    ("volumeChange", "The volume changes"),
    ("chargerOn", "The charger is plugged in"),
    ("chargerOff", "The charger is unplugged"),
    ("batteryLow", "The battery falls to 20%"),
    ("batteryFull", "The battery is full"),
    ("networkOn", "The internet connection is back"),
    ("networkOff", "The internet connection is lost"),
    ("deviceOn", "A USB device or drive is connected"),
    ("deviceOff", "A USB device or drive is removed"),
    ("musicStart", "Music or video starts in an app"),
    ("musicStop", "Music or video stops"),
    ("trackChange", "The next song starts"),
    ("recycleBin", "The Recycle Bin is emptied"),
    ("idle", "Nobody touched the PC for five minutes"),
    ("idleEnd", "Somebody is back"),
    ("gameStart", "A game comes to the front"),
    ("gameEnd", "A game closes"),
    ("beat", "A beat in whatever is playing"),
];
/// Events the model names but Windows does not offer reliably. A sound pack
/// covers notifications, because Windows plays those sounds itself.
pub const UNAVAILABLE: &[&str] = &["notification"];

/// Signals may set off signals this many times in a row.
const DEEPEST: u32 = 8;
/// One rule may run this often within a second.
const BURST: u32 = 25;
const MOST_WAITING: usize = 400;
/// Live values need a moment before "starts to match" means anything.
const SETTLE: f64 = 3.0;
/// A clock time is missed, not late, after this many seconds (sleep).
const LATE: i64 = 60;

// ---------------------------------------------------------------- what happens

/// Something that just happened. `who` holds an actor's id and then its tags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Happening {
    Click { who: Vec<String> }, DoubleClick { who: Vec<String> },
    HoverStart { who: Vec<String> }, HoverEnd { who: Vec<String> },
    Grabbed { who: Vec<String> },
    /// `on`: the names of everything it was dropped on: zones, actors, tags.
    Dropped { who: Vec<String>, #[serde(default)] on: Vec<String> },
    Landed { who: Vec<String> },
    Meets { who: Vec<String>, other: Vec<String> },
    Enters { who: Vec<String>, zone: String },
    PageOpened { page: String },
    System { event: String, #[serde(default)] app: Option<String> },
    Signal { name: String },
}

fn names(id: &str, tags: &[impl AsRef<str>]) -> Vec<String> { std::iter::once(id).chain(tags.iter().map(AsRef::as_ref)).map(String::from).collect() }

impl Happening {
    pub fn click(id: &str, tags: &[impl AsRef<str>]) -> Self { Self::Click { who: names(id, tags) } }
    pub fn system(event: &str) -> Self { Self::System { event: event.into(), app: None } }
    pub fn app(event: &str, app: &str) -> Self { Self::System { event: event.into(), app: Some(app.into()) } }
    pub fn signal(name: &str) -> Self { Self::Signal { name: name.into() } }

    /// Who did it: id, then tags.
    pub fn who(&self) -> &[String] {
        match self {
            Self::Click { who } | Self::DoubleClick { who } | Self::HoverStart { who } | Self::HoverEnd { who } | Self::Grabbed { who }
            | Self::Dropped { who, .. } | Self::Landed { who } | Self::Meets { who, .. } | Self::Enters { who, .. } => who,
            _ => &[],
        }
    }

    pub fn sets_off(&self, trigger: &Trigger) -> bool {
        let has = |list: &[String], name: &str| list.iter().any(|n| n == name);
        match (self, trigger) {
            (Self::Click { who }, Trigger::Click { actor }) | (Self::DoubleClick { who }, Trigger::DoubleClick { actor })
            | (Self::HoverStart { who }, Trigger::HoverStart { actor }) | (Self::HoverEnd { who }, Trigger::HoverEnd { actor })
            | (Self::Grabbed { who }, Trigger::Grabbed { actor }) | (Self::Landed { who }, Trigger::Landed { actor }) => has(who, actor),
            (Self::Dropped { who, on }, Trigger::Dropped { actor, on: wanted }) => has(who, actor) && wanted.as_ref().is_none_or(|w| has(on, w)),
            // It takes two to meet, so either may be named first.
            (Self::Meets { who, other }, Trigger::Meets { actor, other: second }) => (has(who, actor) && has(other, second)) || (has(other, actor) && has(who, second)),
            (Self::Enters { who, zone }, Trigger::Enters { actor, zone: wanted }) => has(who, actor) && zone == wanted,
            (Self::PageOpened { page }, Trigger::PageOpened { page: wanted }) => page == wanted,
            (Self::System { event, app }, Trigger::System { event: wanted, app: only }) => event == wanted
                && only.as_ref().filter(|o| !o.trim().is_empty()).is_none_or(|o| app.as_ref().is_some_and(|a| same_app(a, o))),
            (Self::Signal { name }, Trigger::Signal { name: wanted }) => name == wanted,
            _ => false,
        }
    }
}

/// `C:\Windows\notepad.exe`, `Notepad.exe` and `notepad` are the same app.
pub fn same_app(a: &str, b: &str) -> bool {
    let plain = |s: &str| { let s = s.trim().rsplit(['\\', '/']).next().unwrap_or("").to_lowercase(); s.strip_suffix(".exe").map(String::from).unwrap_or(s) };
    plain(a) == plain(b)
}

// ------------------------------------------------------------------- the world

/// What conditions ask about. Values come through `Lookup`.
pub trait World: Lookup {
    fn app_running(&self, _app: &str) -> bool { false }
    /// Other apps are playing sound; our own music does not count.
    fn music_playing(&self) -> bool { false }
    fn full_screen(&self) -> bool { false }
    fn on_battery(&self) -> bool { false }
    fn page(&self) -> Option<String> { None }
    /// Seasons are the other way round there.
    fn southern(&self) -> bool { false }
}

/// The world as these rules see it: with their own `state.` values.
struct Seen<'a> { world: &'a dyn World, state: &'a BTreeMap<String, Json> }
impl Lookup for Seen<'_> {
    fn get(&self, source: &str) -> Option<binding::Value> {
        match source.strip_prefix("state.").and_then(|name| self.state.get(name)) { Some(v) => from_json(v), None => self.world.get(source) }
    }
    fn now(&self) -> DateTime { self.world.now() }
    fn names(&self) -> Cow<'_, binding::Names> { self.world.names() }
}

/// For `Lookup` implementations that answer `state.` themselves.
pub fn from_json(v: &Json) -> Option<binding::Value> {
    match v {
        Json::Bool(b) => Some(binding::Value::Bool(*b)),
        Json::Number(n) => n.as_f64().map(binding::Value::Number),
        Json::String(s) => Some(binding::Value::Text(s.clone())),
        _ => None,
    }
}

/// Whether a condition is true now. Also for playlists.
pub fn holds(condition: &Condition, world: &dyn World) -> bool { check(condition, world, world) }

fn check(condition: &Condition, world: &dyn World, values: &dyn Lookup) -> bool {
    match condition {
        Condition::Between { from, to } => between(from, to, &world.now()),
        Condition::Days { days } => days.iter().any(|d| day_name(world.now().weekday()) == d.to_lowercase()),
        Condition::Season { is } => season(world.now().month, world.southern()) == is.to_lowercase(),
        Condition::Value { value, is, to } => compare(read(value, values).as_ref(), is, to),
        Condition::AppRunning { app } => world.app_running(app),
        Condition::MusicPlaying => world.music_playing(),
        Condition::FullScreen => world.full_screen(),
        Condition::OnBattery => world.on_battery(),
        Condition::Page { page } => world.page().as_deref() == Some(page),
        Condition::Not { not } => !check(not, world, values),
        Condition::Any { any } => any.iter().any(|c| check(c, world, values)),
    }
}

/// "HH:mm" to minutes since midnight.
pub fn minutes(text: &str) -> Option<u32> {
    let (h, m) = text.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// From `from` up to but not including `to`, also over midnight. The same time
/// twice means all day; an unreadable time means never.
pub fn between(from: &str, to: &str, now: &DateTime) -> bool {
    let (Some(from), Some(to)) = (minutes(from), minutes(to)) else { return false };
    let at = now.hour * 60 + now.minute;
    if from == to { true } else if from < to { (from..to).contains(&at) } else { at >= from || at < to }
}

fn day_name(day: usize) -> &'static str { ["mon", "tue", "wed", "thu", "fri", "sat", "sun"][day % 7] }
fn season(month: u32, southern: bool) -> &'static str {
    let quarter = (month % 12 / 3 + if southern { 2 } else { 0 }) % 4;
    ["winter", "spring", "summer", "autumn"][quarter as usize]
}

/// `cpu.percent`, `state.eggs`, `!media.playing` or a whole `{text}`.
fn parse(value: &str) -> Template { Template::parse_or_plain(&if value.contains('{') { value.to_string() } else { format!("{{{value}}}") }) }
fn read(value: &str, values: &dyn Lookup) -> Option<binding::Value> { evaluate(&parse(value), values) }
fn evaluate(template: &Template, values: &dyn Lookup) -> Option<binding::Value> {
    match template.parts.as_slice() {
        [Part::Binding(b)] if b.format.is_none() => b.value(values),
        [Part::Text(_)] => None,
        _ => Some(binding::Value::Text(template.render(values))),
    }
}

fn compare(value: Option<&binding::Value>, is: &str, to: &Json) -> bool {
    use binding::Value;
    let Some(value) = value else { return match is { "=" | "==" | "" => to.is_null(), "!=" => !to.is_null(), _ => false } };
    let number = match value {
        Value::Number(n) | Value::Duration(n) => Some(*n),
        Value::Text(t) => t.trim().parse().ok(),
        Value::Bool(_) | Value::Time(_) => None,
    };
    let wanted = match to { Json::Number(n) => n.as_f64(), Json::String(s) => s.trim().parse().ok(), _ => None };
    if let (Some(a), Some(b)) = (number, wanted) {
        return match is { "=" | "==" | "" => (a - b).abs() < 1e-6, "!=" => (a - b).abs() >= 1e-6, "<" => a < b, ">" => a > b, "<=" => a <= b, ">=" => a >= b, _ => false };
    }
    let equal = match (value, to) {
        (Value::Bool(a), Json::Bool(b)) => a == b,
        (Value::Bool(a), Json::Number(n)) => n.as_f64() == Some(f64::from(u8::from(*a))),
        (Value::Bool(a), Json::String(s)) => s.eq_ignore_ascii_case(if *a { "true" } else { "false" }),
        (Value::Text(a), Json::String(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => false,
    };
    match is { "=" | "==" | "" => equal, "!=" => !equal, _ => false }
}

// --------------------------------------------------------------------- random

/// mulberry32: the same numbers in Rust and JavaScript.
#[derive(Debug, Clone)]
pub struct Random(u32);
impl Random {
    pub fn new(seed: u32) -> Self { Self(seed) }
    /// 0..1, never 1.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(self.0 | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
    pub fn below(&mut self, n: usize) -> usize { ((self.next() * n as f64) as usize).min(n.saturating_sub(1)) }
    /// One of `n`, but not `last` again when there are at least three.
    pub fn pick(&mut self, n: usize, last: Option<usize>) -> usize {
        match last.filter(|l| n >= 3 && *l < n) {
            Some(last) => { let i = self.below(n - 1); if i >= last { i + 1 } else { i } }
            None => self.below(n),
        }
    }
}

// ---------------------------------------------------------------------- rules

/// One thing to carry out.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    /// Number of the rule.
    pub rule: usize,
    /// Id and tags of the actor that set it off, if one did. When `what` names
    /// one of these, only that copy is meant.
    pub by: Vec<String>,
    pub what: Do,
    /// For sounds: how fast to play, 1 = as recorded.
    pub pitch: f32,
    /// Seconds behind plan, for example because the PC slept.
    pub late: f64,
}

/// What a set of rules has to be told.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Needs {
    /// `Trigger::System` events.
    pub events: BTreeSet<String>,
    /// Live values, for `Lookup::get`.
    pub sources: BTreeSet<String>,
    pub music_playing: bool,
    pub full_screen: bool,
    pub apps_running: bool,
    pub on_battery: bool,
}
impl Needs {
    pub fn add_conditions<'a>(&mut self, conditions: impl IntoIterator<Item = &'a Condition>) {
        for c in conditions {
            match c {
                Condition::Value { value, .. } => self.add_value(value),
                Condition::AppRunning { .. } => self.apps_running = true,
                Condition::MusicPlaying => self.music_playing = true,
                Condition::FullScreen => self.full_screen = true,
                Condition::OnBattery => self.on_battery = true,
                Condition::Not { not } => self.add_conditions([&**not]),
                Condition::Any { any } => self.add_conditions(any),
                Condition::Between { .. } | Condition::Days { .. } | Condition::Season { .. } | Condition::Page { .. } => {}
            }
        }
    }
    fn add_value(&mut self, value: &str) { self.sources.extend(parse(value).sources().filter(|s| !s.starts_with("state.")).map(String::from)); }
    fn add_text(&mut self, text: &str) { if text.contains('{') { self.add_value(text); } }
    pub fn merge(&mut self, other: Needs) {
        self.events.extend(other.events);
        self.sources.extend(other.sources);
        self.music_playing |= other.music_playing;
        self.full_screen |= other.full_screen;
        self.apps_running |= other.apps_running;
        self.on_battery |= other.on_battery;
    }
}

/// Seconds until the clock can change what these conditions say. `None` when
/// they do not look at the clock.
pub fn next_clock_change<'a>(conditions: impl IntoIterator<Item = &'a Condition>, now: &DateTime) -> Option<f64> {
    let at = f64::from(now.second_of_day());
    let until = |minute: u32| { let left = f64::from(minute * 60) - at; if left > 0.0 { left } else { left + 86_400.0 } };
    conditions.into_iter().filter_map(|c| match c {
        Condition::Between { from, to } => [from, to].into_iter().filter_map(|t| minutes(t)).map(until).min_by(f64::total_cmp),
        Condition::Days { .. } | Condition::Season { .. } => Some(until(0)),
        Condition::Not { not } => next_clock_change([&**not], now),
        Condition::Any { any } => next_clock_change(any, now),
        _ => None,
    }).min_by(f64::total_cmp)
}

struct Armed {
    rule: Rule,
    /// Not again before this time.
    ready: f64,
    last_step: Option<usize>,
    last_sound: Vec<Option<usize>>,
    /// Per trigger: when an `Every` is due, and whether a `Becomes` matched.
    every: Vec<Option<f64>>,
    becomes: Vec<Option<(Template, bool)>>,
    /// Second in which it ran, and how often.
    burst: (f64, u32),
}

struct Waiting { at: f64, rule: usize, step: usize, by: Vec<String> }

/// A set of rules that is running.
pub struct Rules {
    armed: Vec<Armed>,
    state: BTreeMap<String, Json>,
    random: Random,
    waiting: Vec<Waiting>,
    /// Local seconds up to which clock times have been looked at.
    wall: i64,
    began: f64,
    runaway: Vec<usize>,
}

enum Cause { Event(Happening), Rule(usize) }
type Queue = VecDeque<(Cause, u32)>;

impl Rules {
    pub fn new(rules: &[Rule], state: BTreeMap<String, Json>, seed: u32, now: f64, clock: &DateTime) -> Self {
        let mut random = Random::new(seed);
        let armed = rules.iter().map(|rule| Armed {
            ready: f64::NEG_INFINITY, last_step: None, last_sound: vec![None; rule.run.len()], burst: (now, 0),
            every: rule.when.iter().map(|t| match t { Trigger::Every { seconds, vary } if !rule.off => Some(now + pause(*seconds, *vary, &mut random)), _ => None }).collect(),
            becomes: rule.when.iter().map(|t| match t { Trigger::Becomes { value, .. } if !rule.off => Some((parse(value), false)), _ => None }).collect(),
            rule: rule.clone(),
        }).collect();
        let mut new = Self { armed, state, random, waiting: vec![], wall: local(clock), began: now, runaway: vec![] };
        // State is known from the start, so what matches already is not news.
        for i in 0..new.armed.len() { for t in 0..new.armed[i].becomes.len() { new.recheck_state(i, t, clock); } }
        new
    }

    fn recheck_state(&mut self, i: usize, t: usize, clock: &DateTime) {
        struct Nothing(DateTime);
        impl Lookup for Nothing { fn get(&self, _: &str) -> Option<binding::Value> { None } fn now(&self) -> DateTime { self.0 } }
        impl World for Nothing {}
        let armed = &mut self.armed[i];
        if let (Some((template, was)), Trigger::Becomes { is, to, .. }) = (&mut armed.becomes[t], &armed.rule.when[t]) {
            if on_state(template) { *was = compare(evaluate(template, &Seen { world: &Nothing(*clock), state: &self.state }).as_ref(), is, to); }
        }
    }

    pub fn needs(&self) -> Needs {
        let mut needs = Needs::default();
        for rule in self.armed.iter().map(|a| &a.rule).filter(|r| !r.off) {
            for t in &rule.when {
                match t {
                    Trigger::System { event, .. } => { needs.events.insert(event.clone()); }
                    Trigger::Becomes { value, .. } => needs.add_value(value),
                    _ => {}
                }
            }
            needs.add_conditions(&rule.only_if);
            for s in &rule.run {
                match &s.what {
                    Do::Say { text, .. } => needs.add_text(text),
                    Do::Set { to: Json::String(text), .. } => needs.add_text(text),
                    _ => {}
                }
            }
        }
        needs
    }

    pub fn state(&self) -> &BTreeMap<String, Json> { &self.state }
    /// For scripts and saved values. Returns what rules do about it.
    pub fn set_state(&mut self, name: &str, value: Json, now: f64, world: &dyn World) -> Vec<Order> {
        if self.state.get(name) == Some(&value) { return vec![]; }
        self.state.insert(name.into(), value);
        let mut queue = Queue::new();
        self.becomes(now, world, true, 0, &mut queue);
        self.work(now, world, queue, vec![])
    }

    /// Rules that were stopped because they kept setting themselves off.
    pub fn take_runaway(&mut self) -> Vec<String> {
        std::mem::take(&mut self.runaway).into_iter().map(|i| { let n = &self.armed[i].rule.name; if n.is_empty() { format!("Rule {}", i + 1) } else { n.clone() } }).collect()
    }

    /// Tells the rules what just happened.
    pub fn happen(&mut self, now: f64, what: &Happening, world: &dyn World) -> Vec<Order> {
        self.work(now, world, Queue::from([(Cause::Event(what.clone()), 0)]), vec![])
    }

    /// Live values may have changed.
    pub fn values_changed(&mut self, now: f64, world: &dyn World) -> Vec<Order> {
        let mut queue = Queue::new();
        self.becomes(now, world, false, 0, &mut queue);
        self.work(now, world, queue, vec![])
    }

    /// Does what is due: delayed steps, `Every`, `At` and `Hour`.
    pub fn tick(&mut self, now: f64, world: &dyn World) -> Vec<Order> {
        let mut out = vec![];
        let mut queue = Queue::new();
        let mut due: Vec<Waiting> = vec![];
        let mut i = 0;
        while i < self.waiting.len() { if self.waiting[i].at <= now { due.push(self.waiting.remove(i)); } else { i += 1; } }
        due.sort_by(|a, b| a.at.total_cmp(&b.at));
        for w in due { self.perform(w.rule, w.step, &w.by, now, now - w.at, world, 0, &mut queue, &mut out); }
        for (i, a) in self.armed.iter_mut().enumerate() {
            for (t, at) in a.every.iter_mut().enumerate() {
                if let (Some(at), Trigger::Every { seconds, vary }) = (at, &a.rule.when[t]) {
                    if *at <= now { *at = now + pause(*seconds, *vary, &mut self.random); queue.push_back((Cause::Rule(i), 0)); }
                }
            }
        }
        let wall = local(&world.now());
        // A clock that is set back a little must not strike twice.
        if wall > self.wall || self.wall - wall > 120 {
            let was = std::mem::replace(&mut self.wall, wall);
            for (i, a) in self.armed.iter().enumerate().filter(|(_, a)| !a.rule.off) {
                let struck = a.rule.when.iter().filter_map(|t| match t { Trigger::Hour => Some((3600, 0)), Trigger::At { time } => minutes(time).map(|m| (86_400, i64::from(m) * 60)), _ => None })
                    .any(|(every, offset)| { let last = (wall - offset).div_euclid(every) * every + offset; last > was && wall - last < LATE });
                if struck { queue.push_back((Cause::Rule(i), 0)); }
            }
        }
        self.work(now, world, queue, out)
    }

    /// When `tick` has something to do, on the same clock as `now`.
    pub fn due(&self, now: f64, clock: &DateTime) -> Option<f64> {
        let wall = local(clock).max(self.wall);
        let strikes = self.armed.iter().filter(|a| !a.rule.off).flat_map(|a| &a.rule.when).filter_map(|t| match t {
            Trigger::Hour => Some((3600, 0)),
            Trigger::At { time } => minutes(time).map(|m| (86_400, i64::from(m) * 60)),
            _ => None,
        }).map(|(every, offset)| now + (every - (wall - offset).rem_euclid(every)) as f64);
        self.waiting.iter().map(|w| w.at).chain(self.armed.iter().flat_map(|a| a.every.iter().flatten().copied())).chain(strikes).min_by(f64::total_cmp)
    }

    fn becomes(&mut self, now: f64, world: &dyn World, state_only: bool, depth: u32, queue: &mut Queue) {
        let settled = now - self.began >= SETTLE;
        for (i, a) in self.armed.iter_mut().enumerate() {
            let mut starts = false;
            for (t, slot) in a.becomes.iter_mut().enumerate() {
                let (Some((template, was)), Trigger::Becomes { is, to, .. }) = (slot, &a.rule.when[t]) else { continue };
                let own = on_state(template);
                if state_only && !own { continue; }
                let matches = compare(evaluate(template, &Seen { world, state: &self.state }).as_ref(), is, to);
                starts |= !std::mem::replace(was, matches) && matches && (own || settled);
            }
            if starts { queue.push_back((Cause::Rule(i), depth)); }
        }
    }

    /// Works through causes until nothing new follows.
    fn work(&mut self, now: f64, world: &dyn World, mut queue: Queue, mut out: Vec<Order>) -> Vec<Order> {
        while let Some((cause, depth)) = queue.pop_front() {
            match cause {
                Cause::Rule(i) => self.fire(i, &[], now, world, depth, &mut queue, &mut out),
                Cause::Event(what) => for i in 0..self.armed.len() {
                    if self.armed[i].rule.when.iter().any(|t| what.sets_off(t)) { self.fire(i, what.who(), now, world, depth, &mut queue, &mut out); }
                },
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn fire(&mut self, i: usize, by: &[String], now: f64, world: &dyn World, depth: u32, queue: &mut Queue, out: &mut Vec<Order>) {
        let a = &mut self.armed[i];
        if a.rule.off || now < a.ready || a.rule.run.is_empty() { return; }
        if !a.rule.only_if.iter().all(|c| check(c, world, &Seen { world, state: &self.state })) { return; }
        if a.rule.chance < 1.0 && self.random.next() >= f64::from(a.rule.chance) { return; }
        if now - a.burst.0 >= 1.0 { a.burst = (now, 0); }
        a.burst.1 += 1;
        if depth > DEEPEST || a.burst.1 > BURST {
            if !self.runaway.contains(&i) { self.runaway.push(i); }
            return;
        }
        a.ready = now + f64::from(a.rule.cooldown.max(0.0));
        let steps = if a.rule.pick_one {
            let step = self.random.pick(a.rule.run.len(), a.last_step);
            a.last_step = Some(step);
            step..step + 1
        } else { 0..a.rule.run.len() };
        for step in steps {
            let after = f64::from(self.armed[i].rule.run[step].after);
            if after > 0.0 {
                if self.waiting.len() < MOST_WAITING { self.waiting.push(Waiting { at: now + after, rule: i, step, by: by.to_vec() }); }
            } else { self.perform(i, step, by, now, 0.0, world, depth, queue, out); }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn perform(&mut self, i: usize, step: usize, by: &[String], now: f64, late: f64, world: &dyn World, depth: u32, queue: &mut Queue, out: &mut Vec<Order>) {
        let a = &mut self.armed[i];
        let mut pitch = 1.0;
        let what = match &a.rule.run[step].what {
            Do::Nothing => return,
            Do::Sound { sounds, volume, vary } => {
                if sounds.is_empty() { return; }
                let pick = self.random.pick(sounds.len(), a.last_sound[step]);
                a.last_sound[step] = Some(pick);
                if *vary > 0.0 { pitch = (1.0 + (self.random.next() * 2.0 - 1.0) * f64::from(vary.min(0.9))) as f32; }
                Do::Sound { sounds: vec![sounds[pick].clone()], volume: *volume, vary: 0.0 }
            }
            Do::Say { actor, text, seconds } => {
                let text = Template::parse_or_plain(text).render(&Seen { world, state: &self.state });
                Do::Say { actor: actor.clone(), text, seconds: *seconds }
            }
            Do::Set { name, to } => {
                let to = fill(to, &Seen { world, state: &self.state });
                self.state.insert(name.clone(), to.clone());
                Do::Set { name: name.clone(), to }
            }
            Do::Add { name, by } => {
                let was = match self.state.get(name) { Some(Json::Number(n)) => n.as_f64().unwrap_or(0.0), Some(Json::String(s)) => s.trim().parse().unwrap_or(0.0), _ => 0.0 };
                self.state.insert(name.clone(), number(was + f64::from(*by)));
                Do::Add { name: name.clone(), by: *by }
            }
            Do::Signal { name } => { queue.push_back((Cause::Event(Happening::signal(name)), depth + 1)); Do::Signal { name: name.clone() } }
            other => other.clone(),
        };
        let changed = matches!(what, Do::Set { .. } | Do::Add { .. });
        out.push(Order { rule: i, by: by.to_vec(), what, pitch, late });
        if changed { self.becomes(now, world, true, depth + 1, queue); }
    }
}

/// Whole numbers stay whole, so `3` never becomes `3.0`.
fn number(n: f64) -> Json { if n.fract() == 0.0 && n.abs() < 1e15 { Json::from(n as i64) } else { Json::from((n * 1e6).round() / 1e6) } }

fn fill(to: &Json, values: &dyn Lookup) -> Json {
    let Json::String(text) = to else { return to.clone() };
    if !text.contains('{') { return to.clone(); }
    let template = Template::parse_or_plain(text);
    match evaluate(&template, values) {
        Some(binding::Value::Number(n) | binding::Value::Duration(n)) if n.is_finite() => number(n),
        Some(binding::Value::Bool(b)) => Json::Bool(b),
        _ => { let shown = template.render(values); shown.trim().parse().ok().filter(|n: &f64| n.is_finite()).map_or(Json::String(shown), number) }
    }
}

fn on_state(template: &Template) -> bool { let mut s = template.sources().peekable(); s.peek().is_some() && s.all(|s| s.starts_with("state.")) }
fn local(clock: &DateTime) -> i64 { clock.unix() + i64::from(clock.offset) * 60 }
fn pause(seconds: f32, vary: f32, random: &mut Random) -> f64 {
    let extra = if vary > 0.0 { random.next() * f64::from(vary) } else { 0.0 };
    (f64::from(seconds) + extra).max(0.1)
}
