use super::*;
use crate::{rules::Happening as H, scene::*};

const MEADOW: [[f32; 2]; 4] = [[100.0, 600.0], [900.0, 600.0], [900.0, 900.0], [100.0, 900.0]];

fn frames(list: &[u32], fps: f32, repeat: bool) -> Frames { Frames { frames: list.to_vec(), fps, repeat, then: None } }
fn sheep() -> Actor {
    let animations = [("idle", frames(&[4, 5], 2.0, true)), ("walk", frames(&[0, 1, 2, 3], 8.0, true)), ("held", frames(&[9], 1.0, true)), ("land", frames(&[10, 11], 8.0, false)), ("sleep", frames(&[6, 7], 1.0, true)), ("happy", frames(&[8], 1.0, true))]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    Actor { id: "sheep".into(), tags: vec!["animal".into()], x: 500.0, y: 750.0, width: 100.0, height: 100.0,
        look: Look::Sprite { asset: "a.png".into(), columns: 4, rows: 3, animations }, moves: vec![Move::Wander { zone: Some("meadow".into()), speed: 60.0, rest: 1.0 }],
        grab: Some(Grab { zone: Some("meadow".into()), gravity: true, ..Default::default() }), ..Default::default() }
}
fn scene(actors: Vec<Actor>) -> Scene { Scene { width: 1000.0, height: 1000.0, zones: vec![Zone { id: "meadow".into(), points: MEADOW.to_vec() }], actors, ..Default::default() } }
fn noon() -> Input { Input { minute: 720.0, ..Default::default() } }
fn run(s: &mut Stage, seconds: f32) { for _ in 0..(seconds / STEP) as u32 { s.advance(STEP, &noon()); } }
fn all(_: &View, _: f32, _: f32) -> bool { true }
fn names(list: Vec<H>) -> Vec<String> { list.iter().map(|h| format!("{h:?}").split([' ', '{']).next().unwrap().to_string()).collect() }

#[test]
fn a_flock_strolls_inside_its_zone() {
    let mut s = Stage::new(&scene(vec![Actor { count: 12, ..sheep() }]), 7);
    assert_eq!(s.bodies().len(), 12);
    let start: Vec<_> = s.bodies().iter().map(|b| (b.x, b.y)).collect();
    let mut walked = [0.0f32; 12];
    let (mut paused, mut walking) = (0, 0);
    for _ in 0..60 * 60 {
        let before: Vec<_> = s.bodies().iter().map(|b| (b.x, b.y)).collect();
        s.advance(STEP, &noon());
        for (i, b) in s.bodies().iter().enumerate() {
            assert!((99.0..=901.0).contains(&b.x) && (599.0..=901.0).contains(&b.y), "{i} left the meadow: {} {}", b.x, b.y);
            let d = (b.x - before[i].0).hypot(b.y - before[i].1);
            assert!(d <= 60.0 * STEP * 1.1, "no jumps");
            walked[i] += d;
            if b.animation() == "walk" { walking += 1; } else { paused += 1; }
        }
    }
    assert!(walked.iter().all(|w| *w > 200.0), "{walked:?}");
    assert!(walking > 5000 && paused > 5000, "walks and rests: {walking} {paused}");
    assert!(start.iter().zip(s.bodies()).any(|(a, b)| (a.0 - b.x).abs() > 50.0));
}

#[test]
fn it_faces_where_it_walks() {
    let mut s = Stage::new(&scene(vec![sheep()]), 3);
    for _ in 0..60 * 40 {
        let x = s.bodies()[0].x;
        s.advance(STEP, &noon());
        let v = &s.views()[0];
        if (s.bodies()[0].x - x).abs() > 0.8 { assert_eq!(v.mirrored, s.bodies()[0].x < x); }
    }
}

#[test]
fn the_same_seed_gives_the_same_scene_at_any_frame_rate() {
    let scene = scene(vec![Actor { count: 5, ..sheep() }]);
    let at = |fps: f32| { let mut s = Stage::new(&scene, 99); for _ in 0..(20.0 * fps) as u32 { s.advance(1.0 / fps, &noon()); } s.bodies().iter().map(|b| (b.x.round(), b.y.round())).collect::<Vec<_>>() };
    assert_eq!(at(60.0), at(30.0));
    assert_eq!(at(60.0), at(10.0));
}

