//! Wallpapers behind the desktop icons, one window per monitor.
mod desktop;
mod particles;
pub use particles::ParticleField;
mod random;
pub use random::noise;
mod shader;
mod still;
mod video;

use crate::{render::*, scene::{self, Theatre}, sources::audio};
use anyhow::Result;
use desktop::Desktop;
use std::{any::Any, collections::BTreeMap, path::PathBuf, rc::Rc, time::{Duration, Instant}};
use windows::Win32::{Foundation::POINT, UI::WindowsAndMessaging::GetCursorPos};
use winthemr_theme::{Theme, Wallpaper, WallpaperSlot};

/// What a wallpaper may use while drawing. Everything is in DIPs.
pub struct Frame<'a> {
    pub gfx: &'a Rc<Gfx>,
    pub theme: &'a ThemeCtx,
    pub area: RectF,
    pub scale: f32,
    /// Seconds this wallpaper has been moving.
    pub time: f32,
    pub mouse: Option<(f32, f32)>,
    /// Loudness, 0..1.
    pub audio: f32,
    /// One picture for a gallery, so it may take a moment.
    pub preview: bool,
}

/// When a wallpaper wants to be drawn again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Next { Never, After(Duration), Frame }

pub trait Source {
    /// Draws the wallpaper into any painter, also for glass and previews.
    fn paint(&mut self, f: &Frame, p: &Painter);
    /// Shows a new frame in the desktop window.
    fn present(&mut self, f: &Frame, window: &SurfaceWindow) -> Result<()> { window.paint(f.theme, None, |p| self.paint(f, p)) }
    fn next(&self, f: &Frame) -> Next;
    /// Something happened that it has not shown yet.
    fn is_stale(&self) -> bool { false }
    /// Whether the last `present` changed the picture.
    fn changed(&self) -> bool { true }
    /// Still loading, so what `present` drew is not the real picture yet.
    fn is_loading(&self) -> bool { false }
    fn wants_audio(&self) -> bool { false }
    fn set_visible(&mut self, _visible: bool) {}
}

pub fn create(gfx: &Rc<Gfx>, theme: &ThemeCtx, wallpaper: &Wallpaper) -> Box<dyn Source> {
    match wallpaper {
        Wallpaper::Particles(p) => Box::new(ParticleField::new(p.clone(), theme)),
        Wallpaper::Shader { asset, params, colors } => match shader::ShaderWall::new(gfx, theme, asset, params, colors) {
            Ok(shader) => Box::new(shader),
            Err(e) => { crate::log!("shader {asset}: {e:#}"); Box::new(still::Still::broken(theme, "This animated wallpaper has a mistake in it", &format!("{e:#}"))) }
        },
        Wallpaper::Video { asset, fit, muted, speed } => match video::VideoWall::new(gfx, theme, asset, *fit, *muted, *speed) {
            Ok(video) => Box::new(video),
            Err(e) => { crate::log!("video {asset}: {e:#}"); Box::new(still::Still::broken(theme, "This video cannot be played on this PC", &format!("{e:#}"))) }
        },
        // On the desktop, scenes come from the theatre.
        Wallpaper::Scene(s) => scene::picture(s, theme),
        Wallpaper::Slideshow { assets, seconds, fit } => Box::new(still::Slideshow::new(assets.clone(), *seconds, *fit)),
        still => Box::new(still::Still::new(still.clone())),
    }
}

/// The wallpaper for a monitor: its own slot, or the one for all monitors.
pub fn for_monitor(theme: &Theme, index: usize) -> Option<&Wallpaper> { slot_for(theme, index).map(|(_, w)| w) }
fn slot_for(theme: &Theme, index: usize) -> Option<(usize, &Wallpaper)> {
    let slot = |wanted: Option<u32>| theme.wallpapers.iter().position(|s| s.monitor == wanted);
    slot(Some(index as u32)).or_else(|| slot(None)).map(|i| (i, &theme.wallpapers[i].source))
}

struct Screen { index: usize, monitor: Monitor, window: SurfaceWindow, source: Box<dyn Source>, time: f32, last: Option<Instant>, backdrop_at: Option<Instant>, next: Next, due: Option<Instant> }

#[derive(Default)]
pub struct WallpaperPart { desktop: Option<Desktop>, /** New wallpapers may finish their first picture, seen or not. */ born: Option<Instant>, screens: Vec<Screen>, /** Shown until the new ones have something to show. */ leaving: Vec<Screen>, theatre: Theatre, ear: Option<audio::Ear>, retry: Option<Instant>, shown: Option<Shown> }

