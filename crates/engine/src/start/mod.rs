//! A Start menu of our own, for themes with `start.mode = "replacement"`.
//! The Windows one is never blocked: Ctrl+Esc always opens it.
mod button;
mod entries;
mod scene;
mod session;
mod view;
mod win_key;

use crate::apps::{announce::announce, comfort, installed::{self, InstalledApps}, launch, menu, message_window::MessageWindow, pins, recent::{self, Recent}, running, App, AppEvent, IconLoaded, Icons, Watcher};
use crate::dock::{items, PinRequest};
use crate::trust;
use crate::render::{curve::{back_out, ease_out, Tween}, image, Button, Command, Component, Cursor, Cx, Painter, RectF, RectI, SurfaceWindow, SystemEvent, ThemeCtx, Wake, WindowEvent, WindowId, WindowOptions, Z};
use anyhow::Result;
use button::StartButton;
use entries::{Entries, Run};
use scene::{Input, Layout, Scene, What, EDGE};
use session::Power;
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use view::Look;
pub use win_key::take_focus;
use win_key::WinKey;
use windows::Win32::Foundation::{LRESULT, POINT};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, WM_APP};
use winthemr_theme::{Action, LaunchItem, StartMenu};

const NAME: &str = "start";
const WM_WIN_KEY: u32 = WM_APP + 30;

struct Toggle;
struct RecentFiles(Vec<Recent>);
/// What a right-click menu can answer.
enum Choice { Open(usize), Admin(usize), Pin(usize), Unpin(usize), Dock(usize), Manage }

/// Exists only while a replacement Start is active.
struct Triggers { _key: WinKey, _keys: MessageWindow, button: Option<StartButton>, _watcher: Watcher }

/// Exists only while Start is on screen.
struct Open {
    window: SurfaceWindow,
    size: (f32, f32),
    scene: Scene,
    query: String,
    results: Option<Vec<usize>>,
    show_all: bool,
    selected: Option<usize>,
    keyboard: bool,
    scroll: Tween,
    power: bool,
    confirm: Option<Power>,
    /// 0 closed, 1 open.
    shown: Tween,
    closing: bool,
    /// A right-click menu has the focus, so losing it means nothing.
    in_menu: bool,
    before: isize,
    dirty: bool,
}

pub struct Start {
    triggers: Option<Triggers>,
    open: Option<Open>,
    theme: Rc<ThemeCtx>,
    layout: Layout,
    calm: bool,
    icons: RefCell<Icons>,
    apps: Vec<App>,
    recent: Vec<Recent>,
    pins: Vec<LaunchItem>,
    entries: Entries,
    user: String,
    picture: Option<ID2D1Bitmap1>,
    closed_at: Option<Instant>,
}

impl Default for Start {
    fn default() -> Self {
        Self { triggers: None, open: None, theme: Rc::default(), layout: Layout::Grid, calm: false, icons: RefCell::new(Icons::new(NAME)), apps: vec![], recent: vec![],
            pins: vec![], entries: Entries::default(), user: String::new(), picture: None, closed_at: None }
    }
}

impl Component for Start {
    fn name(&self) -> &'static str { NAME }

    fn apply(&mut self, cx: &mut Cx) -> Result<()> {
        if cx.theme.theme.start.mode != "replacement" {
            self.stop(cx);
            return Ok(());
        }
        self.theme = if comfort::high_contrast() { Rc::new(comfort::contrast_theme(&cx.theme)) } else { cx.theme.clone() };
        self.layout = Layout::parse(&self.theme.theme.start.layout);
        self.calm = !comfort::animations_on();
        self.icons.get_mut().attach(cx);
        self.user = session::user_name();
        self.picture = session::user_picture().and_then(|f| std::fs::read(f).ok()).and_then(|b| image::decode(&cx.gfx, &b, 96, 96).ok());
        if self.triggers.is_none() {
            self.triggers = Some(triggers(cx)?);
            installed::list_for(&cx.poster, NAME);
        }
        self.reload();
        if !self.apps.is_empty() { self.warm_up(cx); }
        // A change of screen or theme while open: start over.
        if self.open.take().is_some_and(|o| !o.closing) { self.show(cx)?; }
        Ok(())
    }

