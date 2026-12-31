//! Weather from Open-Meteo: free, no account and no key. Asked only while a
//! widget shows it, and only for the city typed into that widget.
use super::{http, worker::Signals, Board};
use anyhow::{Context, Result};
use serde_json::Value as Json;
use std::{collections::HashMap, time::Duration};
use winthemr_theme::binding::{weather_kind, DateTime, Value};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Place { pub city: String, pub fahrenheit: bool }
impl Place {
    /// Several widgets may show different cities, so values are kept per place.
    pub fn key(&self, source: &str) -> String { format!("{source}@{}{}", self.city.to_lowercase(), if self.fahrenheit { "|f" } else { "" }) }
}

pub fn watch(signals: Signals, board: Board, places: Vec<Place>) {
    // City -> coordinates and full name, looked up once.
    let mut known: HashMap<String, (f64, f64, String)> = HashMap::new();
    loop {
        let mut failed = false;
        for place in &places {
            match fetch(place, &mut known) {
                Ok(values) => for (source, value) in values { board.set(&place.key(&source), Some(value)); },
                Err(e) => { failed = true; crate::log!("weather for {}: {e:#}", place.city); }
            }
        }
        board.changed();
        if !signals.wait(Some(Duration::from_secs(if failed { 120 } else { 20 * 60 }))) { return; }
    }
}

fn fetch(place: &Place, known: &mut HashMap<String, (f64, f64, String)>) -> Result<Vec<(String, Value)>> {
    if !known.contains_key(&place.city) { known.insert(place.city.clone(), find_city(&place.city)?); }
    let (lat, lon, name) = &known[&place.city];
    let units = if place.fahrenheit { "&temperature_unit=fahrenheit&wind_speed_unit=mph" } else { "" };
    let text = http::get(&format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&timezone=auto&forecast_days=6{units}\
        &current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day\
        &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max"), false)?;
    let mut values = parse(&serde_json::from_str(&text)?).context("the weather service answered something new")?;
    values.push(("weather.city".into(), Value::Text(name.clone())));
    Ok(values)
}

/// Where a city is, and its full name.
pub fn find_city(city: &str) -> Result<(f64, f64, String)> {
    let text = http::get(&format!("https://geocoding-api.open-meteo.com/v1/search?count=1&language=en&format=json&name={}", http::encode(city)), false)?;
    let found: Json = serde_json::from_str(&text)?;
    let first = &found["results"][0];
    Ok((first["latitude"].as_f64().context("no such city")?, first["longitude"].as_f64().context("no such city")?, first["name"].as_str().unwrap_or(city).to_string()))
}

fn parse(j: &Json) -> Option<Vec<(String, Value)>> {
    let (now, daily) = (&j["current"], &j["daily"]);
    let number = |v: &Json| v.as_f64().map(Value::Number);
    let mut out = vec![("weather.temp".to_string(), number(&now["temperature_2m"])?)];
    let mut add = |name: String, value: Option<Value>| if let Some(v) = value { out.push((name, v)) };
    add("weather.feels".into(), number(&now["apparent_temperature"]));
    add("weather.humidity".into(), number(&now["relative_humidity_2m"]));
    add("weather.wind".into(), number(&now["wind_speed_10m"]));
    let (text, icon) = describe(now["weather_code"].as_u64().unwrap_or(0), now["is_day"].as_u64() != Some(0));
    add("weather.text".into(), Some(Value::Text(text.into())));
    add("weather.icon".into(), Some(Value::Text(icon.into())));
    add("weather.kind".into(), Some(Value::Text(weather_kind(icon).into())));
    for day in 0..6 {
        let base = if day == 0 { "weather".to_string() } else { format!("weather.day{day}") };
        add(format!("{base}.high"), number(&daily["temperature_2m_max"][day]));
        add(format!("{base}.low"), number(&daily["temperature_2m_min"][day]));
        add(format!("{base}.rain"), number(&daily["precipitation_probability_max"][day]));
        if day > 0 {
            let (text, icon) = describe(daily["weather_code"][day].as_u64().unwrap_or(0), true);
            add(format!("{base}.text"), Some(Value::Text(text.into())));
            add(format!("{base}.icon"), Some(Value::Text(icon.into())));
            add(format!("{base}.kind"), Some(Value::Text(weather_kind(icon).into())));
            add(format!("{base}.date"), daily["time"][day].as_str().and_then(|d| DateTime::parse(d, 0)).map(Value::Time));
        }
    }
    Some(out)
}

/// WMO weather codes in plain words.
fn describe(code: u64, day: bool) -> (&'static str, &'static str) {
    match code {
        0 if day => ("Sunny", "☀️"),
        0 => ("Clear", "🌙"),
        1 if day => ("Mostly sunny", "🌤️"),
        1 => ("Mostly clear", "🌙"),
        2 => ("Partly cloudy", if day { "⛅" } else { "☁️" }),
        3 => ("Cloudy", "☁️"),
        45 | 48 => ("Fog", "🌫️"),
        51..=57 => ("Drizzle", "🌦️"),
        61..=67 => ("Rain", "🌧️"),
        71..=77 | 85 | 86 => ("Snow", "🌨️"),
        80..=82 => ("Showers", "🌦️"),
        95..=99 => ("Thunderstorm", "⛈️"),
        _ => ("Cloudy", "☁️"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_an_answer() {
        let j: Json = serde_json::from_str(r#"{"current":{"temperature_2m":18.4,"apparent_temperature":17.0,"relative_humidity_2m":58,"weather_code":61,"wind_speed_10m":14.2,"is_day":1},
            "daily":{"time":["2026-05-01","2026-05-02"],"weather_code":[61,0],"temperature_2m_max":[21.0,23.5],"temperature_2m_min":[12.0,11.0],"precipitation_probability_max":[80,5]}}"#).unwrap();
        let all: HashMap<_, _> = parse(&j).unwrap().into_iter().collect();
        assert_eq!(all["weather.temp"], Value::Number(18.4));
        assert_eq!(all["weather.text"], Value::Text("Rain".into()));
        assert_eq!(all["weather.day1.high"], Value::Number(23.5));
        assert!(matches!(all["weather.day1.date"], Value::Time(d) if d.day == 2));
        assert!(!all.contains_key("weather.day2.high"));
    }
    #[test]
    fn a_different_answer_is_an_error_not_a_crash() { assert!(parse(&serde_json::json!({"oops": 1})).is_none()); }
}
