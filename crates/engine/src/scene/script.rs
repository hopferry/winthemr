//! A scene's own script: the widgets' sandbox plus the stage. What it asks for
//! becomes the same orders that rules give, so it cannot do more than they can.
use crate::{rules::RuleSet, widgets::script::{from_script, Script, Wish}};
use rhai::{Dynamic, Engine, Map};
use serde_json::Value as Json;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, time::{Duration, Instant}};
use winthemr_theme::{rules::{Happening, Order}, scene::Do, stage::Stage};

/// It may ask for this many things per call.
const MOST_ORDERS: usize = 100;
const FETCH_PAUSE: Duration = Duration::from_secs(10);

/// The stage as a script sees it, taken before each call.
#[derive(Clone, Default)]
pub struct Seen { actors: Rc<Vec<(Vec<String>, Map)>>, page: String, pointer: Option<(f32, f32)>, state: BTreeMap<String, Json> }
impl Seen {
    pub fn new(stage: &Stage, pointer: Option<(f32, f32)>, state: &BTreeMap<String, Json>) -> Self {
        let actors = stage.views().into_iter().filter_map(|v| {
            let b = stage.body(v.uid)?;
            let mut m = Map::new();
            for (name, value) in [("x", b.x), ("y", b.y), ("width", v.width), ("height", v.height)] { m.insert(name.into(), f64::from(value).into()); }
            m.insert("id".into(), stage.actor(b).id.clone().into());
            m.insert("animation".into(), v.animation.into());
            m.insert("left".into(), v.mirrored.into());
            m.insert("held".into(), b.is_in_hand().into());
            m.insert("hovered".into(), (stage.hovered() == Some(v.uid)).into());
            Some((stage.who(b), m))
        }).collect();
        Self { actors: Rc::new(actors), page: stage.page().into(), pointer, state: state.clone() }
    }
}

#[derive(Default)]
struct Desk { seen: Seen, orders: Vec<Do> }

pub struct SceneScript { script: Script, desk: Rc<RefCell<Desk>>, /** Live values are those the rules know. */ live: Rc<RefCell<Option<Rc<RuleSet>>>>, names: Vec<String>, fetched: Option<Instant> }

impl SceneScript {
    pub fn new(name: &str, source: &str, permissions: &[String]) -> Result<Self, String> {
        let live: Rc<RefCell<Option<Rc<RuleSet>>>> = Rc::default();
        let values = live.clone();
        let desk = Rc::new(RefCell::new(Desk::default()));
        let script = Script::new(name, source, permissions, BTreeMap::new(), Box::new(move |source| values.borrow().as_ref()?.value(source)), |e| add_stage(e, &desk))?;
        let names = source.split('"').skip(1).step_by(2).filter(|n| !n.is_empty() && n.len() < 100).map(String::from).collect();
        Ok(Self { script, desk, live, names, fetched: None })
    }
    pub fn connect(&self, rules: Rc<RuleSet>) { *self.live.borrow_mut() = Some(rules); }
    /// Actors it may want clicks for: it has to name them somewhere.
    pub fn names(&self) -> &[String] { if self.script.has("click") || self.script.has("event") { &self.names } else { &[] } }
    pub fn ticks(&self) -> bool { self.script.is_running() && self.script.has("tick") }

    fn call(&mut self, function: &str, args: impl rhai::FuncArgs, seen: Seen) {
        self.script.shared.borrow_mut().props.clone_from(&seen.state);
        self.desk.borrow_mut().seen = seen;
        self.script.call(function, args);
    }
    pub fn start(&mut self, seen: Seen) { self.call("start", (), seen); }
    pub fn tick(&mut self, seen: Seen) { self.call("tick", (), seen); }
    pub fn fetched(&mut self, callback: String, body: String, seen: Seen) { self.call(&callback, (body,), seen); }
    pub fn happen(&mut self, what: &Happening, seen: Seen) {
        let id = |who: &[String]| who.first().cloned().unwrap_or_default();
        let who = id(what.who());
        if let Happening::Click { .. } = what { return self.call("click", (who,), seen); }
        let (kind, other): (&str, Dynamic) = match what {
            Happening::DoubleClick { .. } => ("doubleClick", Dynamic::UNIT),
            Happening::HoverStart { .. } => ("hoverStart", Dynamic::UNIT),
            Happening::HoverEnd { .. } => ("hoverEnd", Dynamic::UNIT),
            Happening::Grabbed { .. } => ("grabbed", Dynamic::UNIT),
            Happening::Dropped { on, .. } => ("dropped", on.iter().filter(|n| !n.starts_with('#')).map(|n| Dynamic::from(n.clone())).collect::<rhai::Array>().into()),
            Happening::Landed { .. } => ("landed", Dynamic::UNIT),
            Happening::Meets { other, .. } => ("meets", id(other).into()),
            Happening::Enters { zone, .. } => ("enters", zone.clone().into()),
            Happening::PageOpened { page } => ("pageOpened", page.clone().into()),
            Happening::Signal { name } => ("signal", name.clone().into()),
            _ => return,
        };
        self.call("event", (kind.to_string(), who, other), seen);
    }