    fn on_window(&mut self, cx: &mut Cx, _: WindowId, event: &WindowEvent) {
        let Some(open) = &mut self.open else { return };
        if open.closing { return; }
        open.dirty = true;
        cx.redraw();
        match *event {
            WindowEvent::MouseMove { x, y } => {
                let hit = open.scene.hit(x, y);
                open.window.set_cursor(if hit.is_some() { Cursor::Hand } else { Cursor::Arrow });
                // While typing, the best match stays chosen until the mouse picks another.
                if hit.is_some() || (open.results.is_none() && !open.keyboard) { self.select(hit, false); }
            }
            WindowEvent::MouseUp { button, x, y } => match (open.scene.hit(x, y), button) {
                (Some(i), Button::Left) => self.press(cx, i),
                (Some(i), Button::Right) => self.show_menu(cx, i, (x, y)),
                (None, Button::Left) => {
                    if open.power || open.confirm.is_some() { (open.power, open.confirm) = (false, None); self.relayout(); }
                    else if self.outside(x, y) { self.close(cx, true); }
                }
                _ => {}
            },
            WindowEvent::Wheel { delta, .. } => {
                let to = match open.scene.page { Some(width) => (open_page(open) as f32 - delta.signum()) * width, None => open.scroll.to - delta * 140.0 };
                self.scroll_to(cx, to);
            }
            WindowEvent::KeyDown { key } => self.key(cx, key),
            WindowEvent::Char(c) => self.typed(c),
            WindowEvent::Focus(false) if !open.in_menu => self.close(cx, false),
            WindowEvent::Destroyed => self.open = None,
            _ => {}
        }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        let Some(triggers) = &mut self.triggers else { return };
        match event {
            SystemEvent::DisplaysChanged | SystemEvent::ExplorerRestarted => if let Some(b) = &triggers.button { b.follow(); },
            SystemEvent::ForegroundChanged => if let Some(b) = &triggers.button { b.raise(); },
            SystemEvent::ColorsChanged => { let _ = self.apply(cx); }
            SystemEvent::Locked(true) => self.open = None,
            _ => {}
        }
    }

    fn on_command(&mut self, cx: &mut Cx, command: &Command) {
        if matches!(command, Command::ToggleStart) { self.toggle(cx); }
    }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) {
        if self.triggers.is_none() { return; }
        let message = match message.downcast::<IconLoaded>() {
            Ok(icon) => {
                self.icons.get_mut().loaded(*icon);
                if let Some(o) = &mut self.open { o.dirty = true; cx.redraw(); }
                return;
            }
            Err(m) => m,
        };
        let message = match message.downcast::<Toggle>() { Ok(_) => return self.toggle(cx), Err(m) => m };
        let message = match message.downcast::<menu::Picked<Choice>>() { Ok(choice) => return self.chosen(cx, choice.0), Err(m) => m };
        let message = match message.downcast::<AppEvent>() {
            Ok(event) => {
                match *event {
                    AppEvent::AppsChanged => installed::list_for(&cx.poster, NAME),
                    AppEvent::Opened(_) | AppEvent::Closed(_) => if let Some(Triggers { button: Some(b), .. }) = &self.triggers { b.follow(); },
                    _ => {}
                }
                return;
            }
            Err(m) => m,
        };
        match message.downcast::<InstalledApps>() {
            Ok(apps) => {
                if apps.0 == self.apps { return; }
                if !self.apps.is_empty() { self.icons.get_mut().clear(); }
                self.apps = apps.0;
                self.reload();
                self.warm_up(cx);
            }
            Err(message) => match message.downcast::<RecentFiles>() { Ok(files) => self.recent = files.0, Err(_) => return },
        }
        self.reload();
        self.search_again();
        cx.redraw();
    }

    fn frame(&mut self, cx: &mut Cx) -> Wake {
        self.draw(cx)
    }

    fn stop(&mut self, _cx: &mut Cx) { *self = Self::default(); }

    fn preview(&mut self, p: &Painter, size: RectF) {
        let menu = &p.theme.theme.start;
        if menu.mode != "replacement" { return; }
        let layout = Layout::parse(&menu.layout);
        let names = ["Browser", "Files", "Music", "Photos", "Mail", "Notes", "Camera", "Map", "Games", "Settings", "Clock", "Paint"];
        let samples: Vec<LaunchItem> = names.iter().map(|n| LaunchItem { name: (*n).into(), icon: Some(format!("builtin:icon/{}", n.to_lowercase())), action: Action::None }).collect();
        let pins = if menu.pinned.is_empty() { &samples } else { &menu.pinned };
        let entries = Entries::new(pins, pins, &[], &[], items::pack_of(&p.theme.theme));
        let (w, h) = window_size(layout, menu, (size.w, size.h - 48.0));
        let scene = scene::build(&Input { layout, menu, entries: &entries, results: None, show_all: false, scroll: 0.0, power_open: false, confirm: None }, w, h);
        let look = Look { menu, entries: &entries, query: "", show_all: false, selected: None, keyboard: false, page: 0, user: "You", picture: None };
        let (x, y) = (size.x + (size.w - w) / 2.0, size.y + if layout.covers_screen() || layout == Layout::Radial { (size.h - h) / 2.0 } else { size.h - 48.0 - h });
        let mut icons = Icons::new("none");
        p.with_offset(x, y, |p| view::paint(p, &scene, &look, &mut icons));
    }
}