#[test]
fn picked_up_and_dropped_it_falls_and_lands() {
    let mut s = Stage::new(&scene(vec![sheep()]), 1);
    run(&mut s, 0.1);
    let uid = s.at((500.0, 700.0), all).expect("it takes the pointer");
    s.press(uid, (500.0, 700.0), 0.0);
    for i in 1..=30 { s.drag((500.0, 700.0 - i as f32 * 10.0), i as f64 / 60.0, 4.0); s.advance(STEP, &noon()); }
    assert_eq!(s.body(uid).unwrap().animation(), "held");
    // Held still, then let go: straight down.
    for i in 31..=50 { s.drag((500.0, 400.0), i as f64 / 60.0, 4.0); s.advance(STEP, &noon()); }
    s.release((500.0, 400.0), 51.0 / 60.0);
    let x = s.body(uid).unwrap().x;
    run(&mut s, 0.1);
    assert!(s.body(uid).unwrap().y < 600.0, "still in the air");
    run(&mut s, 1.0);
    let b = s.body(uid).unwrap();
    assert!((b.y - 600.0).abs() < 1.5 && (b.x - x).abs() < 1.5, "lands on the edge of the meadow below: {} {}", b.x, b.y);
    let h = s.take_happenings();
    assert_eq!(names(h.clone()), ["HoverStart", "Grabbed", "Dropped", "Landed"]);
    assert!(matches!(&h[2], H::Dropped { who, on } if who[..2] == ["sheep", "animal"] && on == &["meadow"]));
}

#[test]
fn thrown_out_of_the_meadow_it_comes_back() {
    let mut s = Stage::new(&scene(vec![sheep()]), 1);
    run(&mut s, 0.1);
    let uid = s.bodies()[0].uid;
    s.press(uid, (500.0, 700.0), 0.0);
    for i in 1..=8 { s.drag((500.0 + i as f32 * 18.0, 700.0 - i as f32 * 4.0), i as f64 / 60.0, 4.0); s.advance(STEP, &noon()); }
    s.release((644.0, 668.0), 8.0 / 60.0);
    run(&mut s, 0.3);
    assert!(s.body(uid).unwrap().x > 850.0, "it flies: {}", s.body(uid).unwrap().x);
    run(&mut s, 2.4);
    let b = s.body(uid).unwrap();
    assert!((b.x - 500.0).abs() < 30.0 && (b.y - 750.0).abs() < 30.0, "back where it was: {} {}", b.x, b.y);
}

#[test]
fn without_gravity_a_throw_glides_to_a_stop() {
    let puck = Actor { id: "puck".into(), moves: vec![], grab: Some(Grab { bounce: 0.8, ..Default::default() }), look: Look::Area, ..sheep() };
    let mut s = Stage::new(&scene(vec![puck]), 1);
    let uid = s.bodies()[0].uid;
    s.press(uid, (500.0, 700.0), 0.0);
    for i in 1..=6 { s.drag((500.0 + i as f32 * 20.0, 700.0), i as f64 / 60.0, 4.0); }
    s.release((620.0, 700.0), 6.0 / 60.0);
    run(&mut s, 3.0);
    let x = s.body(uid).unwrap().x;
    assert!(x > 700.0 && x <= 1000.0, "{x}");
    assert_eq!(s.quiet_for(), None, "and then nothing moves");
}

#[test]
fn a_click_is_not_a_grab() {
    let mut s = Stage::new(&scene(vec![sheep()]), 1);
    run(&mut s, 0.1);
    let uid = s.bodies()[0].uid;
    s.press(uid, (500.0, 700.0), 0.0);
    s.drag((502.0, 701.0), 0.05, 4.0);
    s.release((502.0, 701.0), 0.1);
    assert_eq!(names(s.take_happenings()), ["HoverStart", "Click"]);
    run(&mut s, 0.1);
    assert_eq!(s.body(uid).unwrap().animation(), "happy");
    // Holding still for a moment picks it up as well.
    s.press(uid, (500.0, 700.0), 1.0);
    run(&mut s, 0.4);
    assert!(s.body(uid).unwrap().is_in_hand());
    s.cancel();
    assert!(!s.body(uid).unwrap().is_in_hand());
}

