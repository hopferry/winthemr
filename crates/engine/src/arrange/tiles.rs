//! Gives windows their places, and moves them there. Only position and size
//! change, with the same call an app would use itself.
use super::snapshot::{frame, outer};
use crate::apps::running;
use crate::dwm;
use crate::render::{curve::lerp, monitors, RectI};
use std::{collections::{HashMap, HashSet}, time::{Duration, Instant}};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;
use winthemr_theme::{arrange::{ease, places, Place, LAYOUTS}, Arrange};

const SHARE_STEP: f32 = 5.0;

struct Trip { hwnd: isize, from: (i32, i32), to: RectI, start: Instant }

#[derive(Default)]
pub struct Tiles {
    /// Every window that has a place, also while it is minimised.
    order: Vec<isize>,
    /// Let go with a hotkey.
    free: HashSet<isize>,
    /// Where people had them, to put them back.
    homes: HashMap<isize, RectI>,
    /// Where they should be now, as people see them.
    targets: HashMap<isize, RectI>,
    trips: Vec<Trip>,
    /// Under the user's mouse right now.
    held: Option<isize>,
    /// Chosen with a hotkey; the theme's own until then.
    layout: Option<String>,
    share: Option<f32>,
}

fn window(hwnd: isize) -> HWND { HWND(hwnd as *mut _) }
fn exists(hwnd: isize) -> bool { unsafe { IsWindow(Some(window(hwnd))) }.as_bool() }

/// Resizable windows of ordinary apps. Dialogs, tool windows and those kept on
/// top of everything stay where they are.
fn can_arrange(hwnd: HWND, keep_free: &[String]) -> bool {
    unsafe {
        let (style, ex) = (GetWindowLongW(hwnd, GWL_STYLE) as u32, GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
        if style & WS_THICKFRAME.0 == 0 || ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TOPMOST.0) != 0 { return false; }
        if IsIconic(hwnd).as_bool() || GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid()) || !dwm::is_suitable(hwnd) { return false; }
    }
    if keep_free.is_empty() { return true; }
    let program = running::program_of(hwnd);
    let name = program.rsplit('\\').next().unwrap_or("");
    !keep_free.iter().any(|f| name == f.to_lowercase() || name.strip_suffix(".exe") == Some(&f.to_lowercase()))
}

fn pixels(p: Place) -> RectI {
    let (x, y) = (p.x.round() as i32, p.y.round() as i32);
    RectI::new(x, y, (p.x + p.w).round() as i32 - x, (p.y + p.h).round() as i32 - y)
}
fn place_of(r: RectI) -> Place { Place { x: r.x as f32, y: r.y as f32, w: r.w as f32, h: r.h as f32 } }
fn near(a: RectI, b: RectI) -> bool { (a.x - b.x).abs() <= 2 && (a.y - b.y).abs() <= 2 }

/// Puts the part people see at `to`, adding the invisible edges.
fn put(hwnd: isize, to: RectI, size: bool) {
    let h = window(hwnd);
    let (Some(all), Some(seen)) = (outer(h), frame(h)) else { return };
    let edge = |n: i32| n.clamp(0, 40);
    let (left, top) = (edge(seen.x - all.x), edge(seen.y - all.y));
    let (right, bottom) = (edge(all.right() - seen.right()), edge(all.bottom() - seen.bottom()));
    let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS | if size { SET_WINDOW_POS_FLAGS(0) } else { SWP_NOSIZE };
    unsafe { let _ = SetWindowPos(h, None, to.x - left, to.y - top, to.w + left + right, to.h + top + bottom, flags); }
}

impl Tiles {
    /// The theme's wishes with what was changed by hotkey since.
    pub fn wishes(&self, a: &Arrange) -> Arrange {
        Arrange { layout: self.layout.clone().unwrap_or_else(|| a.layout.clone()), main_share: self.share.unwrap_or(a.main_share), ..a.clone() }
    }
    pub fn forget_choices(&mut self) { (self.layout, self.share) = (None, None); }
    pub fn moving(&self) -> bool { !self.trips.is_empty() }
    pub fn knows(&self, hwnd: isize) -> bool { self.targets.contains_key(&hwnd) }

