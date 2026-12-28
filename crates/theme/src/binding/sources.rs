//! Every source a binding can name, and the ones that follow from the clock.
use super::{format, DateTime, Lookup, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Text, Number, Bytes, Bool, Time, Duration, Any }

/// How often a source can change. Ordered from rarely to often.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refresh {
    Never,
    Day,
    Minute,
    /// When the system tells us: battery, song, volume, weather.
    Event,
    Second,
}

/// (name, kind, refresh). Names in this list are the public vocabulary;
/// `prop.<name>`, `state.<name>`, `disk.<letter>.<field>` and `weather.day<1-5>.<field>` are
/// matched by pattern in `find`.
pub const SOURCES: &[(&str, Kind, Refresh)] = {
    use {Kind::*, Refresh::*};
    &[
        // Worked out here from the clock.
        ("time", Kind::Time, Second), ("date", Kind::Time, Day), ("greeting", Text, Minute),
        ("minute.percent", Number, Second), ("hour.percent", Number, Second), ("day.percent", Number, Minute),
        ("week.percent", Number, Minute), ("month.percent", Number, Minute), ("year.percent", Number, Minute),
        ("day.ofYear", Number, Day), ("year.daysLeft", Number, Day),
        ("until", Kind::Duration, Second), ("since", Kind::Duration, Second),
        ("moon.percent", Number, Day), ("moon.phase", Number, Minute), ("moon.name", Text, Day), ("moon.icon", Text, Day), ("quote", Text, Day),
        // Live, answered by the engine.
        ("cpu.percent", Number, Second), ("cpu.ghz", Number, Second), ("cpu.temp", Number, Second),
        ("ram.percent", Number, Second), ("ram.used", Bytes, Second), ("ram.free", Bytes, Second), ("ram.total", Bytes, Never),
        ("gpu.percent", Number, Second), ("gpu.memory", Bytes, Second), ("gpu.temp", Number, Second),
        ("disk.percent", Number, Minute), ("disk.used", Bytes, Minute), ("disk.free", Bytes, Minute), ("disk.total", Bytes, Never),
        ("disk.read", Bytes, Second), ("disk.write", Bytes, Second),
        ("net.down", Bytes, Second), ("net.up", Bytes, Second), ("net.name", Text, Event), ("net.online", Bool, Event),
        ("battery.percent", Number, Event), ("battery.charging", Bool, Event), ("battery.present", Bool, Event),
        ("battery.left", Kind::Duration, Event),
        ("media.title", Text, Event), ("media.artist", Text, Event), ("media.album", Text, Event), ("media.app", Text, Event),
        ("media.present", Bool, Event), ("media.playing", Bool, Event), ("media.position", Kind::Duration, Second),
        ("media.length", Kind::Duration, Event), ("media.percent", Number, Second), ("media.art", Text, Event),
        ("weather.temp", Number, Event), ("weather.feels", Number, Event), ("weather.high", Number, Event),
        ("weather.low", Number, Event), ("weather.humidity", Number, Event), ("weather.wind", Number, Event),
        ("weather.rain", Number, Event), ("weather.text", Text, Event), ("weather.icon", Text, Event), ("weather.kind", Text, Event), ("weather.city", Text, Event),
        ("volume", Number, Event), ("muted", Bool, Event), ("audio.level", Number, Second),
        ("uptime", Kind::Duration, Second), ("user", Text, Never), ("pc", Text, Never),
    ]
};

fn find(source: &str) -> Option<(Kind, Refresh)> {
    if let Some(&(_, kind, refresh)) = SOURCES.iter().find(|(name, ..)| *name == source) { return Some((kind, refresh)); }
    let (group, rest) = source.split_once('.')?;
    let simple = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
    match group {
        "prop" => simple(rest).then_some((Kind::Any, Refresh::Never)),
        // Values that rules and scenes share; see `rules.rs`.
        "state" => simple(rest).then_some((Kind::Any, Refresh::Event)),
        "disk" => {
            let (letter, field) = rest.split_once('.')?;
            let drive = letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic();
            if drive && matches!(field, "percent" | "used" | "free" | "total") { find(&format!("disk.{field}")) } else { None }
        }
        "weather" => {
            let (day, field) = rest.strip_prefix("day")?.split_once('.')?;
            let kind = match field { "high" | "low" | "rain" => Kind::Number, "icon" | "kind" | "text" => Kind::Text, "date" => Kind::Time, _ => return None };
            matches!(day, "1" | "2" | "3" | "4" | "5").then_some((kind, Refresh::Event))
        }
        _ => None,
    }
}

/// One word for a weather emoji, to choose a painted picture by.
pub fn weather_kind(icon: &str) -> &'static str {
    match icon.trim_end_matches('\u{fe0f}') { "☀" => "clear", "🌙" => "night", "🌤" | "⛅" => "partly", "🌫" => "fog", "🌦" | "🌧" => "rain", "🌨" => "snow", "⛈" => "storm", _ => "cloudy" }
}

pub(super) fn kind(source: &str) -> Option<Kind> { find(source).map(|f| f.0) }
pub(super) fn is_known(source: &str) -> bool { find(source).is_some() }

