//! Runs every set of rules: the theme's own and those of scenes. The logic is
//! in `winthemr_theme::rules`; this part brings the events and the clock,
//! plays the sounds, runs the actions and hands the rest to the owner.
//!
//! Everything here is for the UI thread.
//!
//! ## For a scene
//! ```ignore
//! // Once, when the scene is built. "wallpaper" is the component's name.
//! let rules = RuleSet::new("wallpaper", &scene.rules, saved_state);
//! // When something happens on the stage. Sounds, music, actions, state and
//! // signals are already dealt with; the returned orders are for the actors.
//! for order in rules.happen(&Happening::click(&actor.id, &actor.tags)) { stage.perform(order); }
//! // Timers, events in Windows and other rules arrive as a message:
//! fn on_message(..) { if let Ok(m) = message.downcast::<Orders>() { if m.set == rules.id() { .. } } }
//! ```
//! - `Set` and `Add` are done, but still returned: redraw texts that use them.
//! - `rules.value("state.eggs")` and `rules.value("cpu.percent")` answer
//!   bindings. Call `rules.want(sources)` for live values the stage shows;
//!   a [`Changed`] message says they are new.
//! - `rules.pause(true)` while nobody can see the scene: its timers stop.
//! - `rules.set_page(..)` for `Condition::Page`. Also send `PageOpened`.
//! - Dropping the `RuleSet` ends it. `rules.state()` is what to remember.
//!
//! ## For other parts
//! `rules::announce("dockClick", None)` tells every set about an event.
//!
//! ## Limits
//! A rule may not lock the PC in the minute after unlocking, nor change the
//! theme in the first ten seconds of a theme, so no theme can trap anybody.
mod watch;

pub use watch::full_screen;
use crate::{apps::message_window::WinEvent, render::Wake as Next};
use crate::{render::*, runtime, sound::{others::{Others, OthersPlay}, output::MusicNews, Mood, Person, Sound}, sources::{self, weather::Place, Sources}};
use anyhow::Result;
use serde_json::Value as Json;
use std::{any::Any, cell::RefCell, collections::{BTreeMap, BTreeSet}, path::PathBuf, time::{Duration, Instant}};
use watch::{News, Watch};
use windows::Win32::{Foundation::HWND, System::SystemInformation::GetTickCount, UI::{Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO}}};
use winthemr_theme::{binding::{DateTime, Lookup, Value}, rules::{holds, Happening, Needs, Order, Rules, World}, scene::{Do, Rule}, Action};

pub const NAME: &str = "rules";

/// Sent to the owner of a set when something set its rules off from outside.
pub struct Orders { pub set: u32, pub orders: Vec<Order> }
/// Sent to owners that asked for live values with `want`.
pub struct Changed;
/// An action a rule wants; it needs the component's context to run.
struct Act(Action);
/// A set was added, paused or spoke: look at the timers again.
struct Wake;
/// A theme appeared. Told once every part has it, so scenes hear it too.
struct Appeared { signed_in: bool, switched: bool }

const IDLE_AFTER: u32 = 5 * 60;
/// Late sounds are dropped: a bell from an hour ago makes no sense.
const TOO_LATE: f64 = 2.0;
/// Sets may answer each other's signals this many times.
const HOPS: u32 = 4;