/// What the screens were built from. Changing a widget must not restart a video.
#[derive(PartialEq, Clone)]
struct Shown { slots: Vec<WallpaperSlot>, palette: BTreeMap<String, String>, root: PathBuf, monitors: Rc<Vec<Monitor>> }

/// Shader time starts over after this, so its fractions stay precise.
const TIME_LIMIT: f32 = 4.0 * 3600.0;
/// Scenes and shaders are well under way after this.
const FIRST_LOOK: Duration = Duration::from_secs(4);
/// A video that has not started by then never will.
const GIVE_UP: Duration = Duration::from_secs(60);
/// Software frames faster than this need no brake.
const SOFTWARE_FRAME: Duration = Duration::from_millis(8);

impl WallpaperPart {
    fn build(&mut self, cx: &mut Cx) -> Result<()> {
        let t = &cx.theme;
        let wanted = Shown { slots: t.theme.wallpapers.clone(), palette: t.theme.palette.clone(), root: t.root.clone(), monitors: cx.monitors.clone() };
        let alive = self.desktop.is_some_and(|d| d.is_alive()) && self.screens.iter().all(|s| s.window.belongs_to(&cx.gfx));
        if alive && !self.screens.is_empty() && self.shown.as_ref() == Some(&wanted) { return Ok(()); }
        self.shown = Some(wanted);
        self.leaving = std::mem::take(&mut self.screens);
        self.theatre.clear();
        self.retry = None;
        cx.gfx.backdrops.clear();
        if cx.theme.theme.wallpapers.is_empty() {
            self.ear = None;
            self.leaving.clear();
            self.theatre.tidy();
            if let Some(d) = self.desktop.take() { d.repaint_original(); }
            return Ok(());
        }
        let Some(desktop) = Desktop::find() else {
            // Explorer is still starting.
            self.retry = Some(cx.now + Duration::from_millis(700));
            return Ok(());
        };
        self.desktop = Some(desktop);
        self.born = Some(cx.now);
        crate::log!("wallpaper: {}", desktop.describe());
        let theme = cx.theme.clone();
        for (index, monitor) in cx.monitors.clone().iter().enumerate() {
            let Some((slot, wallpaper)) = slot_for(&theme.theme, index) else { continue };
            let window = cx.create_window(&WindowOptions { name: "WinThemr Wallpaper", rect: desktop.to_parent(monitor.rect), z: Z::Desktop, click_through: true,
                focusable: false, parent: Some(desktop.parent) })?;
            let source = match wallpaper { Wallpaper::Scene(s) => self.theatre.wall(cx, slot, s, index, monitor), other => create(&cx.gfx, &cx.theme, other) };
            self.screens.push(Screen { index, monitor: monitor.clone(), window, source, time: 0.0, last: None, backdrop_at: None, next: Next::Never, due: Some(cx.now) });
        }
        self.theatre.tidy();
        self.theatre.built();
        let audio = self.screens.iter().any(|s| s.source.wants_audio());
        self.ear = audio.then(|| self.ear.take().unwrap_or_else(audio::Ear::new));
        Ok(())
    }
}

impl Screen {
    fn draw(&mut self, cx: &Cx, audio: f32) -> Result<()> {
        // After a pause, continue where it stopped instead of jumping ahead.
        let step = self.last.map_or(0.0, |l| cx.now.duration_since(l).as_secs_f32().min(1.0));
        self.last = Some(cx.now);
        self.time = (self.time + if self.next == Next::Frame { step.min(0.5) } else { step }) % TIME_LIMIT;
        let scale = self.monitor.scale;
        let frame = Frame { gfx: &cx.gfx, theme: &cx.theme, area: RectF { x: 0.0, y: 0.0, ..self.monitor.rect.to_dips(scale) }, scale, time: self.time, mouse: mouse_on(&self.monitor), audio, preview: false };
        let loading = self.source.is_loading();
        self.source.present(&frame, &self.window)?;
        self.next = self.source.next(&frame);
        // Glass follows a moving wallpaper slowly; blurred, that is enough.
        const SOON: Duration = Duration::from_millis(1500);
        let stale = match self.next {
            // It may be paused right after its first picture.
            _ if loading && !self.source.is_loading() => true,
            _ if !self.source.changed() => false,
            Next::Never => true,
            Next::After(d) if d > SOON => true,
            _ => self.backdrop_at.is_none_or(|at| cx.now >= at + SOON),
        };
        if stale { self.backdrop_at = Some(cx.now); self.refresh_backdrop(&frame)?; }
        Ok(())
    }
    fn refresh_backdrop(&mut self, f: &Frame) -> Result<()> {
        let r = self.monitor.rect;
        let small = f.gfx.create_target((r.w as u32).div_ceil(SHRINK), (r.h as u32).div_ceil(SHRINK))?;
        Painter::offscreen(f.gfx, f.theme, &small, f.scale / SHRINK as f32, (0, 0), |p| self.source.paint(f, p))?;
        f.gfx.backdrops.set(r, small);
        Ok(())
    }
}

