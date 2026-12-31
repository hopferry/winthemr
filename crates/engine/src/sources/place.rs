//! Where this PC is, only to know when the sun rises and sets. It stays in the
//! data folder and never becomes part of a theme. Only the name of a city that
//! somebody types goes out, to find out where that is.
use super::weather;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use windows::Win32::{Globalization::{GetGeoInfoW, GetUserGeoID, GEOCLASS_NATION, GEO_ISO2, GEO_LATITUDE, GEO_LONGITUDE, SYSGEOTYPE}, System::Time::GetDynamicTimeZoneInformation};
use winthemr_theme::sun::Place;

/// A city the person typed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct City { pub name: String, pub at: Place }

fn file() -> PathBuf { winthemr_system::data_dir().join("place.json") }

/// The city typed before, if there is one.
pub fn city() -> Option<City> {
    let c: City = serde_json::from_slice(&std::fs::read(file()).ok()?).ok()?;
    Place::new(c.at.lat, c.at.lon)?;
    Some(c)
}

/// Asks where a city is and keeps the answer. Takes as long as the network does.
pub fn choose(name: &str) -> Result<()> {
    let (lat, lon, name) = weather::find_city(name)?;
    let city = City { name, at: Place::new(lat, lon).context("no such city")? };
    std::fs::create_dir_all(winthemr_system::data_dir())?;
    Ok(std::fs::write(file(), serde_json::to_vec(&city)?)?)
}
/// Back to what Windows knows.
pub fn forget() { let _ = std::fs::remove_file(file()); }

/// A guess from the region and the time zone set in Windows, without asking
/// Windows' location service or the network.
pub fn from_windows() -> Option<Place> {
    let region = unsafe { GetUserGeoID(GEOCLASS_NATION) };
    let number = |kind| info(region, kind)?.trim().parse::<f64>().ok();
    let middle = || Place::new(number(GEO_LATITUDE)?, number(GEO_LONGITUDE)?);
    let mut zone = Default::default();
    unsafe { GetDynamicTimeZoneInformation(&mut zone) };
    Place::of_country(&info(region, GEO_ISO2)?, middle(), -(zone.Bias + zone.StandardBias))
}

fn info(region: i32, kind: SYSGEOTYPE) -> Option<String> {
    let mut text = [0u16; 32];
    let n = unsafe { GetGeoInfoW(region, kind, Some(&mut text), 0) };
    // The count includes the zero at the end.
    (n > 1).then(|| String::from_utf16_lossy(&text[..n as usize - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_answers_or_says_nothing() {
        // Whatever region this PC has, a guess is a place on earth.
        if let Some(p) = from_windows() { assert!(Place::new(p.lat, p.lon).is_some(), "{p:?}"); }
        assert_eq!(info(-1, GEO_ISO2), None);
        // 94 is Germany.
        assert_eq!(info(94, GEO_ISO2).as_deref(), Some("DE"));
    }
}