fn triggers(cx: &Cx) -> Result<Triggers> {
    let poster = cx.poster.clone();
    let keys = MessageWindow::new(move |_, msg, _, _| (msg == WM_WIN_KEY).then(|| { poster.to(NAME, Toggle); LRESULT(0) }))?;
    let (clicks, events) = (cx.poster.clone(), cx.poster.clone());
    Ok(Triggers {
        _key: WinKey::new(keys.0, WM_WIN_KEY),
        _keys: keys,
        button: StartButton::new(move || clicks.to(NAME, Toggle)).inspect_err(|e| crate::log!("start button: {e}")).ok(),
        _watcher: Watcher::new(move |event| events.to(NAME, event))?,
    })
}

/// Window size in DIPs, including room for the shadow.
fn window_size(layout: Layout, menu: &StartMenu, screen: (f32, f32)) -> (f32, f32) {
    let (w, h) = (menu.width.clamp(320.0, 1600.0) + 2.0 * EDGE, menu.height.clamp(320.0, 1200.0) + 2.0 * EDGE);
    match layout {
        Layout::Launchpad => screen,
        Layout::Spotlight => (w.min(screen.0), 480.0_f32.min(screen.1)),
        Layout::Radial => { let d = (menu.icon_size * 12.5 + 80.0).clamp(420.0, 760.0).min(screen.0).min(screen.1); (d, d) }
        _ => (w.min(screen.0), h.min(screen.1)),
    }
}

fn open_page(open: &Open) -> usize { open.scene.page.map_or(0, |w| (open.scroll.to / w).round() as usize) }

impl Start {
    fn reload(&mut self) {
        let theme = &self.theme.theme;
        self.pins = pins::load(NAME, &theme.meta.id, &theme.start.pinned)
            .unwrap_or_else(|| if theme.start.pinned.is_empty() { entries::default_pins(&self.apps) } else { theme.start.pinned.clone() });
        self.entries = Entries::new(&self.pins, &theme.start.pinned, &self.apps, &self.recent, items::pack_of(theme));
    }

    /// Loads the pinned icons early, so the first opening is complete at once.
    fn warm_up(&mut self, cx: &Cx) {
        let wanted = self.theme.theme.start.icon_size;
        let size = match self.layout { Layout::Launchpad => wanted * 1.6, Layout::List => 26.0, _ => wanted };
        for entry in &self.entries.list[self.entries.pinned.clone()] {
            if let items::Art::Shell(target) = &entry.art { self.icons.get_mut().get(target, size * cx.monitors[0].scale); }
        }
    }

    // -------------------------------------------------------- open and close

    fn toggle(&mut self, cx: &mut Cx) {
        win_key::answered();
        match &self.open {
            Some(o) if !o.closing => self.close(cx, true),
            // Clicking the Start button first takes the focus away, which has
            // just closed the menu: the same click must not open it again.
            _ if self.closed_at.is_some_and(|t| t.elapsed() < Duration::from_millis(250)) => {}
            // Ctrl+Esc opened the Windows menu: the same key closes it, as always.
            _ if running::stock_start_is_open() => { crate::log!("start: closing the Windows one"); win_key::press_escape() }
            _ => if let Err(e) = self.show(cx) { crate::log!("start: {e:#}"); },
        }
    }