    /// What it asked for. `by` = who the script was told about, so the right
    /// one of several copies is meant.
    pub fn take_orders(&mut self, by: Vec<String>) -> Vec<Order> {
        std::mem::take(&mut self.desk.borrow_mut().orders).into_iter().map(|what| Order { rule: usize::MAX, by: by.clone(), what, pitch: 1.0, late: 0.0 }).collect()
    }
    /// Values it set.
    pub fn changes(&self, before: &BTreeMap<String, Json>) -> Vec<(String, Json)> {
        let mut shared = self.script.shared.borrow_mut();
        if !std::mem::take(&mut shared.changed) { return vec![]; }
        shared.props.iter().filter(|(k, v)| before.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    pub fn wishes(&mut self) -> Vec<Wish> {
        let mut wishes = self.script.take_wishes();
        wishes.retain(|w| match w {
            Wish::Fetch { .. } => {
                let early = self.fetched.is_some_and(|t| t.elapsed() < FETCH_PAUSE);
                if early { crate::log!("scene script: only one fetch every 10 seconds"); } else { self.fetched = Some(Instant::now()); }
                !early
            }
            _ => true,
        });
        wishes
    }
}

fn add_stage(e: &mut Engine, desk: &Rc<RefCell<Desk>>) {
    let d = desk.clone();
    e.register_fn("actor", move |name: &str| -> Dynamic { d.borrow().seen.actors.iter().find(|(who, _)| who.iter().any(|w| w == name)).map_or(Dynamic::UNIT, |(_, m)| m.clone().into()) });
    let d = desk.clone();
    e.register_fn("actors", move |name: &str| -> rhai::Array { d.borrow().seen.actors.iter().filter(|(who, _)| who.iter().any(|w| w == name)).map(|(_, m)| m.clone().into()).collect() });
    let d = desk.clone();
    e.register_fn("page", move || d.borrow().seen.page.clone());
    let d = desk.clone();
    e.register_fn("pointer", move || -> Dynamic {
        d.borrow().seen.pointer.map_or(Dynamic::UNIT, |(x, y)| Map::from([("x".into(), f64::from(x).into()), ("y".into(), f64::from(y).into())]).into())
    });

    let ask = |d: &Rc<RefCell<Desk>>, what: Do| { let mut d = d.borrow_mut(); if d.orders.len() < MOST_ORDERS { d.orders.push(what); } };
    // Functions of one actor.
    for (name, make) in [
        ("show", (|actor| Do::Show { actor }) as fn(String) -> Do), ("hide", |actor| Do::Hide { actor }), ("remove", |actor| Do::Remove { actor }),
        ("spawn", |actor| Do::Spawn { actor, at_pointer: false, limit: 20 }), ("open_page", |page| Do::Page { page }), ("signal", |name| Do::Signal { name }),
    ] {
        let d = desk.clone();
        e.register_fn(name, move |what: &str| ask(&d, make(what.into())));
    }
    let d = desk.clone();
    e.register_fn("play", move |actor: &str, animation: &str| ask(&d, Do::Animate { actor: actor.into(), animation: animation.into() }));
    let d = desk.clone();
    e.register_fn("burst", move |actor: &str, style: &str| ask(&d, Do::Burst { actor: actor.into(), style: style.into(), colors: vec![] }));
    let d = desk.clone();
    e.register_fn("say", move |actor: &str, text: Dynamic| ask(&d, Do::Say { actor: actor.into(), text: text.to_string(), seconds: 3.0 }));
    let d = desk.clone();
    e.register_fn("move_to", move |actor: &str, x: Dynamic, y: Dynamic, seconds: Dynamic| {
        let number = |v: &Dynamic| from_script(v).as_f64().unwrap_or(0.0) as f32;
        ask(&d, Do::MoveTo { actor: actor.into(), x: number(&x), y: number(&y), seconds: number(&seconds), ease: "smooth".into() });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use winthemr_theme::scene::{Actor, Scene};

    #[test]
    fn sees_the_stage_and_gives_orders() {
        let stage = Stage::new(&Scene { actors: vec![Actor { id: "duck".into(), x: 40.0, ..Default::default() }], ..Default::default() }, 1);
        let state = BTreeMap::from([("n".to_string(), Json::from(2))]);
        let source = r#"fn click(who) { if who == "duck" { set("n", prop("n") + 1); say(who, `at ${actor("duck").x}`); move_to("duck", 5, 6.5, 1); signal("quack"); } }"#;
        let mut s = SceneScript::new("test", source, &[]).unwrap();
        assert!(s.names().contains(&"duck".to_string()) && !s.ticks());
        s.happen(&Happening::click("duck", &["bird"]), Seen::new(&stage, None, &state));
        let orders = s.take_orders(vec![]);
        assert_eq!(orders.len(), 3);
        assert!(matches!(&orders[0].what, Do::Say { text, .. } if text == "at 40.0"), "{:?}", orders[0].what);
        assert_eq!(s.changes(&state), [("n".to_string(), Json::from(3))]);
    }
    #[test]
    fn asking_for_too_much_is_cut_off() {
        let mut s = SceneScript::new("test", r#"fn tick() { for i in 0..5000 { spawn("a"); } }"#, &[]).unwrap();
        s.tick(Seen::default());
        assert_eq!(s.take_orders(vec![]).len(), MOST_ORDERS);
    }
}
