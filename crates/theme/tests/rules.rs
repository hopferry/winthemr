//! Runs `rule-cases.json`, the shared description of how rules behave.
use serde_json::{Map, Value as Json};
use std::collections::BTreeMap;
use winthemr_theme::{binding::{DateTime, Lookup, Value}, rules::*, scene::{Condition, Do, Rule, Step, Trigger}};

struct Fake { clock: DateTime, values: Map<String, Json>, world: Json }
impl Fake { fn flag(&self, name: &str) -> bool { self.world[name].as_bool().unwrap_or(false) } }
impl Lookup for Fake {
    fn get(&self, source: &str) -> Option<Value> { self.values.get(source).and_then(from_json) }
    fn now(&self) -> DateTime { self.clock }
}
impl World for Fake {
    fn app_running(&self, app: &str) -> bool { self.world["apps"].as_array().is_some_and(|a| a.iter().any(|x| same_app(x.as_str().unwrap(), app))) }
    fn music_playing(&self) -> bool { self.flag("musicPlaying") }
    fn full_screen(&self) -> bool { self.flag("fullScreen") }
    fn on_battery(&self) -> bool { self.flag("onBattery") }
}

/// Every field of `wanted` is in `got` with the same value.
fn within(wanted: &Json, got: &Json) -> bool { wanted.as_object().unwrap().iter().all(|(k, v)| got[k] == *v || (v.is_number() && v.as_f64() == got[k].as_f64())) }

#[test]
fn shared_cases() {
    let cases: Vec<Json> = serde_json::from_str(include_str!("rule-cases.json")).unwrap();
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let start = DateTime::parse(case["clock"].as_str().unwrap_or("2027-01-04T10:00:10"), 60).unwrap();
        let mut fake = Fake { clock: start, values: case["values"].as_object().cloned().unwrap_or_default(), world: case["world"].clone() };
        let list: Vec<Rule> = serde_json::from_value(case["rules"].clone()).unwrap();
        let state: BTreeMap<String, Json> = serde_json::from_value(case["state"].clone()).unwrap_or_default();
        let mut rules = Rules::new(&list, state, case["seed"].as_u64().unwrap_or(1) as u32, 0.0, &start);
        for step in case["steps"].as_array().unwrap() {
            let at = step["at"].as_f64().unwrap();
            let here = format!("{name}, second {at}");
            fake.clock = DateTime::from_unix(start.unix() + at as i64, start.offset);
            if !step["world"].is_null() { fake.world = step["world"].clone(); }
            let mut orders = rules.tick(at, &fake);
            if let Some(values) = step["values"].as_object() { fake.values.extend(values.clone()); }
            if step["values"].is_object() || step["changed"] == true { orders.extend(rules.values_changed(at, &fake)); }
            if !step["happen"].is_null() { orders.extend(rules.happen(at, &serde_json::from_value(step["happen"].clone()).unwrap(), &fake)); }
            let got: Vec<Json> = orders.iter().map(|o| serde_json::to_value(&o.what).unwrap()).collect();
            if let Some(expected) = step["expect"].as_array() {
                assert!(expected.len() == got.len() && expected.iter().zip(&got).all(|(w, g)| within(w, g)), "{here}: wanted {expected:?}, got {got:?}");
            }
            if let Some(count) = step["count"].as_u64() { assert_eq!(got.len() as u64, count, "{here}"); }
            if let Some(state) = step["state"].as_object() { for (k, v) in state { assert_eq!(rules.state().get(k), Some(v), "{here}: {k}"); } }
            if let Some(due) = step.get("due") { assert_eq!(rules.due(at, &fake.clock), due.as_f64(), "{here}"); }
        }
        let runaway: Vec<String> = serde_json::from_value(case["runaway"].clone()).unwrap_or_default();
        assert_eq!(rules.take_runaway(), runaway, "{name}");
    }
}

fn clock() -> DateTime { DateTime::parse("2027-06-01T12:00:30", 0).unwrap() }
fn world() -> Fake { Fake { clock: clock(), values: Map::new(), world: Json::Null } }
fn on(name: &str, run: Vec<Do>) -> Rule { Rule { when: vec![Trigger::Signal { name: name.into() }], run: run.into_iter().map(|what| Step { after: 0.0, what }).collect(), ..Default::default() } }

