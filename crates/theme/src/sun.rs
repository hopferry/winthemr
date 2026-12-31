//! Where the sun is, from a formula that is good to about a minute. Nothing is
//! asked over the network. Times are unix seconds.
use serde::{Deserialize, Serialize};

/// A place on earth in degrees, north and east. It belongs to this PC, never to
/// a theme.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Place { pub lat: f64, pub lon: f64 }

/// What the sun does on one day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sun { /** Either can be missing around the days when it stops setting. */ Moves { rise: Option<i64>, set: Option<i64> }, AlwaysUp, AlwaysDown }

/// The sun counts as up while its upper edge shows, bent a little by the air.
const EDGE: f64 = -0.833;
const STEP: i64 = 600;

impl Place {
    pub fn new(lat: f64, lon: f64) -> Option<Self> { (lat.abs() <= 90.0 && lon.abs() <= 180.0).then_some(Self { lat, lon }) }

    /// A good guess from what Windows knows: the middle of the country and the
    /// time zone in minutes, without summer time. Some countries are so wide
    /// that the time zone says more than their middle does.
    pub fn of_country(iso: &str, middle: Option<Place>, zone: i32) -> Option<Self> {
        let east = f64::from(zone) / 4.0;
        // Where most people live there, by how far north it is.
        let lat = match (iso, zone) {
            ("US", -600) => 21.0, ("US", -540) => 61.0, ("US", _) => 38.0,
            ("CA", _) => 47.0, ("RU", _) => 55.0, ("AU", _) => -33.0, ("BR", _) => -18.0, ("MX", _) => 21.0, ("ID", _) => -5.0,
            _ => return middle,
        };
        Self::new(lat, east.clamp(-180.0, 180.0))
    }
}

pub fn is_up(place: Place, at: i64) -> bool { height(place, at) >= EDGE }

/// The first moment after `at` when the sun has come up or gone down.
pub fn next_change(place: Place, at: i64) -> Option<i64> { change(place, at, at + 36 * 3600) }

/// What the sun does in the 24 hours from `midnight`.
pub fn day(place: Place, midnight: i64) -> Sun {
    let (end, mut at) = (midnight + 86_400, midnight);
    let (mut rise, mut set) = (None, None);
    while let Some(next) = change(place, at, end) {
        if is_up(place, next) { rise = rise.or(Some(next)); } else { set = set.or(Some(next)); }
        at = next;
    }
    match (rise, set) { (None, None) if is_up(place, midnight) => Sun::AlwaysUp, (None, None) => Sun::AlwaysDown, _ => Sun::Moves { rise, set } }
}

/// Small steps find the change, halving finds its second. `is_up` has already
/// changed at the answer, so whoever wakes up then does not come too early.
fn change(place: Place, from: i64, end: i64) -> Option<i64> {
    let was = is_up(place, from);
    let mut before = from;
    while before < end {
        let mut after = (before + STEP).min(end);
        if is_up(place, after) != was {
            while after - before > 1 { let half = before + (after - before) / 2; if is_up(place, half) == was { before = half; } else { after = half; } }
            return Some(after);
        }
        before = after;
    }
    None
}

/// Degrees above the horizon, by the Astronomical Almanac's short formula.
fn height(place: Place, at: i64) -> f64 {
    // Days since noon on 1 January 2000.
    let days = at as f64 / 86_400.0 - 10_957.5;
    let around = |degrees: f64| degrees.rem_euclid(360.0).to_radians();
    let (mean, anomaly) = (280.460 + 0.985_647_4 * days, around(357.528 + 0.985_600_3 * days));
    let along = around(mean + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin());
    let tilt = (23.439 - 0.000_000_4 * days).to_radians();
    let (right, up) = ((tilt.cos() * along.sin()).atan2(along.cos()), (tilt.sin() * along.sin()).asin());
    let turned = around((18.697_374_558 + 24.065_709_824_419_08 * days) * 15.0 + place.lon) - right;
    let lat = place.lat.to_radians();
    (lat.sin() * up.sin() + lat.cos() * up.cos() * turned.cos()).asin().to_degrees()
}

#[cfg(test)]
#[path = "sun_tests.rs"]
mod tests;
