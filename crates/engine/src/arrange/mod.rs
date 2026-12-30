//! What a tiling window manager does on Linux: layouts with gaps, and windows
//! that open, close and travel in style. Uses only documented calls and puts no
//! code into other apps.
//!
//! **Opening.** The shell tells us about a new window when Windows has just begun
//! to fade it in. We make it nearly invisible, take its picture as soon as it has
//! drawn itself, play a film with that picture, and lift the veil at the end.
//! Whatever goes wrong, the veil is gone after a moment.
//!
//! **Closing.** By then the window is gone, so we keep one picture: of the window
//! that has the focus. A window closed in the background just disappears.
mod film;
mod snapshot;
mod tiles;

use crate::apps::message_window::WinEvent;
use crate::apps::{comfort, running, AppEvent, Watcher};
use crate::dwm::{self, Veil};
use crate::render::{Command, Component, Cx, RectI, SystemEvent, Wake};
use film::{Film, Projector, Scenery};
use snapshot::Picture;
use std::time::{Duration, Instant};
use tiles::Tiles;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;
use winthemr_theme::{arrange::ease, builtin, moves::Effect, Arrange, WindowMove};

const NAME: &str = "arrange";
/// Most apps have drawn their first picture by then.
const FIRST_LOOK: Duration = Duration::from_millis(50);
const LOOKS: u32 = 8;
/// A veil never stays longer than this without a film.
const PATIENCE: Duration = Duration::from_millis(900);
/// The film stays a moment, until the real window is on the screen again.
const HANDOVER: Duration = Duration::from_millis(60);
/// Opening twenty windows at once should not play twenty films.
const MOST_FILMS: usize = 4;

/// What our hooks saw. The handler only passes it on.
#[derive(Debug, Clone, Copy)]
enum Seen { Created(isize), Minimising(isize), Restoring(isize), Grabbed(isize), Dropped(isize), Shown(isize), Hidden }

struct Developed { film: u64, picture: Option<Picture> }
struct Kept { hwnd: isize, picture: Option<Picture> }

enum Scene {
    /// Behind its veil, waiting for a picture.
    Waiting { until: Instant },
    Playing { film: Film, start: Instant },
    Handover { _film: Film, until: Instant },
}

struct Show { id: u64, hwnd: isize, how: WindowMove, leaving: bool, scene: Scene, veil: Option<Veil>, picture: Option<Picture> }

struct Hooks { _watcher: Watcher, _events: Vec<WinEvent> }

#[derive(Default)]
pub struct Arranger {
    wanted: Arrange,
    corners: Option<String>,
    hooks: Option<Hooks>,
    tiles: Tiles,
    shows: Vec<Show>,
    projector: Option<Projector>,
    /// The window with the focus: its picture and where it was.
    last: Option<(isize, Picture, RectI)>,
    films: u64,
    /// Store apps announce themselves before they can be seen.
    expected: Vec<(isize, Instant)>,
    tidy: Option<Instant>,
    look: Option<Instant>,
}

fn window(hwnd: isize) -> HWND { HWND(hwnd as *mut _) }
fn ours(m: &WindowMove) -> bool { m.effect != "windows" }
fn plays(m: &WindowMove) -> bool { !["windows", "snap"].contains(&m.effect.as_str()) }
fn effect(id: &str) -> Option<&'static Effect> { builtin::moves().iter().find(|e| e.id == id) }

impl Component for Arranger {
    fn name(&self) -> &'static str { NAME }