struct Set { rules: Rules, owner: Option<&'static str>, page: Option<String>, wants: BTreeSet<String>, paused: Option<f64>, /** Runaway rules that are in the log already. */ told: BTreeSet<String> }

/// What rules can ask about.
struct Facts {
    sources: Sources,
    watch: Watch,
    place: Option<Place>,
    others_play: bool,
    on_battery: bool,
    battery: Option<f64>,
    online: Option<bool>,
    southern: bool,
}
struct Seen<'a> { facts: &'a Facts, page: Option<&'a str>, theme: Option<&'a BTreeMap<String, Json>> }
impl Lookup for Seen<'_> {
    fn get(&self, source: &str) -> Option<Value> {
        match source.strip_prefix("state.") {
            Some(name) => self.theme.and_then(|s| s.get(name)).and_then(winthemr_theme::rules::from_json),
            None => self.facts.sources.get(source, self.facts.place.as_ref()),
        }
    }
    fn now(&self) -> DateTime { sources::local_now() }
}
impl World for Seen<'_> {
    fn app_running(&self, app: &str) -> bool { self.facts.watch.is_running(app).unwrap_or(false) }
    fn music_playing(&self) -> bool { self.facts.others_play }
    fn full_screen(&self) -> bool { watch::full_screen() }
    fn on_battery(&self) -> bool { self.facts.on_battery }
    fn page(&self) -> Option<String> { self.page.map(String::from) }
    fn southern(&self) -> bool { self.facts.southern }
}

struct Service {
    poster: Poster,
    host: HWND,
    epoch: Instant,
    sets: BTreeMap<u32, Set>,
    next: u32,
    /// The set made from `Theme::rules`.
    theme: Option<u32>,
    facts: Facts,
    needs: Needs,
    sound: Sound,
    others: Option<Others>,
    beats: Option<sources::audio::Ear>,
    away: (bool, bool),
    unlocked: Instant,
    themed: Instant,
    /// Our own volume keys are not news.
    hushed: Option<Instant>,
    media: (bool, String),
    volume: Option<(i64, bool)>,
    device: Option<(bool, Instant)>,
    bin: Option<i64>,
    game: Option<(String, WinEvent)>,
    start_open: bool,
    idle: bool,
    idle_after: u32,
    trace: bool,
}

thread_local!(static SERVICE: RefCell<Option<Service>> = const { RefCell::new(None) });
fn with<T>(run: impl FnOnce(&mut Service) -> T) -> Option<T> { SERVICE.with(|s| s.try_borrow_mut().ok()?.as_mut().map(run)) }

// --------------------------------------------------------------------- public