#[test]
fn double_clicks_only_where_a_rule_wants_them() {
    let click = |s: &mut Stage, t: f64| { let uid = s.bodies()[0].uid; s.press(uid, (500.0, 700.0), t); s.release((500.0, 700.0), t + 0.05); };
    let mut one = scene(vec![sheep()]);
    let mut s = Stage::new(&one, 1);
    click(&mut s, 1.0); click(&mut s, 1.2);
    assert_eq!(names(s.take_happenings()), ["HoverStart", "Click", "Click"]);
    one.rules = vec![Rule { when: vec![Trigger::DoubleClick { actor: "animal".into() }], ..Default::default() }];
    let mut s = Stage::new(&one, 1);
    click(&mut s, 1.0); click(&mut s, 1.2); click(&mut s, 1.4);
    assert_eq!(names(s.take_happenings()), ["HoverStart", "Click", "DoubleClick", "Click"]);
}

#[test]
fn pages_change_and_hide_the_rest() {
    let tile = |id: &str, page: &str| Actor { id: id.into(), page: Some(page.into()), look: Look::Area, hover: Some(Hover::default()), ..Default::default() };
    let mut menu = scene(vec![tile("play", "home"), tile("volume", "settings"), Actor { id: "logo".into(), ..Default::default() }]);
    menu.pages = vec!["home".into(), "settings".into()];
    menu.page_change = "slide".into();
    let mut s = Stage::new(&menu, 1);
    let ids = |s: &Stage| s.views().iter().map(|v| s.scene.actors[v.actor].id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&s), ["play", "logo"]);
    assert!(s.carry_out(&Do::Page { page: "settings".into() }, &[]));
    run(&mut s, 0.2);
    assert_eq!(ids(&s).len(), 3, "both pages while it slides");
    assert_eq!(s.at((960.0, 650.0), all), None, "no clicks in the middle of it");
    run(&mut s, 0.5);
    assert_eq!(ids(&s), ["volume", "logo"]);
    assert_eq!(s.quiet_for(), None);
    assert_eq!(names(s.take_happenings()), ["PageOpened"]);
    s.open_page("nowhere");
    assert_eq!(s.page(), "settings");
    s.open_page("next");
    assert_eq!(s.page(), "home");
}

#[test]
fn rules_reach_one_copy_or_all() {
    let mut s = Stage::new(&scene(vec![Actor { count: 3, moves: vec![], ..sheep() }]), 1);
    let by = s.who(&s.bodies()[1]);
    let hide = Do::Hide { actor: "animal".into() };
    s.carry_out(&hide, &by);
    run(&mut s, 0.5);
    assert_eq!(s.views().len(), 2, "only the one that was clicked");
    s.carry_out(&hide, &[]);
    run(&mut s, 0.5);
    assert!(s.views().is_empty());
}

#[test]
fn things_a_rule_can_do() {
    let mut s = Stage::new(&scene(vec![Actor { moves: vec![], ..sheep() }, Actor { id: "egg".into(), count: 0, zone: Some("meadow".into()), ..Default::default() }]), 1);
    let ok = |s: &mut Stage, d: Do| assert!(s.carry_out(&d, &[]));
    let sheep = || "sheep".to_string();
    ok(&mut s, Do::MoveTo { actor: sheep(), x: 200.0, y: 800.0, seconds: 1.0, ease: "bounce".into() });
    ok(&mut s, Do::Tween { actor: sheep(), property: "opacity".into(), to: 0.5, seconds: 0.5, ease: String::new() });
    ok(&mut s, Do::Say { actor: sheep(), text: "Baa".into(), seconds: 2.0 });
    ok(&mut s, Do::Burst { actor: sheep(), style: "hearts".into(), colors: vec![] });
    for _ in 0..30 { ok(&mut s, Do::Spawn { actor: "egg".into(), at_pointer: false, limit: 4 }); }
    run(&mut s, 1.1);
    assert_eq!(s.bodies().len(), 5, "no more than the limit");
    let v = s.views().into_iter().find(|v| v.actor == 0).unwrap();
    assert!((v.x - 200.0).abs() < 1.0 && (v.opacity - 0.5).abs() < 0.01);
    assert_eq!(v.bubble.unwrap().text, "Baa");
    ok(&mut s, Do::Remove { actor: "egg".into() });
    run(&mut s, 3.0);
    assert_eq!(s.bodies().len(), 1);
    assert!(s.sparks().is_empty() && s.views()[0].bubble.is_none());
    assert!(!s.carry_out(&Do::Signal { name: "x".into() }, &[]), "not the stage's job");
}