#[test]
fn one_sound_is_picked_with_a_little_pitch() {
    let sounds: Vec<String> = ["a", "b", "c"].map(String::from).into();
    let mut rules = Rules::new(&[on("go", vec![Do::Sound { sounds, volume: 0.5, vary: 0.1 }])], BTreeMap::new(), 3, 0.0, &clock());
    let mut last = String::new();
    let mut pitches = vec![];
    for i in 0..60 {
        let orders = rules.happen(f64::from(i), &Happening::signal("go"), &world());
        let [Order { what: Do::Sound { sounds, volume, .. }, pitch, .. }] = &orders[..] else { panic!("{orders:?}") };
        assert!(sounds.len() == 1 && sounds[0] != last && *volume == 0.5, "never the same take twice in a row");
        last.clone_from(&sounds[0]);
        pitches.push(*pitch);
    }
    assert!(pitches.iter().all(|p| (0.9..=1.1).contains(p)) && pitches.iter().any(|p| *p < 0.95) && pitches.iter().any(|p| *p > 1.05));
}

#[test]
fn chance_is_about_right() {
    let mut rules = Rules::new(&[Rule { chance: 0.25, ..on("go", vec![Do::Page { page: "x".into() }]) }], BTreeMap::new(), 9, 0.0, &clock());
    let hits: usize = (0..4000).map(|i| rules.happen(f64::from(i), &Happening::signal("go"), &world()).len()).sum();
    assert!((900..1100).contains(&hits), "{hits}");
}

#[test]
fn a_flood_of_events_is_held_back() {
    let mut rules = Rules::new(&[on("go", vec![Do::Page { page: "x".into() }])], BTreeMap::new(), 1, 0.0, &clock());
    let ran: usize = (0..1000).map(|i| rules.happen(5.0 + f64::from(i) / 1000.0, &Happening::signal("go"), &world()).len()).sum();
    assert!(ran <= 25, "{ran}");
    assert_eq!(rules.take_runaway(), ["Rule 1"]);
    assert_eq!(rules.happen(7.0, &Happening::signal("go"), &world()).len(), 1, "it recovers");
}

#[test]
fn needs_name_only_what_is_used() {
    let list: Vec<Rule> = serde_json::from_str(r#"[
        { "when": [{ "type": "system", "event": "lock" }, { "type": "becomes", "value": "cpu.percent", "is": ">", "to": 90 }], "onlyIf": [{ "type": "not", "not": { "type": "fullScreen" } }],
          "run": [{ "do": { "type": "say", "actor": "a", "text": "{state.x} {weather.temp}" } }] },
        { "off": true, "when": [{ "type": "system", "event": "beat" }], "run": [] }]"#).unwrap();
    let needs = Rules::new(&list, BTreeMap::new(), 1, 0.0, &clock()).needs();
    assert_eq!(needs.events.iter().collect::<Vec<_>>(), ["lock"]);
    assert_eq!(needs.sources.iter().collect::<Vec<_>>(), ["cpu.percent", "weather.temp"]);
    assert!(needs.full_screen && !needs.music_playing && !needs.apps_running);
}

#[test]
fn clock_conditions_say_when_to_look_again() {
    let c = |t: &str| serde_json::from_str::<Condition>(t).unwrap();
    let night = c(r#"{ "type": "between", "from": "22:00", "to": "06:00" }"#);
    assert_eq!(next_clock_change([&night], &clock()), Some(9.0 * 3600.0 + 3570.0));
    assert_eq!(next_clock_change([&c(r#"{ "type": "fullScreen" }"#)], &clock()), None);
    assert_eq!(next_clock_change([&c(r#"{ "type": "not", "not": { "type": "days", "days": ["sun"] } }"#)], &clock()), Some(12.0 * 3600.0 - 30.0));
}

#[test]
fn random_matches_javascript() {
    // mulberry32(1) in JavaScript.
    let mut r = Random::new(1);
    let got: Vec<f64> = (0..3).map(|_| r.next()).collect();
    for (g, w) in got.iter().zip([0.627_073_940_588_161_3, 0.002_735_721_180_215_478, 0.527_447_039_959_952_2]) { assert!((g - w).abs() < 1e-12, "{got:?}"); }
}