    fn apply(&mut self, cx: &mut Cx) -> anyhow::Result<()> {
        let theme = &cx.theme.theme;
        let mut wanted = theme.arrange.clone();
        // People who switched animations off in Windows mean these too.
        if !comfort::animations_on() || comfort::high_contrast() {
            for m in [&mut wanted.open, &mut wanted.close, &mut wanted.minimise, &mut wanted.restore] { m.effect = "windows".into(); }
            wanted.travel = "snap".into();
        }
        self.corners = theme.windows.corners.clone();
        if self.projector.as_ref().is_some_and(|p| !p.belongs_to(&cx.gfx)) { self.shows.clear(); self.projector = None; }
        let new = wanted != self.wanted;
        if new {
            if wanted.layout != self.wanted.layout || wanted.main_share != self.wanted.main_share { self.tiles.forget_choices(); }
            let still = self.stills();
            self.wanted = wanted;
            if still != self.stills() { self.still_all(); }
            if !self.wants_pictures() { self.last = None; }
        }
        let busy = self.tiles.wishes(&self.wanted).layout != "free" || [&self.wanted.open, &self.wanted.close, &self.wanted.minimise, &self.wanted.restore].into_iter().any(ours);
        if !busy {
            if self.hooks.is_some() { self.quiet_down(); }
            return Ok(());
        }
        // Which events are worth hearing depends on the theme.
        if new || self.hooks.is_none() {
            self.hooks = None;
            self.hooks = Some(self.listen(cx)?);
        }
        self.prepare(cx);
        self.tiles.arrange(&self.wanted, cx.now, None, false);
        self.look = Some(cx.now + Duration::from_millis(300));
        Ok(())
    }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn std::any::Any + Send>) {
        if self.hooks.is_none() { return; }
        let message = match message.downcast::<AppEvent>() {
            Ok(event) => return self.app_event(cx, *event),
            Err(other) => other,
        };
        let message = match message.downcast::<Seen>() {
            Ok(seen) => return self.seen(cx, *seen),
            Err(other) => other,
        };
        let message = match message.downcast::<Developed>() {
            Ok(developed) => return self.developed(cx, *developed),
            Err(other) => other,
        };
        if let Ok(kept) = message.downcast::<Kept>() {
            let Kept { hwnd, picture } = *kept;
            if let (Some(picture), Some(at), true) = (picture, snapshot::frame(window(hwnd)), running::foreground() == hwnd) { self.last = Some((hwnd, picture, at)); }
        }
    }

    fn on_command(&mut self, cx: &mut Cx, command: &Command) {
        match command {
            Command::Arrange(command) => {
                // From "free" there is nothing listening yet.
                if self.hooks.is_none() { match self.listen(cx) { Ok(h) => self.hooks = Some(h), Err(e) => return crate::log!("{NAME}: {e:#}") } }
                self.tiles.command(&self.wanted, command);
                self.tiles.arrange(&self.wanted, cx.now, None, false);
                cx.redraw();
            }
            // Nothing is drawn while paused, so nothing may stay hidden.
            Command::Pause(true) => self.shows.clear(),
            _ => {}
        }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        if cx.asleep() || matches!(event, SystemEvent::Locked(true) | SystemEvent::DisplayOff(true) | SystemEvent::Sleeping | SystemEvent::SessionEnding) { self.shows.clear(); }
    }

    fn frame(&mut self, cx: &mut Cx) -> Wake {
        if self.hooks.is_none() { return Wake::Idle; }
        let mut wake = Wake::Idle;
        if self.tidy.is_some_and(|t| t <= cx.now) {
            self.tidy = None;
            self.tiles.arrange(&self.wanted, cx.now, None, false);
        }
        if self.tiles.moving() {
            // Its picture is still right, but it closes somewhere else now.
            if self.tiles.step(&self.wanted, cx.now) { self.look = Some(cx.now + Duration::from_millis(120)); } else { wake = Wake::Smooth; }
        }
        if self.look.is_some_and(|t| t <= cx.now) {
            self.look = None;
            self.keep_picture(cx);
        }
        self.expected.retain(|(_, until)| *until > cx.now);
        if self.play(cx) { wake = Wake::Smooth; }
        let waits = self.shows.iter().filter_map(|s| match s.scene { Scene::Waiting { until } => Some(until), _ => None });
        for at in waits.chain(self.tidy).chain(self.look) { wake = wake.or(Wake::At(at)); }
        wake
    }

    fn stop(&mut self, _cx: &mut Cx) {
        self.quiet_down();
        *self = Self::default();
    }
}

impl Arranger {
    fn wants_pictures(&self) -> bool { plays(&self.wanted.close) || plays(&self.wanted.minimise) }
    /// Whether Windows' own closing and minimising has to stop. For closing
    /// alone it may stay: ours covers it.
    fn stills(&self) -> bool { ours(&self.wanted.minimise) || self.wanted.close.effect == "snap" || self.wanted.open.effect == "snap" }

