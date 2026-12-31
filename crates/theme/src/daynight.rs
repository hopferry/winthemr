//! One look with two sides: which side it is time for, and what that side looks
//! like. Everything here only answers questions; the engine does the switching.
use crate::{binding::DateTime, resolve_color, rules, sun::{self, Place}, DayNight, MainSide, SideTimes, Theme};

impl Theme {
    /// The day and night settings, if this look really has two sides right now.
    pub fn sides(&self) -> Option<&DayNight> { self.day_night.as_ref().filter(|d| d.on) }

    /// The whole look as it is by day or by night. A look with one side stays as
    /// it is. The result has no sides of its own any more.
    pub fn side(&self, night: bool) -> Theme {
        let mut t = self.clone();
        let Some(d) = t.day_night.take().filter(|d| d.on) else { return t };
        let other = night != (d.main == MainSide::Night);
        if other {
            t.palette.extend(d.other.palette);
            if !d.other.wallpapers.is_empty() { t.wallpapers = d.other.wallpapers; }
            // On top of each other, as two dark glasses would be.
            for slot in &mut t.wallpapers { slot.dim += d.other.dim - slot.dim * d.other.dim; }
        }
        if d.windows {
            let dark = Some(is_dark(&t));
            // What the look itself says about its own side comes first.
            if other { (t.windows.dark_apps, t.windows.dark_system) = (dark, dark); }
            else { (t.windows.dark_apps, t.windows.dark_system) = (t.windows.dark_apps.or(dark), t.windows.dark_system.or(dark)); }
        }
        t
    }
}

/// Whether these colours are a dark set. The studio decides it the same way.
fn is_dark(t: &Theme) -> bool { let c = resolve_color(t, "$bg"); c.r.max(c.g).max(c.b) < 128 }

impl DayNight {
    /// Whether it is time for the night side. Without a place the sun's times
    /// are not known, and the set times stand in for them.
    pub fn is_night(&self, now: &DateTime, place: Option<Place>) -> bool {
        match self.place(place) {
            Some(place) => !sun::is_up(place, now.unix()),
            // The same time twice, or one that can't be read, is always day.
            None => self.times().is_some() && rules::between(&self.night_from, &self.day_from, now),
        }
    }

    /// When the other side is next due, in unix seconds. `None` when that is not
    /// within the next day and a half.
    pub fn next(&self, now: &DateTime, place: Option<Place>) -> Option<i64> {
        if let Some(place) = self.place(place) { return sun::next_change(place, now.unix()); }
        let (day, night) = self.times()?;
        let second = i64::from(now.second_of_day());
        [day, night].iter().map(|m| (i64::from(*m) * 60 - second - 1).rem_euclid(86_400) + 1).min().map(|wait| now.unix() + wait)
    }

    fn place(&self, place: Option<Place>) -> Option<Place> { place.filter(|_| self.when == SideTimes::Sun) }
    fn times(&self) -> Option<(u32, u32)> { Some((rules::minutes(&self.day_from)?, rules::minutes(&self.night_from)?)).filter(|(day, night)| day != night) }
}

#[cfg(test)]
#[path = "daynight_tests.rs"]
mod tests;
