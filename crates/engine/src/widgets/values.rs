//! Works out what each layer shows right now, without drawing it. A layer is
//! drawn again only when this changes.
use crate::sources::{self, weather::Place, Sources};
use std::{borrow::Cow, collections::{BTreeMap, BTreeSet, VecDeque}};
use winthemr_theme::{binding::{DateTime, Lookup, Names, Refresh, Template, Value}, Content, Layer, Widget};

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Shown {
    #[default]
    Hidden,
    /// Looks the same until the theme changes.
    Fixed,
    Text(String),
    /// Tenths of a percent, so tiny changes do not redraw.
    Level(i32),
    /// Counts new points; the points are in `LayerValues::history`.
    Graph(u64),
    Clock(u32, u32, u32),
    Day(i32, u32, u32),
}

/// A layer's bindings, parsed once.
pub struct LayerValues { main: Option<Template>, visible: Option<Template>, turn: Option<Template>, reveal: Option<Template>, pub shown: Shown, pub history: VecDeque<f32>, points: u64,
    /// Degrees from `Layer::turn`, and the shown part 0..1 of `Layer::reveal`.
    pub turned: f32, pub revealed: f32 }

impl LayerValues {
    pub fn new(l: &Layer) -> Self {
        let main = match &l.content {
            Content::Text { text, .. } => Some(text.as_str()),
            Content::Icon { glyph, .. } => Some(glyph.as_str()),
            Content::Gauge { value, .. } | Content::Graph { value, .. } => Some(value.as_str()),
            Content::Image { asset, .. } if asset.contains('{') => Some(asset.as_str()),
            Content::Note { placeholder, .. } => Some(placeholder.as_str()),
            _ => None,
        };
        Self { main: main.map(Template::parse_or_plain), visible: l.visible.as_deref().filter(|v| !v.is_empty()).map(Template::parse_or_plain),
            turn: l.turn.as_ref().map(|t| Template::parse_or_plain(&t.value)), reveal: l.reveal.as_ref().map(|r| Template::parse_or_plain(&r.value)),
            shown: Shown::Hidden, history: VecDeque::new(), points: 0, turned: 0.0, revealed: 1.0 }
    }
    fn templates(&self) -> impl Iterator<Item = &Template> { self.main.iter().chain(&self.visible).chain(&self.turn).chain(&self.reveal) }
    pub fn sources(&self) -> impl Iterator<Item = &str> { self.templates().flat_map(|t| t.sources()) }

    pub fn refresh(&self, l: &Layer) -> Refresh {
        let own = match &l.content {
            Content::AnalogClock { .. } | Content::Graph { .. } => Refresh::Second,
            Content::Calendar { .. } => Refresh::Day,
            _ => Refresh::Never,
        };
        self.templates().map(|t| t.refresh()).fold(own, Refresh::max)
    }

    /// A temperature line without any reading, like "--° and calm", is not
    /// worth showing. Names and hints such as "Your city" are.
    fn awaits_weather(&self, l: &Layer, look: &dyn Lookup) -> bool {
        let Content::Text { .. } = l.content else { return false };
        let is_reading = |s: &str| s.starts_with("weather.") && !["city", "text", "icon", "kind", "date"].iter().any(|end| s.ends_with(end));
        let mut readings = self.main.iter().flat_map(|t| t.sources()).filter(|s| is_reading(s)).peekable();
        readings.peek().is_some() && readings.all(|s| look.get(s).is_none())
    }

    /// True when the layer looks different from before. `tick` is a new second.
    pub fn update(&mut self, l: &Layer, look: &dyn Lookup, tick: bool) -> bool {
        let number = |t: &Option<Template>| t.as_ref().and_then(|t| t.number(look)).unwrap_or(0.0).clamp(0.0, 100.0);
        let now = if self.visible.as_ref().is_some_and(|t| !t.is_on(look)) || self.awaits_weather(l, look) { Shown::Hidden } else {
            match &l.content {
                Content::Gauge { .. } => Shown::Level((number(&self.main) * 10.0).round() as i32),
                Content::Graph { samples, .. } => {
                    let keep = (*samples).clamp(2, 240) as usize;
                    if tick || self.history.is_empty() {
                        self.history.push_back(number(&self.main) as f32 / 100.0);
                        self.points += 1;
                    }
                    while self.history.len() > keep { self.history.pop_front(); }
                    Shown::Graph(self.points)
                }
                Content::AnalogClock { .. } => { let t = look.now(); Shown::Clock(t.hour, t.minute, t.second) }
                Content::Calendar { .. } => { let t = look.now(); Shown::Day(t.year, t.month, t.day) }
                _ => match &self.main { Some(t) => Shown::Text(t.render(look)), None => Shown::Fixed },
            }
        };
        let turned = l.turn.as_ref().map_or(0.0, |t| ((t.from + (t.to - t.from) * number(&self.turn) as f32 / 100.0) * 2.0).round() / 2.0);
        let revealed = l.reveal.as_ref().map_or(1.0, |r| {
            let part = number(&self.reveal) as f32 / 100.0;
            // A little left is still something left.
            if r.steps > 0 { (part * r.steps as f32 - 0.02).ceil().max(0.0) / r.steps as f32 } else { (part * 500.0).round() / 500.0 }
        });
        let changed = now != self.shown || turned != self.turned || revealed != self.revealed;
        (self.shown, self.turned, self.revealed) = (now, turned, revealed);
        changed
    }
}