    fn listen(&self, cx: &Cx) -> anyhow::Result<Hooks> {
        let poster = cx.poster.clone();
        let watcher = Watcher::new(move |event| poster.to(NAME, event))?;
        let hook = |event: u32, tell: fn(HWND) -> Option<Seen>| {
            let poster = cx.poster.clone();
            WinEvent::new(event, move |_, hwnd| if let Some(seen) = tell(hwnd) { poster.to(NAME, seen); })
        };
        let mut events = vec![
            hook(EVENT_SYSTEM_MINIMIZESTART, |h| Some(Seen::Minimising(h.0 as isize))),
            hook(EVENT_SYSTEM_MINIMIZEEND, |h| Some(Seen::Restoring(h.0 as isize))),
            hook(EVENT_SYSTEM_MOVESIZESTART, |h| Some(Seen::Grabbed(h.0 as isize))),
            hook(EVENT_SYSTEM_MOVESIZEEND, |h| Some(Seen::Dropped(h.0 as isize))),
            hook(EVENT_OBJECT_UNCLOAKED, |h| Some(Seen::Shown(h.0 as isize))),
            hook(EVENT_OBJECT_CLOAKED, |_| Some(Seen::Hidden)),
        ];
        // Only "at once" has to know about a window before it is shown. Buttons
        // and lists are created all the time, so they are left out right here.
        if self.wanted.open.effect == "snap" {
            events.push(hook(EVENT_OBJECT_CREATE, |h| {
                let style = unsafe { GetWindowLongW(h, GWL_STYLE) } as u32;
                (style & WS_CHILD.0 == 0 && style & WS_CAPTION.0 == WS_CAPTION.0).then_some(Seen::Created(h.0 as isize))
            }));
        }
        Ok(Hooks { _watcher: watcher, _events: events })
    }

    /// Compiles what the theme uses now, not while a window waits for it.
    fn prepare(&mut self, cx: &Cx) {
        let wanted: Vec<_> = [&self.wanted.open, &self.wanted.close, &self.wanted.minimise, &self.wanted.restore].into_iter().filter_map(|m| effect(&m.effect)).collect();
        if wanted.is_empty() { return; }
        if self.projector.is_none() {
            match Projector::new(&cx.gfx) { Ok(p) => self.projector = Some(p), Err(e) => return crate::log!("{NAME}: {e:#}") }
        }
        let Some(projector) = &mut self.projector else { return };
        for e in wanted { if let Err(error) = projector.effect(e) { crate::log!("{NAME}: {error:#}"); } }
    }

    /// Lets go of every window.
    fn quiet_down(&mut self) {
        self.hooks = None;
        self.shows.clear();
        self.last = None;
        (self.tidy, self.look) = (None, None);
        self.tiles.release();
        for h in dwm::all_windows() { dwm::keep_still(h, false); }
    }

    fn still_all(&self) {
        let on = self.stills();
        for h in dwm::all_windows() { if !on || dwm::is_suitable(h) { dwm::keep_still(h, on); } }
    }

    fn app_event(&mut self, cx: &mut Cx, event: AppEvent) {
        match event {
            AppEvent::Opened(hwnd) => self.opened(cx, hwnd),
            AppEvent::Closed(hwnd) => {
                self.leaves(cx, hwnd, false);
                self.tidy_soon(cx, 30);
            }
            AppEvent::Focused(_) => self.look_soon(cx, 350),
            // A new title usually means new content. Not more than twice a second.
            AppEvent::Changed(hwnd) if hwnd == running::foreground() => self.look_soon(cx, 600),
            _ => {}
        }
    }

    fn seen(&mut self, cx: &mut Cx, seen: Seen) {
        match seen {
            Seen::Created(hwnd) => dwm::keep_still(window(hwnd), true),
            Seen::Minimising(hwnd) => {
                self.leaves(cx, hwnd, true);
                // Windows' own way back begins invisible, which hides the moment before our veil.
                if plays(&self.wanted.restore) || !ours(&self.wanted.restore) { dwm::keep_still(window(hwnd), false); }
                self.tidy_soon(cx, 30);
            }
            Seen::Restoring(hwnd) => {
                self.tiles.arrange(&self.wanted, cx.now, Some(hwnd), false);
                self.enters(cx, hwnd, self.wanted.restore.clone());
            }
            Seen::Grabbed(hwnd) => self.tiles.grabbed(hwnd),
            Seen::Dropped(hwnd) => {
                self.tiles.dropped(&self.wanted, hwnd);
                self.tiles.arrange(&self.wanted, cx.now, None, false);
                self.look_soon(cx, 200);
            }
            Seen::Shown(hwnd) => {
                if let Some(i) = self.expected.iter().position(|(h, _)| *h == hwnd) { self.expected.remove(i); self.opened(cx, hwnd); } else { self.tidy_soon(cx, 60); }
            }
            Seen::Hidden => self.tidy_soon(cx, 60),
        }
        cx.redraw();
    }