pub(super) fn argument_fits(source: &str, argument: &str) -> bool {
    let from_source = argument.starts_with("prop.") && is_known(argument);
    match source {
        "time" | "date" => from_source || offset_minutes(argument).is_some(),
        "until" | "since" => from_source || target(argument, 0, "9999-12-31").is_some(),
        _ => false,
    }
}

/// Clocks only need waking as often as their format shows.
pub(super) fn refresh(source: &str, format: Option<&str>) -> Refresh {
    let normal = find(source).map_or(Refresh::Never, |f| f.1);
    let fields = |set: &[char]| format.unwrap_or("").contains(set);
    match source {
        "time" | "date" if fields(&['s']) => Refresh::Second,
        "time" if format.is_none() || fields(&['H', 'h', 'm', 't']) => Refresh::Minute,
        "date" if format.is_none() || fields(&['H', 'h', 'm', 't']) => Refresh::Minute,
        "time" | "date" => Refresh::Day,
        "until" | "since" | "uptime" if format.is_some() && !fields(&['s']) => Refresh::Minute,
        _ => normal,
    }
}

/// `+9`, `-3.5`, `+5.75` to minutes.
fn offset_minutes(text: &str) -> Option<i32> {
    let (sign, digits) = match text.strip_prefix('-') { Some(rest) => (-1, rest), None => (1, text.strip_prefix('+').unwrap_or(text)) };
    if !digits.starts_with(|c: char| c.is_ascii_digit()) { return None; }
    let minutes = (digits.parse::<f64>().ok()? * 60.0).round() as i32;
    (0..=14 * 60).contains(&minutes).then_some(sign * minutes)
}

/// `2027-01-01`, `2027-01-01T18:30`, or `12-25` for the next one of those.
fn target(text: &str, offset: i32, today: &str) -> Option<DateTime> {
    if let Some(date) = DateTime::parse(text, offset) { return Some(date); }
    let year: i32 = today.get(..4)?.parse().ok()?;
    if text.split('-').count() != 2 { return None; }
    // Eight years always include a leap year, for people born on 29 February.
    (year..year + 9).filter_map(|y| DateTime::parse(&format!("{y:04}-{text}"), offset))
        .find(|d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day).as_str() >= today)
        .or_else(|| DateTime::parse(&format!("2000-{text}"), offset))
}

fn percent(part: f64, whole: f64) -> Option<Value> { Some(Value::Number(part / whole * 100.0)) }

pub(super) fn value(source: &str, argument: Option<&str>, lookup: &dyn Lookup) -> Option<Value> {
    // An argument is either written out or taken from a prop.
    let argument = argument.map(|a| match a.starts_with("prop.") {
        true => lookup.get(a).map(|v| format::show(&v, None, &lookup.names())).unwrap_or_default(),
        false => a.to_string(),
    });
    let now = lookup.now();
    let day = f64::from(now.second_of_day()) / 86_400.0;
    match source {
        "time" | "date" => Some(Value::Time(match argument { Some(a) => now.at_offset(offset_minutes(&a)?), None => now })),
        "until" | "since" => {
            let today = format!("{:04}-{:02}-{:02}", now.year, now.month, now.day);
            let seconds = target(&argument?, now.offset, &today)?.unix() - now.unix();
            Some(Value::Duration((if source == "until" { seconds } else { -seconds }).max(0) as f64))
        }
        "greeting" => Some(Value::Text(match now.hour { 5..=11 => "Good morning", 12..=17 => "Good afternoon", 18..=22 => "Good evening", _ => "Good night" }.into())),
        "minute.percent" => percent(f64::from(now.second), 60.0),
        "hour.percent" => percent(f64::from(now.minute * 60 + now.second), 3600.0),
        "day.percent" => percent(day, 1.0),
        "week.percent" => percent(now.weekday() as f64 + day, 7.0),
        "month.percent" => percent(f64::from(now.day - 1) + day, f64::from(DateTime::days_in_month(now.year, now.month))),
        "year.percent" => percent(f64::from(now.day_of_year() - 1) + day, f64::from(now.days_in_year())),
        "day.ofYear" => Some(Value::Number(f64::from(now.day_of_year()))),
        "year.daysLeft" => Some(Value::Number(f64::from(now.days_in_year() - now.day_of_year()))),
        // How much of the disc is lit.
        "moon.percent" => Some(Value::Number((1.0 - (now.moon_phase() * std::f64::consts::TAU).cos()) * 50.0)),
        "moon.phase" => Some(Value::Number(now.moon_phase() * 100.0)),
        "moon.name" | "moon.icon" => {
            const PHASES: [(&str, &str); 8] = [("New moon", "🌑"), ("Waxing crescent", "🌒"), ("First quarter", "🌓"), ("Waxing gibbous", "🌔"),
                ("Full moon", "🌕"), ("Waning gibbous", "🌖"), ("Last quarter", "🌗"), ("Waning crescent", "🌘")];
            let (name, icon) = PHASES[(now.moon_phase() * 8.0).round() as usize % 8];
            Some(Value::Text(if source == "moon.name" { name } else { icon }.into()))
        }
        "quote" => {
            let lines: Vec<&str> = include_str!("quotes.txt").lines().filter(|l| !l.is_empty()).collect();
            Some(Value::Text(lines[(now.day_of_year() as usize + now.year.unsigned_abs() as usize) % lines.len()].into()))
        }
        _ => lookup.get(source),
    }
}