#[test]
fn a_forced_animation_plays_once_and_gives_way() {
    let mut s = Stage::new(&scene(vec![Actor { moves: vec![], ..sheep() }]), 1);
    s.carry_out(&Do::Animate { actor: "sheep".into(), animation: "land".into() }, &[]);
    run(&mut s, 0.1);
    assert_eq!(s.views()[0].cell, Some(10));
    run(&mut s, 0.1);
    assert_eq!(s.views()[0].cell, Some(11));
    run(&mut s, 0.2);
    assert_eq!(s.views()[0].animation, "idle");
    s.carry_out(&Do::Animate { actor: "sheep".into(), animation: "nonsense".into() }, &[]);
    run(&mut s, 0.1);
    assert_eq!(s.views()[0].animation, "idle");
}

#[test]
fn sheep_sleep_at_night_and_wake_when_touched() {
    let mut s = Stage::new(&scene(vec![Actor { moves: vec![], ..sheep() }]), 1);
    for _ in 0..70 * 60 { s.advance(STEP, &Input { minute: 60.0, ..Default::default() }); }
    assert!(s.bodies()[0].is_asleep());
    assert_eq!(s.views()[0].animation, "sleep");
    let uid = s.bodies()[0].uid;
    s.hover(Some(uid));
    run(&mut s, 0.1);
    assert_eq!(s.views()[0].animation, "idle");
}

#[test]
fn following_fleeing_and_meeting() {
    let dot = |id: &str, x: f32, moves: Vec<Move>| Actor { id: id.into(), x, y: 700.0, width: 50.0, height: 50.0, moves, ..Default::default() };
    let mut one = scene(vec![dot("fox", 200.0, vec![Move::Follow { target: "hen".into(), speed: 200.0, distance: 0.0 }]), dot("hen", 700.0, vec![]), dot("mouse", 500.0, vec![Move::Flee { target: "pointer".into(), speed: 100.0, distance: 80.0 }])]);
    one.rules = vec![Rule { when: vec![Trigger::Meets { actor: "hen".into(), other: "fox".into() }, Trigger::Enters { actor: "fox".into(), zone: "meadow".into() }], ..Default::default() }];
    let mut s = Stage::new(&one, 1);
    run(&mut s, 5.0);
    assert!((s.bodies()[0].x - 700.0).abs() < 25.0);
    let h = s.take_happenings();
    assert_eq!(names(h), ["Meets"], "once, and being in the meadow from the start is no news");
    assert_eq!(s.quiet_for(), None);
    for _ in 0..120 { s.advance(STEP, &Input { pointer: Some((490.0, 675.0)), ..noon() }); }
    assert!(s.bodies()[2].x > 565.0, "{}", s.bodies()[2].x);
}