    /// Gives every window its place. `fresh` goes there at once: it has just
    /// opened and nobody has seen it yet. `calm` moves all of them at once.
    pub fn arrange(&mut self, theirs: &Arrange, now: Instant, fresh: Option<isize>, calm: bool) {
        let a = self.wishes(theirs);
        if a.layout == "free" { return self.release(); }
        let found: Vec<isize> = dwm::all_windows().into_iter().filter(|h| can_arrange(*h, &a.keep_free)).map(|h| h.0 as isize).filter(|h| !self.free.contains(h)).collect();
        self.order.retain(|h| exists(*h) && !self.free.contains(h));
        self.homes.retain(|h, _| exists(*h));
        self.targets.retain(|h, _| found.contains(h));
        let begins = self.order.is_empty();
        for h in &found {
            if self.order.contains(h) { continue; }
            if begins || a.new_windows != "first" { self.order.push(*h); } else { self.order.insert(0, *h); }
        }
        for m in monitors() {
            let mine: Vec<isize> = self.on_monitor(&found, m.rect);
            for (hwnd, place) in mine.iter().zip(places(&a, place_of(m.work), mine.len(), m.scale)) {
                let to = pixels(place);
                // A maximised window keeps its place for when it is small again.
                if self.held == Some(*hwnd) || unsafe { IsZoomed(window(*hwnd)) }.as_bool() { continue; }
                self.send(*hwnd, to, now, calm || fresh == Some(*hwnd) || a.travel == "snap");
            }
        }
    }

    /// Windows with a place on one screen, in order. One on its way counts for
    /// the screen it goes to.
    fn on_monitor(&self, found: &[isize], monitor: RectI) -> Vec<isize> {
        self.order.iter().copied().filter(|h| found.contains(h)).filter(|h| {
            let Some(at) = self.trips.iter().find(|t| t.hwnd == *h).map(|t| t.to).or_else(|| frame(window(*h))) else { return false };
            let monitor_of = monitors().into_iter().max_by_key(|m| overlap(m.rect, at)).map(|m| m.rect);
            monitor_of == Some(monitor)
        }).collect()
    }

    fn send(&mut self, hwnd: isize, to: RectI, now: Instant, at_once: bool) {
        let Some(at) = frame(window(hwnd)) else { return };
        if self.targets.get(&hwnd) == Some(&to) && (near(at, to) || self.trips.iter().any(|t| t.hwnd == hwnd)) { return; }
        if let Some(all) = outer(window(hwnd)) { self.homes.entry(hwnd).or_insert(all); }
        self.targets.insert(hwnd, to);
        self.trips.retain(|t| t.hwnd != hwnd);
        if at_once || near(at, to) { return put(hwnd, to, true); }
        // The new size right away, then only the position: that is smooth even
        // with apps that take long to draw themselves again.
        put(hwnd, RectI::new(at.x, at.y, to.w, to.h), true);
        self.trips.push(Trip { hwnd, from: (at.x, at.y), to, start: now });
    }

    /// One frame of all movements. True when the last one has arrived.
    pub fn step(&mut self, a: &Arrange, now: Instant) -> bool {
        let before = self.trips.len();
        let length = Duration::from_secs_f32(a.travel_seconds.clamp(0.05, 3.0)).as_secs_f32();
        self.trips.retain(|t| {
            if !exists(t.hwnd) || unsafe { IsIconic(window(t.hwnd)) }.as_bool() { return false; }
            let part = now.saturating_duration_since(t.start).as_secs_f32() / length;
            if part >= 1.0 { put(t.hwnd, t.to, true); return false; }
            let k = ease(&a.travel, part);
            let along = |from: i32, to: i32| lerp(from as f32, to as f32, k).round() as i32;
            put(t.hwnd, RectI::new(along(t.from.0, t.to.x), along(t.from.1, t.to.y), t.to.w, t.to.h), false);
            true
        });
        before > 0 && self.trips.is_empty()
    }

    /// The user takes hold of a window.
    pub fn grabbed(&mut self, hwnd: isize) {
        self.held = Some(hwnd);
        self.trips.retain(|t| t.hwnd != hwnd);
    }

    /// The user lets go: on another window they change places, and a new size of
    /// the main window becomes its share.
    pub fn dropped(&mut self, theirs: &Arrange, hwnd: isize) {
        self.held = None;
        let Some(old) = self.targets.remove(&hwnd) else { return };
        let Some(now) = frame(window(hwnd)) else { return };
        let a = self.wishes(theirs);
        if (now.w - old.w).abs() > 8 || (now.h - old.h).abs() > 8 {
            let Some(m) = monitors().into_iter().find(|m| overlap(m.rect, old) > 0) else { return };
            let main = self.order.iter().find(|h| **h == hwnd || self.targets.get(h).is_some_and(|t| overlap(m.rect, *t) > 0));
            if main != Some(&hwnd) || !["main", "centre", "spiral"].contains(&a.layout.as_str()) { return; }
            let tall = a.layout == "main" && ["top", "bottom"].contains(&a.main_side.as_str());
            let part = if tall { now.h as f32 / m.work.h as f32 } else { now.w as f32 / m.work.w as f32 };
            self.share = Some((part * 100.0).clamp(20.0, 80.0));
            return;
        }
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_err() { return; }
        let other = self.targets.iter().find(|(_, r)| r.contains(p.x, p.y)).map(|(h, _)| *h);
        if let Some(other) = other { self.swap(hwnd, other); }
    }

