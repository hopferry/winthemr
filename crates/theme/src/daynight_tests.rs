use super::*;
use crate::{builtin, safe, validate, validate_in, OtherSide, Wallpaper, WallpaperSlot};

fn two_sides(main: MainSide) -> Theme {
    let mut t = Theme::default();
    (t.meta.id, t.meta.name) = ("two".into(), "Two".into());
    t.palette.insert("bg".into(), "#F4F4F0".into());
    t.wallpapers = vec![WallpaperSlot { source: Wallpaper::Color { color: "$bg".into() }, ..Default::default() }];
    let palette = [("bg".to_string(), "#101010".to_string())].into();
    t.day_night = Some(DayNight { on: true, main, other: OtherSide { palette, dim: 0.35, ..Default::default() }, ..Default::default() });
    t
}

#[test]
fn both_ways() {
    for (main, other_at_night) in [(MainSide::Day, true), (MainSide::Night, false)] {
        let t = two_sides(main);
        let (own, other) = (t.side(!other_at_night), t.side(other_at_night));
        assert!(own.palette == t.palette && own.wallpapers == t.wallpapers && own.day_night.is_none());
        assert!(other.palette["bg"] == "#101010" && other.palette["accent"] == t.palette["accent"]);
        assert!(other.wallpapers[0].source == t.wallpapers[0].source && other.wallpapers[0].dim == 0.35 && other.day_night.is_none());
        assert!(own.windows.dark_apps == Some(false) && other.windows.dark_apps == Some(true) && other.windows.dark_system == Some(true));
        assert_eq!(other.side(true), other);
    }
}