#[test]
fn paths_drifting_and_loops() {
    let dot = |moves: Vec<Move>| Actor { id: "a".into(), x: 0.0, y: 500.0, width: 100.0, height: 50.0, moves, ..Default::default() };
    let points = vec![[0.0, 500.0], [300.0, 500.0], [300.0, 200.0]];
    let mut s = Stage::new(&scene(vec![dot(vec![Move::Path { points: points.clone(), speed: 200.0, repeat: "once".into() }])]), 1);
    run(&mut s, 5.0);
    let at = (s.bodies()[0].x, s.bodies()[0].y);
    assert!((at.0 - 300.0).abs() < 3.0 && (at.1 - 200.0).abs() < 3.0, "{at:?}");
    assert_eq!(s.quiet_for(), None);
    let mut s = Stage::new(&scene(vec![dot(vec![Move::Path { points, speed: 200.0, repeat: "backAndForth".into() }])]), 1);
    let mut top = 0;
    for _ in 0..60 * 20 { let y = s.bodies()[0].y; s.advance(STEP, &noon()); if y > 210.0 && s.bodies()[0].y <= 210.0 { top += 1; } }
    assert!(top >= 2, "back and forth again: {top}");
    let mut s = Stage::new(&scene(vec![dot(vec![Move::Drift { x: 300.0, y: 0.0 }])]), 1);
    let mut seen = (f32::MAX, f32::MIN);
    for _ in 0..600 { s.advance(STEP, &noon()); let x = s.bodies()[0].x; seen = (seen.0.min(x), seen.1.max(x)); }
    assert!(seen.0 <= -45.0 && seen.1 >= 1045.0, "all the way out on both sides: {seen:?}");
    let mut s = Stage::new(&scene(vec![dot(vec![Move::Loop { kind: "float".into(), amount: 10.0, seconds: 2.0 }])]), 1);
    let rest = s.views()[0].y;
    run(&mut s, 0.5);
    assert!((s.views()[0].y - (rest - 10.0)).abs() < 0.5);
}

#[test]
fn an_endless_strip_has_no_gaps() {
    for (x, y) in [(170.0, 0.0), (-170.0, 0.0), (0.0, 130.0), (0.0, -130.0)] {
        // Two pictures as large as the stage, side by side.
        let part = |id: &str, n: f32| Actor { id: id.into(), x: if x == 0.0 { 500.0 } else { 500.0 + n * 1000.0 }, y: if y == 0.0 { 1000.0 } else { 1000.0 + n * 1000.0 }, width: 1000.0, height: 1000.0, moves: vec![Move::Drift { x, y }], ..Default::default() };
        let mut s = Stage::new(&Scene { width: 1000.0, height: 1000.0, ..scene(vec![part("a", 0.0), part("b", 1.0)]) }, 1);
        for _ in 0..60 * 40 {
            s.advance(STEP, &noon());
            let b = s.bodies();
            let apart = (b[0].x - b[1].x).abs() + (b[0].y - b[1].y).abs();
            assert!((apart - 1000.0).abs() < 0.1, "{apart} apart");
        }
    }
}

#[test]
fn conditions_hide_actors() {
    let one = Scene { state: [("on".to_string(), serde_json::json!(false))].into(), ..scene(vec![Actor { id: "a".into(), visible: Some("{state.on}".into()), ..Default::default() }]) };
    let mut p = Play::new(&one, &Memory::default(), 1, 0.0, &Here);
    assert!(p.stage.views().is_empty(), "hidden from the first picture on");
    assert_eq!(p.stage.quiet_for(), None);
    p.set_state("on", serde_json::json!(true), 0.0, &Here);
    p.advance(1.0, &noon(), 1.0, &Here);
    assert_eq!(p.stage.views().len(), 1);
    p.set_state("on", serde_json::json!(false), 1.0, &Here);
    p.advance(1.0, &noon(), 2.0, &Here);
    assert!(p.stage.views().is_empty());
}

#[test]
fn quiet_scenes_need_no_frames() {
    let still = Stage::new(&scene(vec![Actor { id: "tree".into(), look: Look::Picture { asset: "t.png".into() }, ..Default::default() }]), 1);
    assert_eq!(still.quiet_for(), None);
    // A resting sheep only needs its two idle pictures a second.
    let mut s = Stage::new(&scene(vec![Actor { moves: vec![], ..sheep() }]), 1);
    let (mut left, mut looks) = (10.0f32, 0);
    while left > 0.0 { let t = s.quiet_for().expect("it breathes").max(STEP); s.advance(t, &noon()); left -= t; looks += 1; }
    assert!((18..=30).contains(&looks), "{looks} looks in ten seconds");
    // Switched off, it stands still but can still be picked up.
    let mut off = scene(vec![sheep()]);
    off.animated = false;
    let mut s = Stage::new(&off, 1);
    run(&mut s, 5.0);
    assert_eq!((s.quiet_for(), s.bodies()[0].x), (None, 500.0));
    assert!(s.at((500.0, 700.0), all).is_some());
    off.interactive = false;
    assert_eq!(Stage::new(&off, 1).at((500.0, 700.0), all), None);
}