    fn show(&mut self, cx: &mut Cx) -> Result<()> {
        let menu = &self.theme.theme.start;
        let mut cursor = POINT::default();
        unsafe { let _ = GetCursorPos(&mut cursor); }
        let monitor = cx.monitor_at(cursor.x, cursor.y).clone();
        let (area, k) = (if self.layout.covers_screen() { monitor.rect } else { monitor.work }, monitor.scale);
        let size = window_size(self.layout, menu, (area.w as f32 / k, area.h as f32 / k));
        let (w, h) = ((size.0 * k).round() as i32, (size.1 * k).round() as i32);
        let (x, y) = self.position(area, k, (w, h), (cursor.x, cursor.y));
        let before = running::foreground();
        let window = cx.create_window(&WindowOptions { name: "WinThemr Start", rect: RectI::new(x, y, w, h), z: Z::Top, focusable: true, ..Default::default() })?;
        let poster = cx.poster.clone();
        std::thread::spawn(move || poster.to(NAME, RecentFiles(recent::list(6))));
        let ms = if self.calm || menu.animation == "none" { 0 } else if menu.animation == "zoom" { 260 } else { 200 };
        let size = (w as f32 / k, h as f32 / k);
        self.open = Some(Open { window, size, scene: Scene::default(), query: String::new(), results: None, show_all: false, selected: None, keyboard: false,
            scroll: Tween::new(0.0, 0.0, cx.now, Duration::ZERO, ease_out), power: false, confirm: None,
            shown: Tween::new(0.0, 1.0, cx.now, Duration::from_millis(ms), ease_out), closing: false, in_menu: false, before, dirty: true });
        self.relayout();
        // Painted before it shows, so it never flashes empty.
        self.draw(cx);
        cx.gfx.flush();
        crate::rules::announce("startOpen", None);
        if let Some(o) = &self.open {
            o.window.show();
            take_focus(o.window.hwnd);
            announce(o.window.hwnd, "Start. Type to search.");
        }
        cx.redraw();
        Ok(())
    }

    /// Top left corner in pixels. Panels sit where people look for Start.
    fn position(&self, area: RectI, k: f32, (w, h): (i32, i32), cursor: (i32, i32)) -> (i32, i32) {
        let middle = (area.x + (area.w - w) / 2, area.y + (area.h - h) / 2);
        // The panel's shadow may leave the work area; the gap is 12 DIPs.
        let out = ((EDGE - 12.0) * k) as i32;
        match self.layout {
            Layout::Launchpad => (area.x, area.y),
            Layout::Spotlight => (middle.0, area.y + area.h / 6),
            Layout::Radial => (cursor.0.clamp(area.x + w / 2, (area.right() - w / 2).max(area.x + w / 2)) - w / 2, cursor.1.clamp(area.y + h / 2, (area.bottom() - h / 2).max(area.y + h / 2)) - h / 2),
            _ => {
                let theme = &self.theme.theme;
                let button = self.triggers.as_ref().and_then(|t| t.button.as_ref()).and_then(StartButton::place);
                let at_left = match button {
                    Some(r) => (r.left - area.x) < area.w / 5,
                    None => theme.taskbar.alignment.as_deref() == Some("left"),
                };
                let edge = if theme.dock.enabled && theme.dock.replace_taskbar { theme.dock.edge.as_str() } else { "bottom" };
                let x = if at_left { area.x - out } else { middle.0 };
                match edge {
                    "top" => (x, area.y - out),
                    "left" => (area.x - out, middle.1),
                    "right" => (area.right() - w + out, middle.1),
                    _ => (x, area.bottom() - h + out),
                }
            }
        }
    }

    /// `give_back`: focus returns to where it was, unless something new opened.
    fn close(&mut self, cx: &mut Cx, give_back: bool) {
        let ms = if self.calm || self.theme.theme.start.animation == "none" { 0 } else { 110 };
        let Some(open) = &mut self.open else { return };
        if open.closing { return; }
        open.closing = true;
        crate::rules::announce("startClose", None);
        self.closed_at = if give_back { None } else { Some(Instant::now()) };
        open.shown = Tween::new(open.shown.value(cx.now), 0.0, cx.now, Duration::from_millis(ms), ease_out);
        if give_back { running::focus(open.before); }
        cx.redraw();
    }

    // -------------------------------------------------------------- contents

