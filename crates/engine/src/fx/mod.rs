//! Mouse trails and click effects, on a see-through window that lets every
//! click through and does not exist while the mouse rests.
mod draw;
mod particles;
pub mod raw_mouse;

use crate::apps::{comfort, running};
use crate::dwm;
use crate::render::{ColorF, Component, Cx, RectF, SurfaceWindow, SystemEvent, Wake, WindowEvent, WindowId, WindowOptions, Z};
use anyhow::Result;
use draw::{Shapes, Style};
use particles::{Scene, TrailKind};
use raw_mouse::{pointer, Clicks, RawMouse};
use std::any::Any;
use std::time::{Duration, Instant};
use winthemr_theme::Mouse;

const NAME: &str = "fx";
/// Still for this long after the last effect ended: sleep.
const REST: f32 = 0.5;
/// How often to see whether a full-screen app has gone, besides focus changes.
const RETRY: Duration = Duration::from_secs(3);
/// The window goes away after this long asleep, and its memory with it.
const DROP_AFTER: Duration = Duration::from_secs(4);

struct Woke { clicked: bool }

struct Trail { kind: TrailKind, colors: Vec<ColorF>, size: f32, length: f32 }
struct Click { style: String, colors: Vec<ColorF>, size: f32 }

#[derive(PartialEq)]
enum State {
    /// Waiting for Windows to say the mouse moved.
    Asleep,
    Awake,
    /// A full-screen app is in front.
    Blocked,
}

pub struct Effects {
    mouse: Option<RawMouse>,
    window: Option<SurfaceWindow>,
    trail: Option<Trail>,
    click: Option<Click>,
    scene: Scene,
    shapes: Shapes,
    clicks: Clicks,
    state: State,
    epoch: Instant,
    moved_at: f32,
    last: (i32, i32),
    /// What the last frame covered and this one has to clear.
    drawn: Option<RectF>,
    asleep_since: Instant,
    checked_at: Instant,
}

impl Default for Effects {
    fn default() -> Self {
        let now = Instant::now();
        Self { mouse: None, window: None, trail: None, click: None, scene: Scene::default(), shapes: Shapes::default(), clicks: Clicks::default(), state: State::Asleep, epoch: now,
            moved_at: 0.0, last: (0, 0), drawn: None, asleep_since: now, checked_at: now }
    }
}

impl Component for Effects {
    fn name(&self) -> &'static str { NAME }

    fn apply(&mut self, cx: &mut Cx) -> Result<()> {
        let Mouse { trail, click, .. } = &cx.theme.theme.mouse;
        // These effects are nothing but motion, so they respect that switch.
        if (trail.is_none() && click.is_none()) || !comfort::animations_on() {
            self.stop(cx);
            return Ok(());
        }
        let colors = |list: &[String], fallback: &str| -> Vec<ColorF> {
            if list.is_empty() { vec![cx.theme.color(fallback)] } else { list.iter().map(|c| cx.theme.color(c)).collect() }
        };
        self.trail = trail.as_ref().map(|t| Trail { kind: TrailKind::parse(&t.style), colors: colors(&t.colors, "$accent"), size: t.size.clamp(1.0, 40.0), length: t.length.clamp(0.1, 2.0) });
        self.click = click.as_ref().map(|c| Click { style: c.style.clone(), colors: colors(&c.colors, "$accent"), size: c.size.clamp(8.0, 200.0) });
        (self.window, self.scene, self.shapes, self.drawn) = (None, Scene::default(), Shapes::default(), None);
        if self.mouse.is_none() {
            let poster = cx.poster.clone();
            self.mouse = Some(RawMouse::new(move |clicked| poster.to(NAME, Woke { clicked }))?);
        }
        self.sleep();
        Ok(())
    }

    fn on_window(&mut self, _: &mut Cx, _: WindowId, event: &WindowEvent) {
        if *event == WindowEvent::Destroyed { self.window = None; }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        if *event == SystemEvent::ForegroundChanged && self.state == State::Blocked { cx.redraw(); }
    }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) {
        let (Ok(woke), State::Asleep, true) = (message.downcast::<Woke>(), &self.state, self.mouse.is_some()) else { return };
        self.state = State::Awake;
        self.clicks.check(); // forget clicks from while it slept
        self.moved_at = self.time(cx.now);
        if let Some(at) = pointer() { self.last = at; }
        if self.is_blocked(cx) { self.state = State::Blocked; }
        else if woke.clicked { self.click_at(cx); }
        cx.redraw();
    }

    fn frame(&mut self, cx: &mut Cx) -> Wake {
        if self.mouse.is_none() { return Wake::Idle; }
        match self.state {
            State::Asleep => {
                if self.window.is_none() { return Wake::Idle; }
                if cx.now.duration_since(self.asleep_since) >= DROP_AFTER { self.window = None; return Wake::Idle; }
                Wake::At(self.asleep_since + DROP_AFTER)
            }
            State::Blocked => {
                if self.is_blocked(cx) { return Wake::after(cx, RETRY); }
                self.sleep();
                Wake::Idle
            }
            State::Awake => self.animate(cx),
        }
    }

    fn stop(&mut self, _cx: &mut Cx) { *self = Self::default(); }
}