#[test]
fn places_are_remembered() {
    let mut a = sheep();
    a.moves.clear();
    a.grab = Some(Grab { remember: true, throw: false, ..Default::default() });
    let one = scene(vec![Actor { count: 2, ..a }]);
    let mut s = Stage::new(&one, 1);
    let uid = s.bodies()[1].uid;
    let from = (s.bodies()[1].x, s.bodies()[1].y - 50.0);
    s.press(uid, from, 0.0);
    s.drag((300.0, 300.0), 0.1, 4.0);
    s.release((300.0, 300.0), 0.5);
    run(&mut s, 0.5);
    assert!(s.take_places_changed());
    let saved = serde_json::to_string(&s.places()).unwrap();
    let mut t = Stage::new(&one, 5);
    t.set_places(&serde_json::from_str(&saved).unwrap());
    assert!((t.bodies()[1].x - 300.0).abs() < 1.0 && (t.bodies()[1].y - 350.0).abs() < 1.0);
}

#[test]
fn nonsense_does_not_hurt() {
    let bad = f32::NAN;
    let mut a = sheep();
    (a.x, a.width, a.height, a.count) = (bad, -5.0, f32::INFINITY, u32::MAX);
    a.moves = vec![Move::Wander { zone: Some("nowhere".into()), speed: bad, rest: -1.0 }, Move::Path { points: vec![], speed: 1.0, repeat: "?".into() }, Move::Path { points: vec![[bad, 1.0], [2.0, 2.0]], speed: 1e30, repeat: "backAndForth".into() },
        Move::Loop { kind: "?".into(), amount: bad, seconds: 0.0 }, Move::Follow { target: "sheep".into(), speed: 50.0, distance: bad }, Move::Drift { x: bad, y: 1e30 }];
    a.look = Look::Sprite { asset: String::new(), columns: 0, rows: u32::MAX, animations: [("idle".to_string(), Frames { frames: vec![], fps: 0.0, ..Default::default() }), ("walk".to_string(), Frames { frames: vec![9999], fps: bad, ..Default::default() })].into() };
    let mut one = scene(vec![a.clone(), Actor { id: String::new(), ..a }]);
    (one.width, one.height) = (0.0, bad);
    one.zones.push(Zone { id: "line".into(), points: vec![[0.0, 0.0], [1.0, 1.0]] });
    let mut s = Stage::new(&one, 1);
    assert!(s.bodies().len() <= MOST_BODIES);
    for _ in 0..40 { s.advance(0.1, &Input { pointer: Some((bad, 1.0)), loudness: bad, minute: bad }); }
    s.press(12345, (0.0, 0.0), 0.0); s.release((bad, bad), 0.0);
    let uid = s.bodies()[0].uid;
    s.press(uid, (0.0, 0.0), 0.0); s.drag((1e30, 5.0), 0.0, 1.0); s.release((3.0, 3.0), -1.0);
    for d in [Do::Tween { actor: "sheep".into(), property: "?".into(), to: bad, seconds: bad, ease: "?".into() }, Do::MoveTo { actor: "sheep".into(), x: bad, y: bad, seconds: -1.0, ease: "?".into() }, Do::Spawn { actor: "?".into(), at_pointer: true, limit: u32::MAX }] { s.carry_out(&d, &[]); }
    s.advance(1.0, &noon());
    assert!(s.views().iter().all(|v| v.x.is_finite() && v.y.is_finite() && v.width.is_finite() && v.height.is_finite()));
}