    fn relayout(&mut self) {
        let Some(open) = &mut self.open else { return };
        let input = Input { layout: self.layout, menu: &self.theme.theme.start, entries: &self.entries, results: open.results.as_deref(), show_all: open.show_all,
            scroll: open.scroll.value(Instant::now()), power_open: open.power, confirm: open.confirm };
        let chosen = open.selected.and_then(|i| open.scene.nodes.get(i)).map(|n| n.what.clone());
        open.scene = scene::build(&input, open.size.0, open.size.1);
        open.selected = chosen.and_then(|c| open.scene.nodes.iter().position(|n| n.what == c && n.can_focus()));
        open.dirty = true;
    }

    fn search_again(&mut self) {
        let Some(open) = &mut self.open else { return };
        open.results = (!open.query.trim().is_empty()).then(|| self.entries.search(&open.query, self.layout.results()));
        open.scroll = Tween::new(0.0, 0.0, Instant::now(), Duration::ZERO, ease_out);
        let searching = open.results.is_some();
        open.selected = None;
        self.relayout();
        // Enter opens the best match straight away.
        let first = self.open.as_ref().filter(|_| searching).and_then(|o| o.scene.first());
        self.select(first, false);
    }

    fn select(&mut self, node: Option<usize>, keyboard: bool) {
        let Some(open) = &mut self.open else { return };
        open.keyboard = keyboard;
        if open.selected == node { return; }
        open.selected = node;
        open.dirty = true;
        let Some(what) = node.and_then(|i| open.scene.nodes.get(i)).map(|n| &n.what) else { return };
        let text = match what {
            What::Entry(i) => { let e = &self.entries.list[*i]; if e.kind == "App" { e.name.clone() } else { format!("{}, {}", e.name, e.kind) } }
            What::Power(p) => p.label().into(),
            What::Confirm(p) => format!("Yes, {}", p.label().to_lowercase()),
            What::Cancel => "Cancel".into(),
            What::PowerButton => "Power".into(),
            What::User => format!("{}, account settings", self.user),
            What::ToggleAll => if open.show_all { "Back to pinned".into() } else { "All apps".into() },
            _ => return,
        };
        announce(open.window.hwnd, &text);
    }

    fn scroll_to(&mut self, cx: &mut Cx, to: f32) {
        let calm = self.calm;
        let Some(open) = &mut self.open else { return };
        let to = to.clamp(0.0, open.scene.max_scroll);
        if to != open.scroll.to {
            let ms = if calm { 0 } else if open.scene.page.is_some() { 320 } else { 160 };
            open.scroll = Tween::new(open.scroll.value(cx.now), to, cx.now, Duration::from_millis(ms), ease_out);
        }
        open.dirty = true;
        cx.redraw();
    }

    // ----------------------------------------------------------------- input

    fn typed(&mut self, c: char) {
        let Some(open) = &mut self.open else { return };
        if open.confirm.is_some() { return; }
        match c {
            '\u{8}' => { open.query.pop(); }
            '\u{7f}' => { let keep = open.query.trim_end().rfind(' ').map_or(0, |i| i + 1); open.query.truncate(keep); }
            // Space on a chosen button presses it; anywhere else it is text.
            c if c.is_control() || (c == ' ' && open.query.is_empty()) => return,
            c => if open.query.chars().count() < 80 { open.query.push(c); },
        }
        open.power = false;
        self.search_again();
    }