    fn tidy_soon(&mut self, cx: &mut Cx, ms: u64) {
        self.tidy.get_or_insert(cx.now + Duration::from_millis(ms));
        cx.redraw();
    }
    fn look_soon(&mut self, cx: &mut Cx, ms: u64) {
        if !self.wants_pictures() { return; }
        self.look.get_or_insert(cx.now + Duration::from_millis(ms));
        cx.redraw();
    }

    fn opened(&mut self, cx: &mut Cx, hwnd: isize) {
        let h = window(hwnd);
        if running::is_cloaked(h) {
            self.expected.push((hwnd, cx.now + Duration::from_secs(5)));
            return;
        }
        if !dwm::is_suitable(h) { return; }
        // First the veil, then its place: nobody has to see it jump.
        self.enters(cx, hwnd, self.wanted.open.clone());
        self.tiles.arrange(&self.wanted, cx.now, Some(hwnd), false);
        cx.redraw();
    }

    fn enters(&mut self, cx: &mut Cx, hwnd: isize, how: WindowMove) {
        let h = window(hwnd);
        self.shows.retain(|s| s.hwnd != hwnd);
        let room = self.shows.len() < MOST_FILMS && !cx.asleep() && dwm::is_suitable(h);
        let veil = if room && plays(&how) && self.projector.is_some() { Veil::new(h) } else { None };
        let Some(veil) = veil else {
            if self.stills() && dwm::is_suitable(h) { dwm::keep_still(h, true); }
            return self.look_soon(cx, 400);
        };
        self.films += 1;
        let (id, poster) = (self.films, cx.poster.clone());
        snapshot::take(hwnd, FIRST_LOOK, LOOKS, move |picture| poster.to(NAME, Developed { film: id, picture }));
        self.shows.push(Show { id, hwnd, how, leaving: false, scene: Scene::Waiting { until: cx.now + PATIENCE }, veil: Some(veil), picture: None });
        cx.redraw();
    }

    fn developed(&mut self, cx: &mut Cx, developed: Developed) {
        let Some(i) = self.shows.iter().position(|s| s.id == developed.film) else { return };
        let mut show = self.shows.remove(i);
        // Without a picture the show ends here, which lifts the veil.
        let (Some(picture), Some(at)) = (developed.picture, snapshot::frame(window(show.hwnd))) else {
            if self.stills() { dwm::keep_still(window(show.hwnd), true); }
            return;
        };
        if let Some(film) = self.film(cx, &show.how, &picture, at) {
            show.scene = Scene::Playing { film, start: cx.now };
            show.picture = Some(picture);
            self.shows.push(show);
            cx.redraw();
        }
    }

    /// Plays the end of a window that is already gone, from its last picture.
    fn leaves(&mut self, cx: &mut Cx, hwnd: isize, minimised: bool) {
        self.shows.retain(|s| s.hwnd != hwnd);
        let mut how = if minimised { self.wanted.minimise.clone() } else { self.wanted.close.clone() };
        // Windows' own closing is off when minimising is ours; something should happen.
        if !minimised && how.effect == "windows" && self.stills() { how = WindowMove { effect: "fade".into(), seconds: 0.15, ..how }; }
        if self.last.as_ref().is_none_or(|l| l.0 != hwnd) || !plays(&how) || cx.asleep() || self.shows.len() >= MOST_FILMS { return; }
        let Some((_, picture, at)) = self.last.take() else { return };
        self.films += 1;
        if let Some(film) = self.film(cx, &how, &picture, at) {
            self.shows.push(Show { id: self.films, hwnd, how, leaving: true, scene: Scene::Playing { film, start: cx.now }, veil: None, picture: None });
            cx.redraw();
        }
    }