#[test]
fn light_blends_over_midnight() {
    let light = |at: &str, color: &str| Light { at: at.into(), color: color.into() };
    let color = |c: &str| crate::try_resolve_color(&Default::default(), c).unwrap();
    let all = [light("06:00", "#00000000"), light("22:00", "#0000FFFF"), light("oops", "#FFFFFFFF")];
    assert_eq!(light_at(&all, 360.0, color).unwrap()[3], 0.0);
    let two = light_at(&all, 120.0, color).unwrap();
    assert!((two[3] - 0.5).abs() < 0.01 && two[2] > 0.99, "{two:?}");
    assert_eq!(light_at(&[], 0.0, color), None);
}

struct Here;
impl crate::binding::Lookup for Here {
    fn get(&self, _: &str) -> Option<crate::binding::Value> { None }
    fn now(&self) -> crate::binding::DateTime { crate::binding::DateTime { year: 2026, month: 5, day: 21, hour: 12, minute: 0, second: 0, offset: 0 } }
}
impl crate::rules::World for Here {}

#[test]
fn a_scene_from_the_docs_plays() {
    let one: Scene = serde_json::from_value(serde_json::json!({
        "width": 1000, "height": 1000, "zones": [{ "id": "meadow", "points": MEADOW }], "state": { "eggs": 0 }, "remember": ["eggs"],
        "actors": [
            { "id": "hen", "x": 500, "y": 700, "width": 100, "height": 100, "grab": { "zone": "meadow" } },
            { "id": "egg", "count": 0, "zone": "meadow" }],
        "rules": [
            { "when": [{ "type": "click", "actor": "hen" }], "run": [{ "do": { "type": "add", "name": "eggs", "by": 1 } }, { "do": { "type": "spawn", "actor": "egg" } },
                { "do": { "type": "say", "actor": "hen", "text": "{state.eggs} eggs" } }, { "after": 1, "do": { "type": "sound", "sounds": ["assets/a.wav"] } }] },
            { "when": [{ "type": "becomes", "value": "state.eggs", "is": ">=", "to": 2 }], "run": [{ "do": { "type": "burst", "actor": "hen", "style": "confetti" } }] }]
    })).unwrap();
    let mut p = Play::new(&one, &Memory::default(), 1, 0.0, &Here);
    let uid = p.stage.bodies()[0].uid;
    for t in [0.0, 1.0] { p.stage.press(uid, (500.0, 650.0), t); p.stage.release((500.0, 650.0), t); p.advance(STEP, &noon(), t, &Here); }
    assert_eq!(p.stage.bodies().len(), 3);
    assert!(!p.stage.sparks().is_empty());
    assert_eq!(p.stage.views().iter().find_map(|v| v.bubble.as_ref()).unwrap().text, "2 eggs");
    assert_eq!(p.take_memory().unwrap().state["eggs"], 2);
    assert!(p.take_memory().is_none());
    assert!(matches!(p.advance(STEP, &noon(), 2.5, &Here)[0].what, Do::Sound { .. }), "sounds are for somebody else");
    let problems = |edit: &dyn Fn(&mut Scene)| { let mut s = one.clone(); edit(&mut s); let t = crate::Theme { wallpapers: vec![crate::WallpaperSlot { source: crate::Wallpaper::Scene(Box::new(s)), ..Default::default() }], ..Default::default() }; crate::validate(&t).into_iter().filter(|p| p.path.starts_with("wallpapers")).map(|p| p.message).collect::<Vec<_>>() };
    assert_eq!(problems(&|_| {}), Vec::<String>::new());
    assert_eq!(problems(&|s| s.actors[0].id = "cock".into()).len(), 3);
}

#[test]
fn an_edited_scene_goes_on() {
    let mut scene = Scene { actors: vec![Actor { id: "a".into(), moves: vec![Move::Drift { x: 50.0, y: 0.0 }], ..Default::default() }, Actor { id: "b".into(), x: 10.0, ..Default::default() }], ..Default::default() };
    let mut old = Stage::new(&scene, 1);
    old.advance(2.0, &Input::default());
    scene.actors[0].opacity = 0.5;
    scene.actors[1].x = 20.0;
    let mut new = Stage::new(&scene, 1);
    new.go_on_from(&old);
    assert_eq!((new.bodies()[0].x, new.bodies()[1].x), (old.bodies()[0].x, 20.0));
}
