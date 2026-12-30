//! `arrange-cases.json` says where windows go and how movements run. The studio
//! checks its TypeScript version against the same file. After a deliberate
//! change, write it again with `UPDATE_CASES=1 cargo test -p winthemr-theme --test arrange`.
use serde::{Deserialize, Serialize};
use winthemr_theme::{arrange::{ease, places, Place, CURVES, LAYOUTS}, Arrange};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case { layout: String, main_side: String, count: usize, scale: f32, margin_when_alone: bool, places: Vec<Place> }
#[derive(Serialize, Deserialize)]
struct Curve { curve: String, values: Vec<f32> }
#[derive(Serialize, Deserialize)]
struct Cases { room: Place, layouts: Vec<Case>, curves: Vec<Curve> }

fn now() -> Cases {
    let room = Place { x: 0.0, y: 0.0, w: 1920.0, h: 1032.0 };
    let mut layouts = vec![];
    for layout in LAYOUTS {
        for (main_side, count, scale, margin_when_alone) in [("left", 1, 1.0, false), ("left", 2, 1.0, true), ("right", 3, 1.5, true), ("top", 5, 1.0, true), ("bottom", 8, 1.25, true)] {
            let a = Arrange { layout: layout.into(), main_side: main_side.into(), margin_when_alone, main_share: 60.0, gap: 10.0, margin: 16.0, ..Default::default() };
            layouts.push(Case { layout: layout.into(), main_side: main_side.into(), count, scale, margin_when_alone, places: places(&a, room, count, scale) });
        }
    }
    let curves = CURVES.map(|c| Curve { curve: c.into(), values: (0..=10).map(|i| ease(c, i as f32 / 10.0)).collect() }).into();
    Cases { room, layouts, curves }
}

#[test]
fn the_shared_cases_hold() {
    let (now, file) = (now(), concat!(env!("CARGO_MANIFEST_DIR"), "/tests/arrange-cases.json"));
    if std::env::var_os("UPDATE_CASES").is_some() { std::fs::write(file, serde_json::to_string(&now).unwrap() + "\n").unwrap(); }
    let kept: Cases = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert_eq!(kept.layouts.len(), now.layouts.len());
    for (k, n) in kept.layouts.iter().zip(&now.layouts) {
        assert_eq!(k.places.len(), n.places.len(), "{}", k.layout);
        for (a, b) in k.places.iter().zip(&n.places) { assert!(near(a.x, b.x) && near(a.y, b.y) && near(a.w, b.w) && near(a.h, b.h), "{} with {}: {a:?} {b:?}", k.layout, k.count); }
    }
    for (k, n) in kept.curves.iter().zip(&now.curves) { assert!(k.values.iter().zip(&n.values).all(|(a, b)| near(*a, *b)), "{}", k.curve); }
}
