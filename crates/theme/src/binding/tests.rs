use super::*;
use std::collections::BTreeMap;

struct Fake { now: DateTime, values: BTreeMap<&'static str, Value> }
impl Lookup for Fake {
    fn get(&self, source: &str) -> Option<Value> { self.values.get(source).cloned() }
    fn now(&self) -> DateTime { self.now }
}

/// Sunday 27 December 2026, 15:04:05, one hour ahead of UTC.
fn fake() -> Fake {
    let text = |s: &str| Value::Text(s.into());
    Fake {
        now: DateTime::parse("2026-12-27T15:04:05", 60).unwrap(),
        values: [
            ("cpu.percent", Value::Number(7.26)), ("weather.temp", Value::Number(-0.4)), ("ram.used", Value::Number(9.5 * 1024f64.powi(3))),
            ("net.down", Value::Number(1536.0)), ("media.title", text("A Very Long Song Name")), ("media.playing", Value::Bool(true)),
            ("media.position", Value::Duration(4505.0)), ("uptime", Value::Duration(93_784.0)), ("prop.city", text("Oslo")),
            ("prop.zone", Value::Number(9.0)), ("prop.day", text("2027-01-01")), ("media.artist", text("")), ("battery.charging", Value::Bool(false)),
        ].into(),
    }
}

fn render(text: &str) -> String { Template::parse(text).unwrap_or_else(|e| panic!("{text}: {e}")).render(&fake()) }

/// The studio runs the same file against its own code.
#[test]
fn shared_cases() {
    #[derive(serde::Deserialize)]
    struct Case { template: String, shows: String }
    let cases: Vec<Case> = serde_json::from_str(include_str!("../../tests/binding-cases.json")).unwrap();
    assert!(cases.len() > 40);
    for case in cases { assert_eq!(render(&case.template), case.shows, "{}", case.template); }
}

#[test]
fn mistakes_are_reported() {
    use BindingError::*;
    for (text, error) in [("{time", Unclosed), ("a } b", Unopened), ("{}", Empty), ("{cpu.magic}", UnknownSource("cpu.magic".into())),
        ("{cpu.percent:HH}", BadFormat("HH".into())), ("{time:QQ}", BadFormat("QQ".into())), ("{a{b}", Unclosed),
        ("{weather.day9.high}", UnknownSource("weather.day9.high".into())), ("{cpu.percent@4}", UnknownSource("cpu.percent@4".into())),
        ("{time@+99}", UnknownSource("time@+99".into())), ("{until@2026-02-30}", UnknownSource("until@2026-02-30".into()))] {
        assert_eq!(Template::parse(text), Err(error), "{text}");
    }
    assert_eq!(Template::parse_or_plain("{oops").render(&fake()), "{oops");
}

#[test]
fn numbers_for_gauges_keep_their_precision() {
    let number = |t: &str| Template::parse(t).unwrap().number(&fake());
    assert_eq!(number("{cpu.percent:0}"), Some(7.26));
    assert_eq!(number("{media.playing}"), Some(100.0));
    assert_eq!(number("40"), Some(40.0));
    assert_eq!(number("{gpu.percent}"), None);
    assert!((number("{hour.percent}").unwrap() - 6.805_555).abs() < 0.001);
}

#[test]
fn visibility() {
    let on = |t: &str| Template::parse(t).unwrap().is_on(&fake());
    assert!(on("{media.playing}") && on("{media.title}") && on("{!battery.charging}") && on("{!gpu.percent}"));
    assert!(!on("{!media.playing}") && !on("{media.artist}") && !on("{battery.charging}") && !on("") && !on("0"));
}

#[test]
fn refresh_is_as_slow_as_the_format_allows() {
    let refresh = |t: &str| Template::parse(t).unwrap().refresh();
    assert_eq!(refresh("hello"), Refresh::Never);
    assert_eq!(refresh("{date:dddd}"), Refresh::Day);
    assert_eq!(refresh("{time:HH:mm}"), Refresh::Minute);
    assert_eq!(refresh("{time:HH:mm} {time:ss}"), Refresh::Second);
    assert_eq!(refresh("{until@prop.day:d}"), Refresh::Minute);
    assert_eq!(refresh("{media.title}"), Refresh::Event);
}

#[test]
fn sources_include_arguments() {
    let template = Template::parse("{time@prop.zone:HH} {cpu.percent}").unwrap();
    assert_eq!(template.sources().collect::<Vec<_>>(), ["time", "prop.zone", "cpu.percent"]);
}

#[test]
fn calendar() {
    let date = |s| DateTime::parse(s, 0).unwrap();
    for (day, week) in [("2026-12-28", 53), ("2027-01-01", 53), ("2027-01-04", 1), ("2024-12-30", 1), ("2025-06-15", 24), ("2021-01-03", 53)] {
        assert_eq!(date(day).iso_week(), week, "{day}");
    }
    for seconds in [0, 951_782_400, 1_798_383_845, -86_401] { assert_eq!(DateTime::from_unix(seconds, 330).unix(), seconds); }
    assert_eq!(date("1970-01-01").weekday(), 3);
    // Full moons: 2025-03-14 06:55 UTC and 2026-05-31 08:45 UTC.
    for full in ["2025-03-14T06:55", "2026-05-31T08:45"] { assert!((date(full).moon_phase() - 0.5).abs() < 0.025, "{full}"); }
}

#[test]
fn every_listed_source_is_documented_and_parses() {
    let docs = include_str!("../../../../docs/BINDINGS.md");
    for (name, ..) in SOURCES {
        assert!(docs.contains(&format!("`{name}`")), "{name} is missing from docs/BINDINGS.md");
        assert!(Template::parse(&format!("{{{name}|none}}")).is_ok());
    }
}