/// The live PC, seen by one widget.
pub struct Live<'a> { pub sources: &'a Sources, pub props: &'a BTreeMap<String, serde_json::Value>, pub place: Option<&'a Place>, pub names: &'a Names, pub now: DateTime }

impl Lookup for Live<'_> {
    fn get(&self, source: &str) -> Option<Value> {
        match source.strip_prefix("prop.") { Some(name) => prop(self.props.get(name)?), None => self.sources.get(source, self.place) }
    }
    fn now(&self) -> DateTime { self.now }
    fn names(&self) -> Cow<'_, Names> { Cow::Borrowed(self.names) }
}

pub fn prop(v: &serde_json::Value) -> Option<Value> {
    use serde_json::Value as J;
    match v { J::Bool(b) => Some(Value::Bool(*b)), J::Number(n) => n.as_f64().map(Value::Number), J::String(s) => Some(Value::Text(s.clone())), _ => None }
}

/// The city this widget shows weather for, if it shows weather.
pub fn weather_place(w: &Widget, used: &BTreeSet<String>) -> Option<Place> {
    if !used.iter().any(|s| s.starts_with("weather.")) { return None; }
    let text = |name: &str| w.props.get(name).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty());
    let fahrenheit = match text("units").or(text("unit")).map(str::to_lowercase).as_deref() {
        Some("f" | "fahrenheit" | "imperial" | "us") => true,
        Some("c" | "celsius" | "metric") => false,
        _ => sources::meters::uses_us_measures(),
    };
    Some(Place { city: text("city")?.to_string(), fahrenheit })
}

/// Made-up readings for gallery pictures, so they look alive and never show
/// anything about this PC. The same values as in the studio.
pub struct Sample<'a> { pub props: &'a BTreeMap<String, serde_json::Value> }

impl Lookup for Sample<'_> {
    fn get(&self, source: &str) -> Option<Value> {
        const GB: f64 = 1_073_741_824.0;
        const WEEK: [(&str, &str, f64, f64, f64); 5] = [("Sunny", "☀️", 21.0, 12.0, 5.0), ("Partly cloudy", "⛅", 19.0, 11.0, 15.0), ("Rain", "🌧️", 16.0, 10.0, 80.0), ("Cloudy", "☁️", 17.0, 9.0, 30.0), ("Sunny", "☀️", 22.0, 13.0, 0.0)];
        if let Some(name) = source.strip_prefix("prop.") { return prop(self.props.get(name)?); }
        if let Some((day, field)) = source.strip_prefix("weather.day").and_then(|s| s.split_once('.')) {
            let n: usize = day.parse().ok()?;
            let w = WEEK.get(n.checked_sub(1)?)?;
            return Some(match field { "high" => Value::Number(w.2), "low" => Value::Number(w.3), "rain" => Value::Number(w.4), "icon" => Value::Text(w.1.into()), "kind" => Value::Text(winthemr_theme::binding::weather_kind(w.1).into()), "text" => Value::Text(w.0.into()),
                _ => Value::Time(DateTime::from_unix(self.now().unix() + n as i64 * 86_400, 0)) });
        }
        // Any drive looks like the main one.
        let source = source.strip_prefix("disk.").and_then(|s| s.split_once('.')).map_or(source.to_string(), |(_, f)| format!("disk.{f}"));
        let number = match source.as_str() {
            "cpu.percent" => 34.0, "cpu.ghz" => 3.7, "cpu.temp" => 56.0,
            "ram.percent" => 52.0, "ram.used" => 16.6 * GB, "ram.free" => 15.4 * GB, "ram.total" => 32.0 * GB,
            "gpu.percent" => 41.0, "gpu.memory" => 5.4 * GB, "gpu.temp" => 61.0,
            "disk.percent" => 63.0, "disk.used" => 645.0 * GB, "disk.free" => 379.0 * GB, "disk.total" => 1024.0 * GB, "disk.read" => 0.012 * GB, "disk.write" => 0.004 * GB,
            "net.down" => 0.013 * GB, "net.up" => 0.002 * GB, "battery.percent" => 82.0, "media.percent" => 38.0,
            "weather.temp" => 18.0, "weather.feels" => 17.0, "weather.high" => 21.0, "weather.low" => 12.0, "weather.humidity" => 58.0, "weather.wind" => 14.0, "weather.rain" => 20.0,
            "volume" => 46.0, "audio.level" => 60.0,
            _ => f64::NAN,
        };
        if !number.is_nan() { return Some(Value::Number(number)); }
        Some(match source.as_str() {
            "net.name" => Value::Text("Home Wi-Fi".into()),
            "net.online" | "battery.present" | "media.present" | "media.playing" => Value::Bool(true),
            "battery.charging" | "muted" => Value::Bool(false),
            "battery.left" => Value::Duration(15_600.0),
            "media.title" => Value::Text("Paper Lanterns".into()), "media.artist" => Value::Text("Low Tide Radio".into()), "media.album" => Value::Text("Night Swimming".into()), "media.app" => Value::Text("Music".into()),
            "media.position" => Value::Duration(81.0), "media.length" => Value::Duration(214.0),
            "weather.text" => Value::Text("Partly cloudy".into()), "weather.icon" => Value::Text("⛅".into()), "weather.kind" => Value::Text("partly".into()), "weather.city" => Value::Text("Lisbon".into()),
            "uptime" => Value::Duration(12_061.0), "user" => Value::Text("Sam".into()), "pc" => Value::Text("STUDIO-PC".into()),
            _ => return None,
        })
    }
    fn now(&self) -> DateTime { DateTime { year: 2026, month: 5, day: 21, hour: 10, minute: 9, second: 36, offset: 0 } }
}

