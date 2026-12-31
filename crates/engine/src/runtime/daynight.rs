//! Turns a look with a day and a night side over when it is time.
use super::Runtime;
use crate::{ipc::Answerer, render::*, sources::{local_now, place}};
use std::time::{Duration, Instant};
use winthemr_theme::{binding::DateTime, ipc::{Response, SunTimes}, sun::{self, Place, Sun}, Theme};

/// Even with nothing due it looks again after this long. Clocks get corrected.
const AT_MOST: Duration = Duration::from_secs(3600);
/// How soon to look again when it is a bad moment. Windows does not always say
/// when a game has closed, for example when nothing else comes to the front.
const BAD_MOMENT: Duration = Duration::from_secs(4);

/// When to look at the time again, and where the sun is asked for.
pub struct Clock { due: Option<Instant>, place: Option<Place>, waits: bool }

/// A city has been looked up, or could not be.
pub struct Found { result: Result<(), String>, answer: Answerer }

impl Clock {
    pub fn new() -> Self { Self { due: None, place: here(), waits: false } }
    /// The clock, the place or the look is new.
    pub fn look_again(&mut self) { self.due = None; }
    /// Another window is in front. The one that was in the way may be gone.
    pub fn new_front(&mut self) { if self.waits { self.due = None; } }
    /// Which side of this look is due. `None` when it only has one.
    pub fn side(&self, theme: &Theme) -> Option<bool> { theme.sides().map(|d| d.is_night(&now(), self.place)) }
}

fn here() -> Option<Place> { place::city().map(|c| c.at).or_else(place::from_windows) }

/// Tests name a file with the time in this variable; nobody else sets it.
fn test_clock() -> Option<DateTime> { DateTime::parse(std::fs::read_to_string(std::env::var_os("WINTHEMR_TEST_CLOCK")?).ok()?.trim(), local_now().offset) }
fn now() -> DateTime { test_clock().unwrap_or_else(local_now) }

impl Runtime {
    /// Shows the other side if it is due, and says when to look again.
    pub(super) fn keep_time(&mut self, host: &mut Host) -> Option<Instant> {
        if self.previewing { return None; }
        let theme = self.state.theme.as_ref().filter(|t| t.sides().is_some())?;
        if let Some(due) = self.clock.due.filter(|t| *t > host.cx.now) { return Some(due); }
        let side = self.clock.side(theme);
        let turns = side != self.state.night;
        // Not in the middle of a game, a film, moving widgets or the last change.
        self.clock.waits = turns && (host.cx.edit_mode || self.pending > 0 || crate::rules::full_screen());
        let wait = if self.clock.waits { BAD_MOMENT } else {
            let now = now();
            let next = theme.sides().and_then(|d| d.next(&now, self.clock.place)).map_or(AT_MOST, |t| Duration::from_secs((t - now.unix()).max(1) as u64));
            if test_clock().is_some() { Duration::from_secs(1) } else { next.min(AT_MOST) }
        };
        self.clock.due = Some(host.cx.now + wait);
        if turns && !self.clock.waits { self.turn(host, side); }
        self.clock.due
    }

    /// The same way a look is applied, only softer.
    fn turn(&mut self, host: &mut Host, side: Option<bool>) {
        let before = super::dark_mode(&self.state.side());
        (self.state.night, self.state.unfinished) = (side, true);
        self.state.save();
        let context = self.look(side, true);
        crate::log!("it is {} now", if side == Some(true) { "night" } else { "day" });
        host.set_theme(context.clone());
        let colors_change = super::dark_mode(&context.theme) != before;
        self.change(host, context, colors_change, None);
    }

    /// Answers what the sun does here. Looking up a city takes a moment, so that
    /// happens on a thread.
    pub(super) fn sun(&mut self, host: &Host, city: Option<String>, answer: Answerer) {
        let name = city.as_deref().map(str::trim);
        if let Some(name) = name.filter(|n| !n.is_empty()) {
            let (name, poster) = (name.chars().take(100).collect::<String>(), host.cx.poster.clone());
            std::thread::spawn(move || {
                let result = place::choose(&name).map_err(|e| { crate::log!("looking up a city: {e:#}"); "WinThemr couldn’t find that city. Check the spelling and your internet connection.".to_string() });
                poster.to_controller(Found { result, answer });
            });
            return;
        }
        if name.is_some() { place::forget(); self.moved(); }
        answer.send(Response::Sun(today(self.clock.place)));
    }
    pub(super) fn found(&mut self, found: Found) {
        self.moved();
        found.answer.send(match found.result { Ok(()) => Response::Sun(today(self.clock.place)), Err(message) => Response::Error { message } });
    }
    fn moved(&mut self) { self.clock.place = here(); self.clock.look_again(); }
}

fn today(place: Option<Place>) -> SunTimes {
    let Some(place) = place else { return SunTimes::default() };
    let now = now();
    let time = |t: i64| { let t = DateTime::from_unix(t, now.offset); format!("{:02}:{:02}", t.hour, t.minute) };
    let mut out = SunTimes { known: true, city: place::city().map(|c| c.name).unwrap_or_default(), ..Default::default() };
    match sun::day(place, now.unix() - i64::from(now.second_of_day())) {
        Sun::Moves { rise, set } => (out.rise, out.set) = (rise.map(time), set.map(time)),
        Sun::AlwaysUp => out.up = true,
        Sun::AlwaysDown => {}
    }
    out
}