/// A running set of rules. See the top of this file.
pub struct RuleSet(u32);
impl RuleSet {
    pub fn new(owner: &'static str, rules: &[Rule], state: BTreeMap<String, Json>) -> Self { Self(with(|s| s.add(Some(owner), rules, state)).unwrap_or(0)) }
    pub fn id(&self) -> u32 { self.0 }
    #[must_use = "these are for the actors"]
    pub fn happen(&self, what: &Happening) -> Vec<Order> { with(|s| s.happen_in(self.0, what)).unwrap_or_default() }
    #[must_use = "these are for the actors"]
    pub fn set_state(&self, name: &str, value: Json) -> Vec<Order> {
        with(|s| { let now = s.now(); let orders = s.run(self.0, |r, w| r.set_state(name, value, now, w)); s.settle(self.0, orders, 0) }).unwrap_or_default()
    }
    pub fn state(&self) -> BTreeMap<String, Json> { with(|s| s.sets.get(&self.0).map(|x| x.rules.state().clone())).flatten().unwrap_or_default() }
    pub fn value(&self, source: &str) -> Option<Value> {
        with(|s| { let set = s.sets.get(&self.0)?; Seen { facts: &s.facts, page: None, theme: Some(set.rules.state()) }.get(source) }).flatten()
    }
    pub fn want(&self, sources: impl IntoIterator<Item = String>) {
        with(|s| { let wants = sources.into_iter().filter(|x| !x.starts_with("state.")).collect(); if let Some(set) = s.sets.get_mut(&self.0) { if set.wants != wants { set.wants = wants; s.demand(); s.poster.to(NAME, Wake); } } });
    }
    pub fn set_page(&self, page: Option<String>) { with(|s| if let Some(set) = s.sets.get_mut(&self.0) { set.page = page; }); }
    pub fn pause(&self, on: bool) {
        with(|s| {
            let now = s.now();
            let Some(set) = s.sets.get_mut(&self.0) else { return };
            match (on, set.paused) { (true, None) => set.paused = Some(now), (false, Some(_)) => { set.paused = None; s.poster.to(NAME, Wake); } _ => {} }
        });
    }
}
impl Drop for RuleSet { fn drop(&mut self) { with(|s| { s.sets.remove(&self.0); s.demand(); }); } }

/// Tells every set of rules about an event from `rules::EVENTS`.
pub fn announce(event: &str, app: Option<&str>) { with(|s| s.announce(event, app.map(String::from))); }

/// The person's own volume and mute, above every theme.
pub fn person() -> Person { with(|s| s.sound.person()).unwrap_or_default() }
pub fn set_person(change: impl FnOnce(&mut Person)) -> Person {
    with(|s| { let mut p = s.sound.person(); change(&mut p); s.sound.set_person(p); s.poster.to(NAME, Wake); s.sound.person() }).unwrap_or_default()
}
/// Plays a sound once, for the studio.
pub fn try_sound(root: PathBuf, asset: &str, volume: f32) { with(|s| s.sound.try_out(root, asset, volume)); }

// -------------------------------------------------------------------- service

impl Service {
    fn new(cx: &Cx) -> Self {
        let poster = cx.poster.clone();
        let seed = runtime::state::unix_now() as u32 ^ std::process::id();
        let now = Instant::now();
        Self {
            sound: Sound::new(poster.clone(), seed), host: cx.host_window, epoch: now, sets: BTreeMap::new(), next: 1, theme: None,
            facts: Facts { sources: Sources::for_part(poster.clone(), NAME), watch: Watch::default(), place: None, others_play: false, on_battery: cx.power.on_battery, battery: None, online: None, southern: southern() },
            needs: Needs::default(), others: None, beats: None, away: (cx.power.locked, cx.power.display_off), unlocked: now, themed: now, hushed: None, media: Default::default(), volume: None,
            device: None, bin: None, game: None, start_open: false, idle: false,
            // Tests cannot wait five minutes.
            idle_after: std::env::var("WINTHEMR_IDLE_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(IDLE_AFTER),
            trace: std::env::var_os("WINTHEMR_TRACE_RULES").is_some(), poster,
        }
    }
    fn now(&self) -> f64 { self.epoch.elapsed().as_secs_f64() }

    fn add(&mut self, owner: Option<&'static str>, rules: &[Rule], state: BTreeMap<String, Json>) -> u32 {
        let id = self.next;
        self.next += 1;
        let seed = (runtime::state::unix_now() as u32).wrapping_mul(2_654_435_761).wrapping_add(id);
        self.sets.insert(id, Set { rules: Rules::new(rules, state, seed, self.now(), &sources::local_now()), owner, page: None, wants: BTreeSet::new(), paused: None, told: BTreeSet::new() });
        self.demand();
        self.poster.to(NAME, Wake);
        id
    }

    /// Sets up exactly what all rules together need, and drops the rest.
    fn demand(&mut self) {
        let mut needs = self.sound.needs();
        for set in self.sets.values() { needs.merge(set.rules.needs()); needs.sources.extend(set.wants.iter().cloned()); }
        if ["musicStart", "musicStop", "trackChange"].iter().any(|e| needs.events.contains(*e)) { needs.sources.extend(["media.playing", "media.title"].map(String::from)); }
        if needs.events.contains("volumeChange") { needs.sources.extend(["volume", "muted"].map(String::from)); }
        if needs == self.needs { return; }
        let place = self.facts.place.iter().filter(|_| needs.sources.iter().any(|s| s.starts_with("weather."))).cloned().collect();
        self.facts.sources.set_demand(&needs.sources, place);
        self.facts.watch.set(&needs, self.host, &self.poster);
        if !needs.music_playing { self.others = None; self.facts.others_play = false; } else if self.others.is_none() { self.others = Some(Others::watch(self.poster.clone())); }
        let beats = needs.events.contains("beat");
        sources::audio::tell_beats(beats);
        if !beats { self.beats = None; } else if self.beats.is_none() { self.beats = Some(sources::audio::Ear::new()); }
        if needs.events.contains("recycleBin") && self.bin.is_none() { self.bin = watch::bin_count(); }
        // Known from the start, or the first change would only be the first sight of it.
        if !needs.events.contains("volumeChange") { self.volume = None; } else if self.volume.is_none() { self.volume = self.heard_volume(); }
        self.needs = needs;
    }

    fn run(&mut self, id: u32, work: impl FnOnce(&mut Rules, &dyn World) -> Vec<Order>) -> Vec<Order> {
        // `state.` in playlists and other sets means the theme's own values.
        let theme = self.theme.filter(|t| *t != id).and_then(|t| self.sets.get(&t)).map(|s| s.rules.state().clone());
        let Some(set) = self.sets.get_mut(&id) else { return vec![] };
        let orders = work(&mut set.rules, &Seen { facts: &self.facts, page: set.page.as_deref(), theme: theme.as_ref() });
        for name in set.rules.take_runaway().into_iter().filter(|n| set.told.insert(n.clone())) { crate::log!("rules: \"{name}\" keeps setting itself off and was held back"); }
        orders
    }

    fn happen_in(&mut self, id: u32, what: &Happening) -> Vec<Order> {
        let now = self.now();
        let orders = self.run(id, |r, w| r.happen(now, what, w));
        // Steps for later need the timer.
        if self.sets.get(&id).is_some_and(|s| s.rules.due(now, &sources::local_now()).is_some()) { self.poster.to(NAME, Wake); }
        self.settle(id, orders, 0)
    }

    fn announce(&mut self, event: &str, app: Option<String>) {
        if self.trace { crate::log!("rules: happened {event} {}", app.as_deref().unwrap_or("")); }
        let what = Happening::System { event: event.into(), app };
        for id in self.ids() { let orders = self.happen_in(id, &what); self.hand_over(id, orders); }
    }
    fn ids(&self) -> Vec<u32> { self.sets.keys().copied().collect() }

    fn hand_over(&self, set: u32, orders: Vec<Order>) {
        if let (Some(owner), false) = (self.sets.get(&set).and_then(|s| s.owner), orders.is_empty()) { self.poster.to(owner, Orders { set, orders }); }
    }

    /// Does what can be done here and returns the rest.
    fn settle(&mut self, id: u32, orders: Vec<Order>, hops: u32) -> Vec<Order> {
        let mut rest = vec![];
        for order in orders {
            if self.trace { crate::log!("rules: do {} {}", order.rule, serde_json::to_string(&order.what).unwrap_or_default()); }
            match &order.what {
                Do::Sound { sounds, volume, .. } => if order.late < TOO_LATE {
                    if let Some(sound) = sounds.first() { let full = self.sound.quiet_in_full_screen() && watch::full_screen(); self.sound.effect(sound, *volume, order.pitch, full); }
                },
                Do::Music { playlist, command } => { let now = self.now(); self.sound.music(playlist, command, now); self.poster.to(NAME, Wake); }
                Do::Act { action } => if self.may(action) {
                    if matches!(action, Action::Media { command } if command.starts_with("volume") || command == "mute") { self.hushed = Some(Instant::now()); }
                    self.poster.to(NAME, Act(action.clone()));
                },
                Do::Signal { name } => {
                    if hops < HOPS {
                        let (what, now) = (Happening::signal(name), self.now());
                        for other in self.ids().into_iter().filter(|o| *o != id) {
                            let orders = self.run(other, |r, w| r.happen(now, &what, w));
                            let orders = self.settle(other, orders, hops + 1);
                            self.hand_over(other, orders);
                        }
                    }
                    rest.push(order);
                }
                _ => rest.push(order),
            }
        }
        rest
    }

    fn may(&self, action: &Action) -> bool {
        let trap = match action {
            Action::System { command } if command == "lock" => self.unlocked.elapsed() < Duration::from_secs(60),
            Action::ApplyTheme { .. } => self.themed.elapsed() < Duration::from_secs(10),
            _ => false,
        };
        if trap { crate::log!("rules: {action:?} came too soon and was left out"); }
        !trap
    }

    /// The volume in percent, and whether it is muted.
    fn heard_volume(&self) -> Option<(i64, bool)> {
        let get = |name| self.facts.sources.get(name, None);
        let Some(Value::Number(v)) = get("volume") else { return None };
        Some((v as i64, matches!(get("muted"), Some(Value::Bool(true)))))
    }

    /// New live values: events that follow from them, and `Becomes`.
    fn values_changed(&mut self) {
        let get = |s: &Self, name: &str| s.facts.sources.get(name, None);
        if ["musicStart", "musicStop", "trackChange"].iter().any(|e| self.needs.events.contains(*e)) {
            let playing = matches!(get(self, "media.playing"), Some(Value::Bool(true)));
            let title = match get(self, "media.title") { Some(Value::Text(t)) => t, _ => String::new() };
            let was = std::mem::replace(&mut self.media, (playing, title.clone()));
            if playing != was.0 { self.announce(if playing { "musicStart" } else { "musicStop" }, None); }
            else if playing && !title.is_empty() && !was.1.is_empty() && title != was.1 { self.announce("trackChange", None); }
        }
        if self.needs.events.contains("volumeChange") {
            if let Some(new) = self.heard_volume() {
                let was = self.volume.replace(new);
                if was.is_some_and(|w| w != new) && self.hushed.is_none_or(|t| t.elapsed() > Duration::from_millis(400)) { self.announce("volumeChange", None); }
            }
        }
        let now = self.now();
        for id in self.ids() { let orders = self.run(id, |r, w| r.values_changed(now, w)); let orders = self.settle(id, orders, 0); self.hand_over(id, orders); }
        let wanting: BTreeSet<_> = self.sets.values().filter(|s| !s.wants.is_empty()).filter_map(|s| s.owner).collect();
        for owner in wanting { self.poster.to(owner, Changed); }
    }

    fn power(&mut self, on_battery: bool) {
        if std::mem::replace(&mut self.facts.on_battery, on_battery) != on_battery { self.announce(if on_battery { "chargerOff" } else { "chargerOn" }, None); }
        self.facts.sources.power_changed();
        let b = sources::meters::battery();
        if !b.present { return; }
        let was = self.facts.battery.replace(b.percent);
        if let Some(was) = was {
            if on_battery && was > 20.0 && b.percent <= 20.0 { self.announce("batteryLow", None); }
            if !on_battery && was < 100.0 && b.percent >= 100.0 { self.announce("batteryFull", None); }
        }
    }

    fn news(&mut self, news: News) {
        match news {
            News::Happened { event, app } => self.announce(event, app),
            News::Resized => {}
            News::Focused => {
                let poster = self.poster.clone();
                let switched = self.facts.watch.focused(&poster);
                let front = crate::apps::running::foreground();
                let start = crate::apps::running::stock_start_is_open();
                if std::mem::replace(&mut self.start_open, start) != start { self.announce(if start { "startOpen" } else { "startClose" }, None); }
                if switched { self.announce("windowFocus", Some(watch::program(HWND(front as _)))); }
                if switched && self.game.is_none() && ["gameStart", "gameEnd"].iter().any(|e| self.needs.events.contains(*e)) && watch::is_game(HWND(front as _)) {
                    let app = watch::program(HWND(front as _));
                    self.game = Some((app.clone(), watch::until_gone(HWND(front as _), &poster)));
                    self.announce("gameStart", Some(app));
                }
            }
            News::GameGone => if let Some((app, _)) = self.game.take() { self.announce("gameEnd", Some(app)); },
            News::Online(on) => if let Some(was) = self.facts.online.replace(on) { if was != on { self.announce(if on { "networkOn" } else { "networkOff" }, None); } },
            News::Device(on) => {
                // One stick is a USB device and a drive, and may be both twice.
                let same = self.device.is_some_and(|(was, at)| was == on && at.elapsed() < Duration::from_millis(1500));
                self.device = Some((on, Instant::now()));
                if !same { self.announce(if on { "deviceOn" } else { "deviceOff" }, None); }
            }
            News::BinChanged => { let count = watch::bin_count(); if std::mem::replace(&mut self.bin, count).is_some_and(|was| was > 0) && count == Some(0) { self.announce("recycleBin", None); } }
        }
    }

    /// Reads only when the last input was. Windows has no event for this, so we
    /// come back when five minutes could be over, and every two seconds while
    /// nobody is there.
    fn check_idle(&mut self) -> Option<f64> {
        if !["idle", "idleEnd"].iter().any(|e| self.needs.events.contains(*e)) { return None; }
        let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if !unsafe { GetLastInputInfo(&mut last) }.as_bool() { return None; }
        let quiet = f64::from(unsafe { GetTickCount() }.wrapping_sub(last.dwTime)) / 1000.0;
        let idle = quiet >= f64::from(self.idle_after);
        if std::mem::replace(&mut self.idle, idle) != idle { self.announce(if idle { "idle" } else { "idleEnd" }, None); }
        Some(if idle { 2.0 } else { f64::from(self.idle_after) - quiet + 0.05 })
    }

    /// Timers, live values and music. Returns when to come back.
    fn tick(&mut self, at: Instant) -> Option<Instant> {
        let fresh = self.facts.sources.is_due(at);
        let mut next = self.facts.sources.poll(at);
        let mut sooner = |t: Option<Instant>| if let Some(t) = t { next = Some(next.map_or(t, |n| n.min(t))); };
        if fresh { self.values_changed(); }
        let epoch = self.epoch;
        let at_second = |s: f64| epoch + Duration::from_secs_f64(s.max(0.0));
        let now = self.now();
        for id in self.ids() {
            if self.sets.get(&id).is_none_or(|s| s.paused.is_some()) { continue; }
            let orders = self.run(id, |r, w| r.tick(now, w));
            let orders = self.settle(id, orders, 0);
            self.hand_over(id, orders);
            sooner(self.sets.get(&id).and_then(|s| s.rules.due(now, &sources::local_now())).map(at_second));
        }
        sooner(self.check_idle().map(|s| at_second(now + s)));
        sooner(self.music().map(at_second));
        next
    }

    fn music(&mut self) -> Option<f64> {
        let now = self.now();
        let mood = Mood { others_play: self.facts.others_play, full_screen: self.needs.full_screen && watch::full_screen(), away: self.away.0 || self.away.1 };
        let theme = self.theme.and_then(|t| self.sets.get(&t)).map(|s| s.rules.state());
        let seen = Seen { facts: &self.facts, page: None, theme };
        self.sound.update(now, mood, &|list| list.only_if.iter().all(|c| holds(c, &seen)))
    }
}

/// Countries where it is summer in January.
fn southern() -> bool {
    let mut name = [0u16; 8];
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultGeoName(&mut name) };
    let name = String::from_utf16_lossy(&name[..(n.max(1) - 1) as usize]);
    ["AR", "AU", "BO", "BR", "BW", "CL", "FJ", "LS", "MG", "MU", "MW", "MZ", "NA", "NC", "NZ", "PE", "PG", "PY", "RE", "SZ", "UY", "VU", "ZA", "ZM", "ZW"].contains(&name.as_str())
}

// ------------------------------------------------------------------ component

#[derive(Default)]
pub struct RulesPart { shown: Option<(String, PathBuf, Vec<Rule>)> }

impl Component for RulesPart {
    fn name(&self) -> &'static str { NAME }

