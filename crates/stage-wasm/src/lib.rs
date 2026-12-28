//! The door between the studio and `winthemr_theme::stage`: JSON in, JSON out,
//! and nothing imported from the browser. See README.md for the calls.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::{cell::RefCell, collections::BTreeMap};
use winthemr_theme::{binding::{DateTime, Lookup, Value}, rules::{from_json, Happening, Order, Rules, World}, scene::{Do, Rule, Scene, Step, Trigger}, stage::{Input, Inside, Memory, Play, Spark, View}};

#[derive(Deserialize)]
#[serde(tag = "call", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Call {
    /// Starts over. Nothing moves until `advance`.
    Create { scene: Box<Scene>, #[serde(default)] seed: u32, #[serde(default)] memory: Memory },
    Advance { seconds: f32, #[serde(default)] pointer: Option<(f32, f32)>, #[serde(default)] loudness: f32 },
    View,
    /// What takes the pointer at a place, front to back, with the place in its
    /// picture. The caller knows which pixels are empty.
    At { x: f32, y: f32 },
    Hover { #[serde(default)] uid: Option<u32> },
    Press { uid: u32, x: f32, y: f32 },
    Drag { x: f32, y: f32, #[serde(default = "slop")] slop: f32 },
    Release { x: f32, y: f32 },
    Cancel,
    /// Lets something happen, for a "Try it" button.
    Fire { what: Happening },
    /// Does one thing, as if a rule had asked for it.
    Do { what: Do },
    /// Live values and local time for bindings and conditions.
    World { #[serde(default)] values: BTreeMap<String, Json>, #[serde(default)] clock: Option<[i32; 6]> },
}
fn slop() -> f32 { 4.0 }

/// The studio's made-up PC.
struct Sample { values: BTreeMap<String, Json>, clock: DateTime }
impl Default for Sample {
    fn default() -> Self { Self { values: BTreeMap::new(), clock: DateTime { year: 2026, month: 5, day: 21, hour: 10, minute: 9, second: 36, offset: 0 } } }
}
impl Lookup for Sample {
    fn get(&self, source: &str) -> Option<Value> { from_json(self.values.get(source)?) }
    fn now(&self) -> DateTime { self.clock }
}
impl World for Sample {}

#[derive(Default)]
struct Door { play: Option<Play>, now: f64, sample: Sample, events: Vec<Json>, tries: u32 }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Shown<'a> {
    page: &'a str, time: f64,
    /// Each with the actor's `id`.
    actors: Vec<Named<'a>>, sparks: &'a [Spark],
    /// Seconds until something changes by itself; null = not at all.
    quiet_for: Option<f32>,
    state: &'a BTreeMap<String, Json>,
    /// Since the last call: sounds, music, actions and signals to be done by
    /// somebody else.
    events: Vec<Json>,
}
#[derive(Serialize)]
struct Named<'a> { id: &'a str, #[serde(flatten)] view: View }

/// Does one step the way a rule would: a rule with nothing else in it fills in
/// texts, counts and chooses, and the scene's own rules hear what came of it.
fn try_out(play: &mut Play, what: Do, seed: u32, now: f64, world: &Sample) -> Vec<Order> {
    let name = "try it";
    let rule = Rule { when: vec![Trigger::Signal { name: name.into() }], run: vec![Step { after: 0.0, what }], ..Default::default() };
    let mut once = Rules::new(&[rule], play.rules.state().clone(), seed, now, &world.clock);
    // Only the first: a step that sends this very signal would go round again.
    let orders = once.happen(now, &Happening::signal(name), &Inside { world, page: Some(play.stage.page().into()), state: None });
    let mut out = vec![];
    for o in orders.into_iter().take(1) {
        let after = match &o.what {
            Do::Set { name, .. } | Do::Add { name, .. } => { let value = once.state().get(name).cloned().unwrap_or_default(); play.set_state(name, value, now, world) }
            Do::Signal { name } => play.happen(&Happening::signal(name), now, world),
            _ => { out.extend(play.settle(vec![o], now, world)); continue; }
        };
        out.push(o);
        out.extend(after);
    }
    out
}

impl Door {
    fn call(&mut self, text: &[u8]) -> Result<Json, String> {
        let call: Call = serde_json::from_slice(text).map_err(|e| e.to_string())?;
        if let Call::Create { scene, seed, memory } = call {
            (self.now, self.events) = (0.0, vec![]);
            self.play = Some(Play::new(&scene, &memory, seed, 0.0, &self.sample));
            return self.view();
        }
        if let Call::World { values, clock } = call {
            self.sample.values = values;
            if let Some([year, month, day, hour, minute, second]) = clock { self.sample.clock = DateTime { year, month: month as u32, day: day as u32, hour: hour as u32, minute: minute as u32, second: second as u32, offset: 0 }; }
            if let Some(p) = &mut self.play { let orders = p.values_changed(self.now, &self.sample); self.keep(orders); }
            return Ok(Json::Null);
        }
        let play = self.play.as_mut().ok_or("create a scene first")?;
        let now = self.now;
        match call {
            Call::Advance { seconds, pointer, loudness } => {
                self.now += f64::from(seconds.clamp(0.0, 30.0));
                let c = self.sample.clock;
                let orders = play.advance(seconds, &Input { pointer, loudness, minute: (c.hour * 60 + c.minute) as f32 }, self.now, &self.sample);
                self.keep(orders);
                return self.view();
            }
            Call::View => return self.view(),
            Call::At { x, y } => return Ok(play.stage.boxes_at((x, y)).into_iter().map(|(v, u, w)| json!({ "uid": v.uid, "actor": v.actor, "cell": v.cell, "u": u, "v": w })).collect()),
            Call::Hover { uid } => play.stage.hover(uid),
            Call::Press { uid, x, y } => play.stage.press(uid, (x, y), now),
            Call::Drag { x, y, slop } => play.stage.drag((x, y), now, slop),
            Call::Release { x, y } => play.stage.release((x, y), now),
            Call::Cancel => play.stage.cancel(),
            Call::Fire { what } => { let orders = play.happen(&what, now, &self.sample); self.keep(orders); }
            Call::Do { what } => { self.tries += 1; let orders = try_out(play, what, self.tries, now, &self.sample); self.keep(orders); }
            Call::Create { .. } | Call::World { .. } => {}
        }
        Ok(Json::Null)
    }
    fn keep(&mut self, orders: Vec<Order>) {
        if self.events.len() > 200 { self.events.clear(); }
        self.events.extend(orders.into_iter().map(|o| json!({ "rule": o.rule, "by": o.by, "do": o.what, "pitch": o.pitch })));
    }
    fn view(&mut self) -> Result<Json, String> {
        let events = std::mem::take(&mut self.events);
        let play = self.play.as_ref().ok_or("create a scene first")?;
        let s = &play.stage;
        let actors = s.views().into_iter().map(|view| Named { id: &s.scene.actors[view.actor].id, view }).collect();
        let shown = Shown { page: s.page(), time: s.time(), actors, sparks: s.sparks(), quiet_for: play.quiet_for(self.now, &self.sample.clock), state: play.rules.state(), events };
        serde_json::to_value(shown).map_err(|e| e.to_string())
    }
}

thread_local! { static DOOR: RefCell<Door> = RefCell::default(); }

/// One call, as JSON. Mistakes come back as `{"error": "..."}`.
pub fn answer(text: &[u8]) -> Vec<u8> {
    let said = DOOR.with_borrow_mut(|d| d.call(text)).unwrap_or_else(|e| json!({ "error": e }));
    serde_json::to_vec(&said).unwrap_or_else(|_| b"null".to_vec())
}

/// Memory for a request, or for freeing an answer: exactly `len` bytes.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 { Box::into_raw(vec![0u8; len].into_boxed_slice()).cast() }

/// # Safety
/// `ptr` and `len` come from `alloc` or from an answer of `call`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub unsafe extern "C" fn free(ptr: *mut u8, len: usize) { drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) }); }

/// Returns `ptr << 32 | len` of the answer, which the caller frees.
///
/// # Safety
/// `ptr` and `len` name the caller's request, which stays the caller's.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub unsafe extern "C" fn call(ptr: *const u8, len: usize) -> u64 {
    let said = answer(unsafe { std::slice::from_raw_parts(ptr, len) }).into_boxed_slice();
    let len = said.len() as u64;
    (Box::into_raw(said).cast::<u8>() as usize as u64) << 32 | len
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(j: Json) -> Json { serde_json::from_slice(&answer(j.to_string().as_bytes())).unwrap() }
    #[test]
    fn a_click_through_the_door() {
        assert!(ask(json!({ "call": "view" }))["error"].is_string());
        let rules = json!([{ "when": [{ "type": "click", "actor": "bell" }], "run": [{ "do": { "type": "sound", "sounds": ["ding.wav"] } }, { "do": { "type": "set", "name": "cpu", "to": "{cpu.percent}" } }] }]);
        let v = ask(json!({ "call": "create", "scene": { "actors": [{ "id": "bell", "x": 100, "y": 200, "width": 100, "height": 100 }], "rules": rules } }));
        assert_eq!((v["actors"][0]["id"].as_str(), v["actors"][0]["x"].as_f64(), v["quietFor"].is_null()), (Some("bell"), Some(100.0), true));
        ask(json!({ "call": "world", "values": { "cpu.percent": 12 }, "clock": [2026, 1, 2, 3, 4, 5] }));
        let uid = ask(json!({ "call": "at", "x": 110, "y": 150 }))[0]["uid"].clone();
        ask(json!({ "call": "press", "uid": uid, "x": 110, "y": 150 }));
        ask(json!({ "call": "release", "x": 110, "y": 150 }));
        let v = ask(json!({ "call": "advance", "seconds": 0.02 }));
        assert_eq!((v["events"][0]["do"]["type"].as_str(), v["state"]["cpu"].as_f64()), (Some("sound"), Some(12.0)));
        assert_eq!(ask(json!({ "call": "do", "what": { "type": "burst", "actor": "bell", "style": "stars" } })), Json::Null);
        assert!(!ask(json!({ "call": "view" }))["sparks"].as_array().unwrap().is_empty());
        assert!(ask(json!({ "call": "nonsense" }))["error"].is_string());
    }

    #[test]
    fn trying_a_step_does_what_a_rule_would() {
        let rules = json!([
            { "when": [{ "type": "becomes", "value": "{state.score}", "is": ">", "to": 2 }], "run": [{ "do": { "type": "set", "name": "won", "to": true } }] },
            { "when": [{ "type": "signal", "name": "again" }], "run": [{ "do": { "type": "set", "name": "score", "to": 0 } }] },
        ]);
        let actors = json!([{ "id": "host" }, { "id": "cup", "visible": "{state.won}" }]);
        let v = ask(json!({ "call": "create", "scene": { "actors": actors, "rules": rules, "state": { "score": 1, "won": false } } }));
        assert_eq!(v["actors"].as_array().unwrap().len(), 1, "the cup starts hidden");
        let mut act = |what: Json| { assert_eq!(ask(json!({ "call": "do", "what": what })), Json::Null); ask(json!({ "call": "advance", "seconds": 0.5 })) };
        let v = act(json!({ "type": "add", "name": "score", "by": 1 }));
        assert_eq!((&v["state"]["score"], &v["state"]["won"]), (&json!(2), &json!(false)));
        let v = act(json!({ "type": "say", "actor": "host", "text": "{state.score} points" }));
        assert_eq!(v["actors"][0]["bubble"]["text"], "2 points");
        let v = act(json!({ "type": "set", "name": "score", "to": "{state.score}" }));
        assert_eq!(v["state"]["score"], 2);
        let v = act(json!({ "type": "add", "name": "score", "by": 1 }));
        assert_eq!((&v["state"]["won"], v["actors"].as_array().unwrap().len()), (&json!(true), 2));
        let v = act(json!({ "type": "signal", "name": "again" }));
        assert_eq!(v["state"]["score"], 0);
        assert_eq!(v["events"].as_array().unwrap().iter().map(|e| e["do"]["type"].as_str().unwrap()).collect::<Vec<_>>(), ["signal", "set"]);
    }
}
