//! Just enough calendar maths for clocks, countdowns and the moon.

/// A wall-clock time and its distance from UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTime {
    pub year: i32,
    /// 1..12
    pub month: u32,
    /// 1..31
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// Minutes east of UTC.
    pub offset: i32,
}

/// Days since 1970-01-01 in the Gregorian calendar (Howard Hinnant's
/// public-domain `days_from_civil`).
pub(super) fn days(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let day_of_year = (153 * ((i64::from(month) + 9) % 12) + 2) / 5 + i64::from(day) - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

impl DateTime {
    /// Reads `2027-01-01` or `2027-01-01T18:30`; `None` for impossible dates.
    pub fn parse(text: &str, offset: i32) -> Option<Self> {
        let (date, time) = match text.trim().split_once(['T', ' ']) { Some((d, t)) => (d, t), None => (text.trim(), "00:00") };
        let mut date = date.split('-');
        let (year, month, day) = (date.next()?.parse().ok()?, date.next()?.parse().ok()?, date.next()?.parse().ok()?);
        let mut time = time.split(':');
        let (hour, minute) = (time.next()?.parse().ok()?, time.next()?.parse().ok()?);
        let second = match time.next() { Some(s) => s.parse().ok()?, None => 0 };
        let fits = (1..=9999).contains(&year) && (1..=12).contains(&month) && day >= 1 && day <= Self::days_in_month(year, month)
            && hour < 24 && minute < 60 && second < 60 && date.next().is_none() && time.next().is_none();
        fits.then_some(Self { year, month, day, hour, minute, second, offset })
    }

    /// From seconds since 1970 in UTC, shown at `offset` minutes from UTC.
    pub fn from_unix(seconds: i64, offset: i32) -> Self {
        let local = seconds + i64::from(offset) * 60;
        let (days, time) = (local.div_euclid(86_400), local.rem_euclid(86_400));
        // The inverse of `days`, from the same source.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Self {
            year: (yoe + era * 400 + i64::from(month <= 2)) as i32, month, day: (doy - (153 * mp + 2) / 5 + 1) as u32,
            hour: (time / 3600) as u32, minute: (time / 60 % 60) as u32, second: (time % 60) as u32, offset,
        }
    }

    pub fn unix(&self) -> i64 {
        days(self.year, self.month, self.day) * 86_400 + i64::from(self.second_of_day()) - i64::from(self.offset) * 60
    }

    /// The same moment on a clock `offset` minutes from UTC.
    pub fn at_offset(&self, offset: i32) -> Self { Self::from_unix(self.unix(), offset) }

    pub fn second_of_day(&self) -> u32 { self.hour * 3600 + self.minute * 60 + self.second }

    /// 0 = Monday.
    pub fn weekday(&self) -> usize { (days(self.year, self.month, self.day) + 3).rem_euclid(7) as usize }

    /// 1..366
    pub fn day_of_year(&self) -> u32 { (days(self.year, self.month, self.day) - days(self.year, 1, 1)) as u32 + 1 }

    pub fn days_in_year(&self) -> u32 { (days(self.year + 1, 1, 1) - days(self.year, 1, 1)) as u32 }

    pub fn days_in_month(year: i32, month: u32) -> u32 {
        let next = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
        (days(next.0, next.1, 1) - days(year, month, 1)) as u32
    }

    /// ISO 8601 week, 1..53.
    pub fn iso_week(&self) -> u32 {
        let week = (self.day_of_year() as i32 - (self.weekday() as i32 + 1) + 10) / 7;
        // The week belongs to the year that holds its Thursday.
        let weeks_in = |year: i32| -> u32 {
            let jan1 = Self { year, month: 1, day: 1, ..*self };
            if jan1.weekday() == 3 || (jan1.weekday() == 2 && jan1.days_in_year() == 366) { 53 } else { 52 }
        };
        if week < 1 { weeks_in(self.year - 1) } else if week as u32 > weeks_in(self.year) { 1 } else { week as u32 }
    }

    /// 0..1 through the lunar month; 0 is new, 0.5 is full. Good to about half a day.
    pub fn moon_phase(&self) -> f64 {
        // Counted from the new moon of 2000-01-06 18:14 UTC.
        ((self.unix() - 947_182_440) as f64 / 86_400.0 / 29.530_588_853).rem_euclid(1.0)
    }
}