impl Effects {
    fn time(&self, now: Instant) -> f32 { now.duration_since(self.epoch).as_secs_f32() }

    fn sleep(&mut self) {
        self.state = State::Asleep;
        self.asleep_since = Instant::now();
        // Small numbers keep the maths exact on a PC that is never turned off.
        (self.epoch, self.scene) = (self.asleep_since, Scene::default());
        if let Some(w) = &self.window { w.hide(); }
        if let Some(m) = &self.mouse { m.listen(); }
    }

    fn is_blocked(&self, cx: &Cx) -> bool {
        dwm::is_fullscreen_on(running::foreground(), cx.monitor_at(self.last.0, self.last.1).rect)
    }

    fn animate(&mut self, cx: &mut Cx) -> Wake {
        let now = self.time(cx.now);
        if cx.now.duration_since(self.checked_at) > Duration::from_secs(1) {
            self.checked_at = cx.now;
            if self.is_blocked(cx) {
                (self.state, self.window, self.drawn, self.scene) = (State::Blocked, None, None, Scene::default());
                return Wake::after(cx, RETRY);
            }
        }
        let at = pointer();
        if let Some(at) = at.filter(|at| *at != self.last) {
            self.last = at;
            self.moved_at = now;
        }
        if self.clicks.check() && at.is_some() { self.click_at(cx); }
        if let (Some(_), Some(trail)) = (at, &self.trail) {
            let (kind, size, length) = (trail.kind, trail.size, trail.length);
            let (x, y) = self.local(cx, true);
            self.scene.moved(kind, x, y, now, size, length);
        }
        let length = self.trail.as_ref().map_or(0.0, |t| t.length);
        let alive = self.scene.tidy(now, length);
        // A path of one point is a resting pointer: nothing to see.
        let visible = !self.scene.particles.is_empty() || self.scene.path.len() > 1;
        if visible || self.drawn.is_some() { if let Err(e) = self.paint(cx, now, visible) { crate::log!("mouse effects: {e:#}"); self.window = None; } }
        if visible { return Wake::Smooth; }
        if now - self.moved_at > REST && !(alive && self.scene.path.len() > 1) {
            self.sleep();
            return Wake::At(self.asleep_since + DROP_AFTER);
        }
        // Waiting for the next move: a trail wants to start at once, a click
        // effect can be a moment late.
        if self.trail.is_some() { Wake::Smooth } else { Wake::after(cx, Duration::from_millis(33)) }
    }

    fn click_at(&mut self, cx: &mut Cx) {
        let now = self.time(cx.now);
        let (x, y) = self.local(cx, true);
        if let Some(click) = &self.click { self.scene.clicked(&click.style, x, y, now, click.size); }
    }

    /// The pointer in DIPs of the monitor it is on. Moves the overlay there.
    fn local(&mut self, cx: &mut Cx, follow: bool) -> (f32, f32) {
        let monitor = cx.monitor_at(self.last.0, self.last.1).clone();
        if follow && self.window.as_ref().is_none_or(|w| w.rect() != monitor.rect) {
            self.scene = Scene::default();
            self.drawn = None;
            self.window = cx.create_window(&WindowOptions { name: "WinThemr Effects", rect: monitor.rect, z: Z::Top, click_through: true, ..Default::default() })
                .map_err(|e| crate::log!("mouse effects: {e:#}")).ok();
        }
        ((self.last.0 - monitor.rect.x) as f32 / monitor.scale, (self.last.1 - monitor.rect.y) as f32 / monitor.scale)
    }

    fn paint(&mut self, cx: &mut Cx, now: f32, visible: bool) -> Result<()> {
        let Some(window) = &self.window else { return Ok(()) };
        let size = self.trail.as_ref().map_or(0.0, |t| t.size);
        let covers = if visible { draw::bounds(&self.scene, now, size) } else { None };
        let screen = window.rect().to_dips(window.scale());
        let screen = RectF::new(0.0, 0.0, screen.w, screen.h);
        let dirty = match (covers, self.drawn) { (Some(a), Some(b)) => a.union(&b), (Some(a), None) | (None, Some(a)) => a, _ => return Ok(()) };
        let style = Style { trail: self.trail.as_ref().map(|t| (t.kind, t.colors.as_slice(), t.size, t.length)), click: self.click.as_ref().map_or(&[], |c| &c.colors) };
        let (scene, shapes) = (&self.scene, &mut self.shapes);
        if let Some(dirty) = intersect(dirty, screen) {
            window.paint(&cx.theme, Some(dirty), |p| if visible { draw::paint(p, scene, &style, shapes, now) })?;
        }
        if !window.is_visible() { window.show(); }
        self.drawn = covers;
        Ok(())
    }
}

fn intersect(a: RectF, b: RectF) -> Option<RectF> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (w, h) = (a.right().min(b.right()) - x, a.bottom().min(b.bottom()) - y);
    (w > 0.0 && h > 0.0).then(|| RectF::new(x, y, w, h))
}