fn mouse_on(m: &Monitor) -> Option<(f32, f32)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p).ok()?; }
    m.rect.contains(p.x, p.y).then(|| ((p.x - m.rect.x) as f32 / m.scale, (p.y - m.rect.y) as f32 / m.scale))
}

impl Component for WallpaperPart {
    fn name(&self) -> &'static str { "wallpaper" }

    fn apply(&mut self, cx: &mut Cx) -> Result<()> { self.build(cx) }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) {
        if self.theatre.on_message(cx, message) {
            self.shown = None;
            if let Err(e) = self.build(cx) { crate::log!("wallpaper: {e:#}"); }
        }
    }

    fn on_window(&mut self, cx: &mut Cx, window: WindowId, event: &WindowEvent) {
        if self.theatre.on_window(cx, window, event) { return; }
        if *event == WindowEvent::Destroyed && self.screens.iter().any(|s| s.window.id() == window) {
            self.screens.clear();
            self.retry = Some(cx.now + Duration::from_millis(700));
            cx.redraw();
        }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        match event {
            SystemEvent::ExplorerRestarted => { self.screens.clear(); if let Err(e) = self.build(cx) { crate::log!("wallpaper: {e:#}"); } cx.redraw(); }
            SystemEvent::ForegroundChanged => if let Some(d) = &self.desktop { for s in &self.screens { d.put_behind_icons(s.window.hwnd); } },
            _ => {}
        }
    }

    fn frame(&mut self, cx: &mut Cx) -> Wake {
        if let Some(at) = self.retry {
            if cx.now < at { return Wake::At(at); }
            if let Err(e) = self.build(cx) { crate::log!("wallpaper: {e:#}"); }
            if let Some(at) = self.retry { return Wake::At(at); }
        }
        let audio = self.ear.as_ref().map_or(0.0, |e| e.loudness());
        // A window can cover the desktop and still leave the strip around a
        // floating taskbar in view. A wallpaper that was paused before its first
        // picture would be black there.
        let age = self.born.map_or(GIVE_UP, |b| cx.now.duration_since(b));
        let settling = age < FIRST_LOOK;
        let mut wake = self.theatre.frame(cx, self.ear.as_ref(), settling);
        if settling { wake = wake.or(Wake::At(cx.now + FIRST_LOOK - age)); }
        let holding = self.theatre.is_holding();
        for screen in &mut self.screens {
            let first = screen.last.is_none();
            let hidden = (cx.hidden(screen.index) || cx.saving()) && !settling && !(screen.source.is_loading() && age < GIVE_UP);
            screen.source.set_visible(!hidden);
            if hidden && !first { continue; }
            // A brake is a `due` for something that wants every frame.
            let stale = screen.source.is_stale() && (screen.next != Next::Frame || screen.due.is_none());
            if first || stale || (screen.next == Next::Frame && screen.due.is_none()) || screen.due.is_some_and(|d| d <= cx.now + Duration::from_millis(1)) {
                let begin = Instant::now();
                if let Err(e) = screen.draw(cx, audio) { crate::log!("wallpaper: {e:#}"); cx.gfx.note_error(&e); }
                let cost = begin.elapsed();
                screen.due = match screen.next {
                    Next::After(d) => Some(cx.now + d),
                    // Without a graphics card the processor draws. Rather a lower
                    // frame rate than more than a quarter of one core.
                    Next::Frame if cx.gfx.software && cost > SOFTWARE_FRAME => Some(Instant::now() + cost * 3),
                    _ => None,
                };
                if first {
                    if let Some(d) = &self.desktop { d.put_behind_icons(screen.window.hwnd); }
                    screen.window.show();
                }
            }
            wake = wake.or(match (screen.next, screen.due) { (_, Some(at)) => Wake::At(at), (Next::Frame, None) => if holding { Wake::Smooth } else { Wake::Frame }, _ => Wake::Idle });
        }
        self.leaving.clear();
        wake
    }

    fn stop(&mut self, _cx: &mut Cx) {
        let shown = !self.screens.is_empty();
        self.screens.clear();
        self.leaving.clear();
        self.theatre = Theatre::default();
        self.ear = None;
        if let (true, Some(d)) = (shown, self.desktop.take()) { d.repaint_original(); }
    }
}