#[test]
fn windows_and_wallpapers_of_a_side() {
    let mut t = two_sides(MainSide::Day);
    t.windows.dark_system = Some(true);
    assert_eq!(t.side(false).windows.dark_system, Some(true));
    let d = t.day_night.as_mut().unwrap();
    d.windows = false;
    d.other.wallpapers = vec![WallpaperSlot { monitor: Some(1), ..Default::default() }];
    assert_eq!(t.side(true).windows, t.windows);
    assert_eq!(t.side(true).wallpapers[0].monitor, Some(1));
    // Off means one side, and an older look has none.
    t.day_night.as_mut().unwrap().on = false;
    assert_eq!(t.side(true).palette, t.palette);
    let old: Theme = serde_json::from_str(r##"{"palette":{"accent":"#112233"},"wallpapers":[{"source":{"type":"color","color":"$accent"}}]}"##).unwrap();
    assert!(old.day_night.is_none() && old.side(true) == old);
    let odd: DayNight = serde_json::from_str(r#"{"on":true}"#).unwrap();
    assert!(odd.windows && odd.day_from == "07:00" && odd.night_from == "20:00" && odd.when == SideTimes::Sun);
    assert!(builtin::themes().iter().all(|t| t.day_night.is_none()));
}

fn at(text: &str) -> DateTime { DateTime::parse(text, 120).unwrap() }

#[test]
fn set_times() {
    let d = DayNight { when: SideTimes::Times, ..Default::default() };
    for (time, night) in [("06:59", true), ("07:00", false), ("19:59", false), ("20:00", true), ("00:00", true)] { assert_eq!(d.is_night(&at(&format!("2025-05-02T{time}")), None), night, "{time}"); }
    // The next change is where the answer changes, from any second of the day.
    for (day, night) in [("07:00", "20:00"), ("22:15", "03:30"), ("00:00", "12:00")] {
        let d = DayNight { day_from: day.into(), night_from: night.into(), ..d.clone() };
        for second in (0..86_400).step_by(733) {
            let now = DateTime::from_unix(at("2025-05-02T00:00").unix() + second, 120);
            let next = d.next(&now, None).unwrap();
            let night = |t| d.is_night(&DateTime::from_unix(t, 120), None);
            assert!(next > now.unix() && night(next) != night(now.unix()) && night(next - 1) == night(now.unix()), "{day} {night_from} {second}", night_from = d.night_from);
        }
    }
    let same = DayNight { night_from: "07:00".into(), ..d.clone() };
    assert!(!same.is_night(&at("2025-05-02T03:00"), None) && same.next(&at("2025-05-02T03:00"), None).is_none());
    let broken = DayNight { night_from: "late".into(), ..d };
    assert!(!broken.is_night(&at("2025-05-02T23:00"), None) && broken.next(&at("2025-05-02T03:00"), None).is_none());
}

#[test]
fn with_the_sun() {
    let d = DayNight::default();
    let berlin = Place { lat: 52.5, lon: 13.4 };
    // Light until about half past nine in June, which set times would miss.
    assert!(!d.is_night(&at("2025-06-20T21:00"), Some(berlin)) && d.is_night(&at("2025-06-20T22:00"), Some(berlin)));
    assert!(d.is_night(&at("2025-06-20T21:00"), None));
    let set = d.next(&at("2025-06-20T21:00"), Some(berlin)).unwrap();
    assert!((set - at("2025-06-20T21:33").unix()).abs() < 180);
    // Places belong to the sun, not to set times.
    let times = DayNight { when: SideTimes::Times, ..d };
    assert!(times.is_night(&at("2025-06-20T21:00"), Some(berlin)));
}

/// Nothing hides on the side that is not shown, on or off.
#[test]
fn the_other_side_is_searched_too() {
    let scene = |target: &str| -> Wallpaper { serde_json::from_value(serde_json::json!({ "type": "scene",
        "actors": [{ "id": "a", "look": { "type": "layers", "layers": [{ "onClick": { "type": "open", "target": target } }] } }],
        "rules": [{ "when": [], "run": [{ "do": { "type": "act", "action": { "type": "open", "target": target } } }, { "do": { "type": "act", "action": { "type": "applyTheme", "id": "\\\\evil\\look" } } }] }] })).unwrap() };
    for on in [true, false] {
        let mut t = two_sides(MainSide::Day);
        let d = t.day_night.as_mut().unwrap();
        d.on = on;
        d.other.wallpapers = vec![WallpaperSlot { source: scene(r"C:\Users\Public\bad.exe"), ..Default::default() }];
        assert_eq!(safe::disarm(&mut t, safe::may_share), [r"C:\Users\Public\bad.exe", r"\\evil\look"]);
        let left = serde_json::to_string(&t).unwrap();
        assert!(!left.contains("bad.exe") && !left.contains("evil"), "{left}");
        assert!(!serde_json::to_string(&t.side(true)).unwrap().contains("bad.exe"));
        assert!(safe::disarm(&mut t, safe::may_share).is_empty());
    }
}

#[test]
fn mistakes_on_the_other_side_are_found() {
    let paths = |edit: &dyn Fn(&mut DayNight)| { let mut t = two_sides(MainSide::Day); edit(t.day_night.as_mut().unwrap()); validate(&t).into_iter().map(|p| p.path).collect::<Vec<_>>() };
    assert_eq!(paths(&|_| {}), Vec::<String>::new());
    assert_eq!(paths(&|d| d.night_from = "25:00".into()), ["dayNight.nightFrom"]);
    assert_eq!(paths(&|d| d.other.dim = f32::NAN), ["dayNight.other.dim"]);
    assert_eq!(paths(&|d| { d.other.palette.insert("text".into(), "nope".into()); }), ["dayNight.other.palette.text"]);
    let image = |asset: &str| Wallpaper::Image { asset: asset.into(), fit: Default::default(), parallax: 0.0, blur: 0.0, dim: 0.0 };
    let slot = |source| WallpaperSlot { source, ..Default::default() };
    assert_eq!(paths(&|d| { d.on = false; d.other.wallpapers = vec![slot(image("../../secret.png"))]; }), ["dayNight.other.wallpapers[0]"]);
    assert_eq!(paths(&|d| d.other.wallpapers = vec![slot(Wallpaper::Color { color: "$night".into() })]), ["dayNight.other.wallpapers[0]"]);
    // A colour that only the other side has may be used there.
    assert!(paths(&|d| { d.other.palette.insert("night".into(), "#000000".into()); d.other.wallpapers = vec![slot(Wallpaper::Color { color: "$night".into() })]; }).is_empty());
    // A file that is not there.
    let mut t = two_sides(MainSide::Day);
    t.day_night.as_mut().unwrap().other.wallpapers = vec![slot(image("assets/gone.png"))];
    assert_eq!(validate_in(&t, std::env::temp_dir()).len(), 1);
}