    fn swap(&mut self, a: isize, b: isize) {
        let at = |h| self.order.iter().position(|o| *o == h);
        if let (Some(a), Some(b)) = (at(a), at(b)) { self.order.swap(a, b); }
    }

    /// The windows on the same screen as this one, in order.
    fn beside(&self, hwnd: isize) -> Vec<isize> {
        let Some(at) = self.targets.get(&hwnd).copied().or_else(|| frame(window(hwnd))) else { return vec![] };
        let Some(m) = monitors().into_iter().max_by_key(|m| overlap(m.rect, at)) else { return vec![] };
        self.order.iter().copied().filter(|h| self.targets.get(h).is_some_and(|t| overlap(m.rect, *t) * 2 > t.w as i64 * t.h as i64)).collect()
    }

    /// A hotkey. The caller arranges again afterwards.
    pub fn command(&mut self, theirs: &Arrange, command: &str) {
        let front = running::foreground();
        let row = self.beside(front);
        let here = row.iter().position(|h| *h == front);
        let next = |by: usize| here.map(|i| row[(i + by) % row.len()]).or(row.first().copied());
        match command {
            "nextLayout" => {
                let now = self.wishes(theirs).layout;
                let i = LAYOUTS.iter().position(|l| *l == now).unwrap_or(0);
                self.layout = Some(LAYOUTS[(i + 1) % LAYOUTS.len()].into());
            }
            "nextWindow" => if let Some(h) = next(1) { running::focus(h); },
            "previousWindow" => if let Some(h) = next(row.len().max(1) - 1) { running::focus(h); },
            "swapWindow" => if let (Some(_), Some(h)) = (here, next(1)) { self.swap(front, h); },
            "makeMain" => if let (Some(_), Some(first)) = (here, row.first()) { self.swap(front, *first); },
            "freeWindow" => if !self.free.remove(&front) && self.knows(front) {
                self.free.insert(front);
                self.targets.remove(&front);
                self.trips.retain(|t| t.hwnd != front);
                if let Some(home) = self.homes.remove(&front) { back(front, home); }
            },
            "widerMain" | "narrowerMain" => {
                let step = if command == "widerMain" { SHARE_STEP } else { -SHARE_STEP };
                self.share = Some((self.share.unwrap_or(theirs.main_share) + step).clamp(20.0, 80.0));
            }
            other => crate::log!("unknown window command {other}"),
        }
    }

    /// Everything back to where people had it, unless they moved it since.
    pub fn release(&mut self) {
        self.trips.clear();
        self.order.clear();
        let targets = std::mem::take(&mut self.targets);
        for (hwnd, home) in std::mem::take(&mut self.homes) {
            let untouched = targets.contains_key(&hwnd) && exists(hwnd) && !unsafe { IsZoomed(window(hwnd)) }.as_bool();
            if untouched { back(hwnd, home); }
        }
    }
}

fn back(hwnd: isize, home: RectI) {
    unsafe { let _ = SetWindowPos(window(hwnd), None, home.x, home.y, home.w, home.h, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS); }
}

fn overlap(a: RectI, b: RectI) -> i64 {
    let w = a.right().min(b.right()) - a.x.max(b.x);
    let h = a.bottom().min(b.bottom()) - a.y.max(b.y);
    if w > 0 && h > 0 { w as i64 * h as i64 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_share_their_edge_after_rounding() {
        let a = Arrange { layout: "columns".into(), gap: 0.0, margin: 0.0, ..Default::default() };
        let all: Vec<RectI> = places(&a, place_of(RectI::new(0, 0, 1000, 700)), 3, 1.0).into_iter().map(pixels).collect();
        assert!(all.windows(2).all(|w| w[0].right() == w[1].x) && all[2].right() == 1000);
    }

    #[test]
    fn hotkeys_change_the_theme_only_until_the_next_one() {
        let theme = Arrange { layout: "single".into(), main_share: 78.0, ..Default::default() };
        let mut t = Tiles::default();
        t.command(&theme, "nextLayout");
        assert_eq!(t.wishes(&theme).layout, "free", "after the last comes the first");
        t.command(&theme, "widerMain");
        assert_eq!(t.wishes(&theme).main_share, 80.0);
        t.forget_choices();
        assert_eq!(t.wishes(&theme), theme);
    }

    #[test]
    fn overlap_is_an_area() {
        let a = RectI::new(0, 0, 100, 100);
        assert_eq!(overlap(a, RectI::new(90, 50, 100, 100)), 500);
        assert_eq!(overlap(a, RectI::new(100, 0, 10, 10)), 0);
    }
}