    fn start(&mut self, cx: &mut Cx) -> Result<()> {
        let service = Service::new(cx);
        SERVICE.with_borrow_mut(|s| *s = Some(service));
        Ok(())
    }

    /// Runs for every small change in the studio too, so what stays the same
    /// goes on undisturbed.
    fn apply(&mut self, cx: &mut Cx) -> Result<()> {
        let theme = cx.theme.clone();
        let (id, root, rules) = (&theme.theme.meta.id, &theme.root, &theme.theme.rules);
        let before = self.shown.replace((id.clone(), root.clone(), rules.clone()));
        let new_theme = before.as_ref().is_none_or(|b| b.0 != *id || b.1 != *root);
        with(|s| {
            s.facts.place = theme.theme.widgets.iter().find_map(|w| {
                let city = w.props.get("city")?.as_str()?.trim();
                (!city.is_empty()).then(|| Place { city: city.into(), fahrenheit: w.props.get("units").and_then(Json::as_str) == Some("fahrenheit") })
            });
            s.sound.set_theme(&theme.theme.audio, root);
            if new_theme { s.themed = Instant::now(); }
            if new_theme || before.as_ref().is_some_and(|b| b.2 != *rules) {
                if let Some(old) = s.theme.take() { s.sets.remove(&old); }
                // Also without rules: it holds the values scenes may ask for.
                s.theme = Some(s.add(None, rules, BTreeMap::new()));
            }
            s.demand();
            if new_theme && !id.is_empty() {
                s.poster.to(NAME, Appeared { signed_in: before.is_none() && signed_in_just_now(), switched: before.as_ref().is_some_and(|b| !b.0.is_empty()) });
            }
        });
        Ok(())
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        with(|s| match event {
            SystemEvent::Locked(on) => {
                if !on { s.unlocked = Instant::now(); }
                s.away.0 = *on;
                s.announce(if *on { "lock" } else { "unlock" }, None);
                s.music();
            }
            // No frames come while the screen is off, so music is told here.
            SystemEvent::DisplayOff(off) => { s.away.1 = *off; s.music(); }
            SystemEvent::Sleeping => s.announce("sleep", None),
            SystemEvent::Awake => s.announce("wake", None),
            SystemEvent::PowerChanged => s.power(cx.power.on_battery),
            _ => {}
        });
        cx.redraw();
    }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) {
        cx.redraw();
        let message = match message.downcast::<Act>() { Ok(act) => return cx.run(&act.0), Err(m) => m };
        with(|s| {
            if let Some(n) = message.downcast_ref::<News>() { s.news(n.clone()); }
            else if message.is::<sources::Changed>() { s.values_changed(); }
            else if let Some(a) = message.downcast_ref::<Appeared>() {
                if a.signed_in { s.announce("signIn", None); }
                if a.switched { s.announce("themeChange", None); }
                s.announce("themeStart", None);
            }
            else if message.is::<sources::audio::Beat>() { s.announce("beat", None); }
            else if let Some(o) = message.downcast_ref::<OthersPlay>() { if s.trace { crate::log!("rules: others play {}", o.0); } s.facts.others_play = o.0; }
            else if let Some(m) = message.downcast_ref::<MusicNews>() { if s.trace { crate::log!("rules: {m:?}"); } let now = s.now(); s.sound.news(*m, now); }
        });
    }

    fn frame(&mut self, cx: &mut Cx) -> Next { match with(|s| s.tick(cx.now)).flatten() { Some(at) => Next::At(at), None => Next::Idle } }

    fn stop(&mut self, _: &mut Cx) { SERVICE.with_borrow_mut(|s| *s = None); }
}


/// Whether the person signed in moments ago, rather than starting us later.
fn signed_in_just_now() -> bool {
    use windows::{core::PWSTR, Win32::System::RemoteDesktop::*};
    unsafe {
        let (mut data, mut size) = (PWSTR::null(), 0);
        if WTSQuerySessionInformationW(None, WTS_CURRENT_SESSION, WTSSessionInfo, &mut data, &mut size).is_err() { return false; }
        let info = &*data.0.cast::<WTSINFOW>();
        let since = (info.CurrentTime - info.LogonTime) as f64 / 1e7;
        WTSFreeMemory(data.0.cast());
        (0.0..180.0).contains(&since)
    }
}