    fn film(&mut self, cx: &mut Cx, how: &WindowMove, picture: &Picture, frame: RectI) -> Option<Film> {
        let effect = effect(&how.effect)?;
        let m = cx.monitor_at(frame.x + frame.w / 2, frame.y + frame.h / 2).clone();
        let mut p = POINT::default();
        let pointer = unsafe { GetCursorPos(&mut p) }.is_ok().then_some((p.x, p.y));
        // Someone who clicks in the taskbar has the pointer on the right button.
        let in_taskbar = pointer.filter(|(x, y)| m.rect.contains(*x, *y) && !m.work.contains(*x, *y));
        let target = in_taskbar.unwrap_or((m.rect.x + m.rect.w / 2, m.rect.bottom() - (m.rect.bottom() - m.work.bottom()).max(8) / 2));
        let round = match self.corners.as_deref() { Some("square") => 0.0, Some("roundSmall") => 4.0, _ => 8.0 };
        let radius = if frame.w >= m.work.w && frame.h >= m.work.h { 0.0 } else { round * m.scale };
        let color = |c: &str| { let c = cx.theme.rgba(c); [c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0, 1.0] };
        let at = Scenery { frame, monitor: m.rect, pointer, target, radius, colors: [color("$accent"), color("$accent2")] };
        if self.projector.as_ref().is_none_or(|p| !p.belongs_to(&cx.gfx)) { self.projector = Projector::new(&cx.gfx).ok(); }
        match Film::new(cx, self.projector.as_mut()?, effect, how, picture, &at) {
            Ok(film) => Some(film),
            Err(e) => { crate::log!("{NAME}: {e:#}"); cx.gfx.note_error(&e); None }
        }
    }

    /// Draws one frame of every film. True while there is more to come.
    fn play(&mut self, cx: &mut Cx) -> bool {
        let still = self.stills();
        let mut busy = false;
        for mut show in std::mem::take(&mut self.shows) {
            let done = |h: isize| if still { dwm::keep_still(window(h), true); };
            show.scene = match show.scene {
                Scene::Waiting { until } if until > cx.now => Scene::Waiting { until },
                Scene::Waiting { .. } => { done(show.hwnd); continue; }
                Scene::Handover { until, .. } if until <= cx.now => continue,
                handover @ Scene::Handover { .. } => { busy = true; handover }
                Scene::Playing { mut film, start } => {
                    let part = cx.now.saturating_duration_since(start).as_secs_f32() / show.how.seconds.clamp(0.05, 3.0);
                    let t = ease(&show.how.curve, if show.leaving { 1.0 - part } else { part });
                    let shown = self.projector.as_ref().map(|p| film.show(cx, p, t));
                    if let Some(Err(e)) = &shown { crate::log!("{NAME}: {e:#}"); cx.gfx.note_error(e); }
                    if !matches!(shown, Some(Ok(()))) { done(show.hwnd); continue; }
                    busy = true;
                    if part < 1.0 { Scene::Playing { film, start } } else if show.leaving { continue } else {
                        // Under the last picture, which is exactly the window, it comes back.
                        show.veil = None;
                        done(show.hwnd);
                        if let (Some(picture), Some(at), true) = (show.picture.take(), snapshot::frame(window(show.hwnd)), self.wants_pictures()) { self.last = Some((show.hwnd, picture, at)); }
                        self.look = Some(cx.now + Duration::from_millis(500));
                        Scene::Handover { _film: film, until: cx.now + HANDOVER }
                    }
                }
            };
            self.shows.push(show);
        }
        busy
    }

    /// A picture of the window in front, for when it closes.
    fn keep_picture(&mut self, cx: &Cx) {
        let hwnd = running::foreground();
        let h = window(hwnd);
        if !self.wants_pictures() || self.shows.iter().any(|s| s.hwnd == hwnd) || !dwm::is_suitable(h) { return; }
        if self.stills() { dwm::keep_still(h, true); }
        // A moved window keeps its picture until the new one is there.
        if let Some((old, _, at)) = &mut self.last { if let (true, Some(now)) = (*old == hwnd, snapshot::frame(h)) { *at = now; } }
        let poster = cx.poster.clone();
        snapshot::take(hwnd, Duration::ZERO, 1, move |picture| poster.to(NAME, Kept { hwnd, picture }));
    }
}