/// A plausible curve for graphs in gallery pictures.
pub fn sample_history(samples: u32, middle: f32) -> VecDeque<f32> {
    (0..samples.clamp(2, 240)).map(|i| {
        let t = i as f32;
        (middle + (t * 0.31).sin() * 0.14 + (t * 0.13 + 1.0).sin() * 0.12 + (t * 0.83).sin() * 0.06).clamp(0.04, 0.96)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn layer(content: Content) -> Layer { Layer { content, ..Default::default() } }
    #[test]
    fn only_real_changes_count() {
        let l = layer(Content::Text { text: "CPU {cpu.percent:0}%".into(), style: Default::default() });
        let mut v = LayerValues::new(&l);
        let props = BTreeMap::new();
        assert!(v.update(&l, &Sample { props: &props }, true));
        assert_eq!(v.shown, Shown::Text("CPU 34%".into()));
        assert!(!v.update(&l, &Sample { props: &props }, true));
        assert_eq!(v.sources().collect::<Vec<_>>(), ["cpu.percent"]);
    }
    #[test]
    fn a_clock_without_seconds_changes_once_a_minute() {
        let l = layer(Content::Text { text: "{time:HH:mm}".into(), style: Default::default() });
        assert_eq!(LayerValues::new(&l).refresh(&l), Refresh::Minute);
    }
    #[test]
    fn weather_needs_a_city_and_a_weather_binding() {
        let mut w = Widget { props: [("city".to_string(), "Oslo".into()), ("units".to_string(), "f".into())].into(), ..Default::default() };
        assert_eq!(weather_place(&w, &["cpu.percent".to_string()].into()), None);
        let used = ["weather.temp".to_string()].into();
        assert_eq!(weather_place(&w, &used), Some(Place { city: "Oslo".into(), fahrenheit: true }));
        w.props.clear();
        assert_eq!(weather_place(&w, &used), None);
    }
    struct Weather(Option<f64>);
    impl Lookup for Weather {
        fn get(&self, source: &str) -> Option<Value> { (source == "weather.temp").then_some(self.0).flatten().map(Value::Number) }
        fn now(&self) -> DateTime { sources::local_now() }
    }
    fn shown(text: &str, temp: Option<f64>) -> Shown {
        let l = Layer { content: Content::Text { text: text.into(), style: Default::default() }, ..Default::default() };
        let mut v = LayerValues::new(&l);
        v.update(&l, &Weather(temp), false);
        v.shown
    }
    #[test]
    fn a_temperature_waits_for_a_reading() {
        const LINE: &str = "{weather.temp:0|--}° and {weather.text:lower|calm}";
        assert_eq!(shown(LINE, None), Shown::Hidden);
        assert_eq!(shown(LINE, Some(0.0)), Shown::Text("0° and calm".into()));
        assert_eq!(shown("{weather.city|Your city}", None), Shown::Text("Your city".into()));
    }
}