    fn key(&mut self, cx: &mut Cx, key: u16) {
        const LEFT: u16 = 0x25;
        const UP: u16 = 0x26;
        const RIGHT: u16 = 0x27;
        const DOWN: u16 = 0x28;
        let Some(open) = &mut self.open else { return };
        let shift = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x10) } < 0;
        match key {
            0x1B => {
                if open.confirm.is_some() || open.power { (open.confirm, open.power) = (None, false); self.relayout(); }
                else if !open.query.is_empty() { open.query.clear(); self.search_again(); }
                else if open.show_all { open.show_all = false; self.search_again(); }
                else { self.close(cx, true); }
            }
            0x0D => if let Some(i) = open.selected.or_else(|| open.scene.first().filter(|_| open.results.is_some())) { self.press(cx, i); },
            0x20 if open.query.is_empty() => if let Some(i) = open.selected.filter(|_| open.keyboard) { self.press(cx, i); },
            LEFT | UP | RIGHT | DOWN => {
                let (dx, dy) = match key { LEFT => (-1.0, 0.0), RIGHT => (1.0, 0.0), UP => (0.0, -1.0), _ => (0.0, 1.0) };
                let to = match open.selected { Some(at) => open.scene.step(at, dx, dy).or(Some(at)), None => open.scene.first() };
                self.choose(cx, to);
            }
            0x09 => { let to = open.scene.next(open.selected, shift); self.choose(cx, to); }
            0x21 | 0x22 => {
                let by = open.scene.page.unwrap_or(open.scene.clip.h * 0.9);
                let to = open.scroll.to + if key == 0x21 { -by } else { by };
                self.scroll_to(cx, to);
            }
            0x5D | 0x79 => if let Some(i) = open.selected { let r = open.scene.nodes[i].rect; self.show_menu(cx, i, r.center()); },
            _ => {}
        }
    }

    fn choose(&mut self, cx: &mut Cx, node: Option<usize>) {
        self.select(node, true);
        let Some((open, node)) = self.open.as_ref().zip(node) else { return };
        // Relative to where the scene was laid out, not to where it scrolls to.
        let to = open.scene.reveal(node, open.scroll.value(cx.now));
        self.scroll_to(cx, to);
    }

    fn outside(&self, x: f32, y: f32) -> bool {
        self.open.as_ref().is_some_and(|o| match o.scene.panel { Some(p) => !p.contains(x, y), None => true })
    }

    fn press(&mut self, cx: &mut Cx, node: usize) {
        let Some(open) = &mut self.open else { return };
        let Some(what) = open.scene.nodes.get(node).map(|n| n.what.clone()) else { return };
        match what {
            What::Entry(i) => self.run(cx, i),
            What::PowerButton => { open.power = !open.power; self.relayout(); }
            What::Power(p) | What::Confirm(p) => self.power(cx, p, matches!(what, What::Confirm(_))),
            What::Cancel => { (open.confirm, open.power) = (None, false); self.relayout(); }
            What::ToggleAll => { open.show_all = !open.show_all; open.query.clear(); self.search_again(); }
            What::Page(page) => { let to = page as f32 * open.scene.page.unwrap_or(0.0); self.scroll_to(cx, to); }
            What::User => { launch::open("ms-settings:yourinfo"); self.close(cx, false); }
            _ => {}
        }
    }

    fn run(&mut self, cx: &mut Cx, entry: usize) {
        let Some(entry) = self.entries.list.get(entry) else { return };
        match entry.run.clone() {
            Run::Power(p) => return self.power(cx, p, false),
            Run::Action { action, from_theme } => { let trusted = self.theme.trusted || !from_theme; cx.send(Command::Run { action, trusted }); }
        }
        self.close(cx, false);
    }

    fn power(&mut self, cx: &mut Cx, power: Power, confirmed: bool) {
        if power.needs_confirm() && !confirmed {
            if let Some(o) = &mut self.open { (o.confirm, o.power) = (Some(power), false); }
            self.relayout();
            let first = self.open.as_ref().and_then(|o| o.scene.first());
            return self.select(first, true);
        }
        if let Err(e) = power.run() { crate::log!("{}: {e}", power.label()); }
        self.close(cx, true);
    }

    fn show_menu(&mut self, cx: &mut Cx, node: usize, at: (f32, f32)) {
        use menu::Row;
        let Some(open) = &self.open else { return };
        let Some(What::Entry(i)) = open.scene.nodes.get(node).map(|n| n.what.clone()) else { return };
        let entry = &self.entries.list[i];
        let Run::Action { action, from_theme } = &entry.run else { return };
        // Until the person said yes to a target of a shared theme, it gets no
        // administrator rights and no place in the dock, which never asks.
        let known = matches!(action, Action::Open { target } if trust::may_open(self.theme.trusted || !from_theme, target));
        let mut rows = vec![Row::Title(entry.name.clone()), Row::item("Open", Choice::Open(i))];
        if entry.kind == "App" {
            let app = self.app_of(action);
            if known && app.is_some_and(|a| a.exe.is_some()) { rows.push(Row::item("Run as administrator", Choice::Admin(i))); }
            rows.push(Row::Line);
            match self.pins.iter().position(|p| p.action == *action) {
                Some(pin) => rows.push(Row::item("Remove from Start", Choice::Unpin(pin))),
                None => rows.push(Row::item("Keep in Start", Choice::Pin(i))),
            }
            if known && self.theme.theme.dock.enabled { rows.push(Row::item("Keep in dock", Choice::Dock(i))); }
            rows.extend([Row::Line, Row::item("Uninstall or change", Choice::Manage)]);
        }
        let (k, origin) = (open.window.scale(), open.window.rect());
        menu::show(&cx.poster, NAME, (origin.x + (at.0 * k) as i32, origin.y + (at.1 * k) as i32), false, rows);
        if let Some(open) = &mut self.open { open.in_menu = true; }
    }

    fn app_of(&self, action: &Action) -> Option<&App> {
        match action { Action::Open { target } => installed::find(&self.apps, target), _ => None }
    }

    fn pin_of(&self, entry: usize) -> Option<LaunchItem> {
        let entry = self.entries.list.get(entry)?;
        let Run::Action { action, .. } = &entry.run else { return None };
        Some(self.app_of(action).map(items::pin_for).unwrap_or(LaunchItem { name: entry.name.clone(), icon: None, action: action.clone() }))
    }

    fn chosen(&mut self, cx: &mut Cx, choice: Option<Choice>) {
        if let Some(open) = &mut self.open {
            open.in_menu = false;
            take_focus(open.window.hwnd);
        }
        match choice {
            Some(Choice::Open(i)) => self.run(cx, i),
            Some(Choice::Admin(i)) => {
                if let Some(LaunchItem { action: Action::Open { target }, .. }) = self.pin_of(i) { launch::open_as_admin(&target); }
                self.close(cx, false);
            }
            Some(Choice::Pin(i)) => if let Some(pin) = self.pin_of(i) { self.pins.push(pin); self.save_pins(cx); },
            Some(Choice::Unpin(i)) => if i < self.pins.len() { self.pins.remove(i); self.save_pins(cx); },
            Some(Choice::Dock(i)) => if let Some(pin) = self.pin_of(i) { cx.poster.to("dock", PinRequest(pin)); },
            Some(Choice::Manage) => { launch::open("ms-settings:appsfeatures"); self.close(cx, false); }
            None => {}
        }
    }

    fn save_pins(&mut self, cx: &mut Cx) {
        let theme = &self.theme.theme;
        pins::save(NAME, &theme.meta.id, &theme.start.pinned, &self.pins);
        self.reload();
        self.search_again();
        cx.redraw();
    }

    // --------------------------------------------------------------- drawing

    fn draw(&mut self, cx: &mut Cx) -> Wake {
        let now = cx.now;
        let Some(open) = &mut self.open else { return Wake::Idle };
        if open.closing && open.shown.done(now) {
            // Frees the window's memory; the icons stay for next time.
            self.open = None;
            return Wake::Idle;
        }
        let scrolling = !open.scroll.done(now);
        if open.dirty || scrolling { self.relayout(); }
        let Some(open) = &mut self.open else { return Wake::Idle };
        if std::mem::take(&mut open.dirty) || scrolling {
            let look = Look { menu: &self.theme.theme.start, entries: &self.entries, query: &open.query, show_all: open.show_all, selected: open.selected, keyboard: open.keyboard,
                page: open_page(open), user: &self.user, picture: self.picture.as_ref() };
            let scene = &open.scene;
            let icons = &mut *self.icons.borrow_mut();
            if let Err(e) = open.window.paint(&self.theme, None, |p| view::paint(p, scene, &look, icons)) { crate::log!("start: {e:#}"); }
        }
        // Opening and closing only move the finished picture, which is free.
        let t = open.shown.value(now);
        let menu = &self.theme.theme.start;
        open.window.set_opacity(t);
        match menu.animation.as_str() {
            "slide" => {
                let by = (1.0 - t) * 36.0;
                let up = self.theme.theme.dock.replace_taskbar && self.theme.theme.dock.edge == "top";
                open.window.set_offset(0.0, if up { -by } else { by });
            }
            "zoom" => {
                let k = if open.closing { 0.92 + 0.08 * t } else { 0.86 + 0.14 * back_out(t) };
                let (r, off) = (open.window.rect(), (1.0 - k) / 2.0);
                open.window.set_placement(r.w as f32 * off, r.h as f32 * off, k, k);
            }
            _ => {}
        }
        if scrolling || !open.shown.done(now) || open.closing { Wake::Smooth } else { Wake::Idle }
    }
}
