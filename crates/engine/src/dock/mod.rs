//! The dock: pinned and running apps on any edge of the screen.
mod appbar;
mod draw;
mod drop;
pub mod items;
mod keyboard;
mod layout;
mod pointer;
pub mod taskbar;
pub mod view;

use crate::apps::{comfort, installed::{self, InstalledApps}, launch, menu, pins, running, App, AppEvent, IconLoaded, Icons, Watcher, Window};
use crate::{dwm, trust};
use crate::render::{curve::{ease_out, Tween}, Button, Command, Component, Cx, Cursor, Painter, RectF, RectI, SurfaceWindow, SystemEvent, ThemeCtx, Wake, WindowEvent, WindowId, WindowOptions, Z};
use anyhow::Result;
use appbar::{AppBar, AppBarEvent};
use drop::{DropMessage, DropZone};
use items::Item;
use layout::{Row, Slot};
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};
use taskbar::HiddenTaskbar;
use view::{Cell, Geometry, Scene, SEPARATOR};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};
use winthemr_theme::{Action, Fill, LaunchItem};

const NAME: &str = "dock";
/// Moving less than this is a click, not a drag.
const DRAG_START: f32 = 6.0;
const HIDE_DELAY: Duration = Duration::from_millis(600);
const BOUNCE: f32 = 0.55;
const PULSE_SECONDS: f32 = 6.0;
const LOOK_AGAIN: Duration = Duration::from_millis(1600);

/// What a right-click menu can answer. Items go by key: the list can change
/// while the menu is open.
enum Choice { Open(String), Admin(String), Focus(isize), Close(Vec<isize>), Pin(String), Unpin(String) }

/// Another part, such as Start, asks to keep something in the dock.
pub struct PinRequest(pub LaunchItem);

struct Drag { index: usize, along: f32, across: f32, changed: bool }

/// An icon on its way to its place.
struct Motion { offset: f32, grow: f32 }

pub struct Dock {
    // Order matters when dropped: the zone and bar before the window.
    drop_zone: Option<DropZone>,
    bar: Option<AppBar>,
    window: Option<SurfaceWindow>,
    watcher: Option<Watcher>,
    taskbar: Option<HiddenTaskbar>,
    /// The taskbar was given back; when to check that it stayed.
    settle_at: Option<Instant>,
    theme: Rc<ThemeCtx>,
    icons: RefCell<Icons>,
    apps: Vec<App>,
    windows: Vec<Window>,
    pins: Vec<LaunchItem>,
    items: Vec<Item>,
    geometry: Geometry,
    /// Animations are switched off in Windows.
    calm: bool,
    /// Along and across; kept after leaving so the icons shrink in place.
    pointer: (f32, f32),
    inside: bool,
    strength: Tween,
    hidden: Tween,
    hide_at: Option<Instant>,
    label: Option<(usize, Tween)>,
    press: Option<(usize, f32, f32)>,
    drag: Option<Drag>,
    /// What a click opened last: a double click must not open it twice.
    opened: Option<(String, Instant)>,
    drop_mark: Option<f32>,
    motions: HashMap<String, Motion>,
    panel: f32,
    bounces: HashMap<String, Instant>,
    /// Windows that want attention, and since when.
    flashing: HashMap<isize, Instant>,
    front: isize,
    full_screen: bool,
    /// Keyboard mode: the chosen item and who to give focus back to.
    keys: Option<(usize, isize)>,
    region: RectI,
    last_frame: Instant,
    backdrop: u64,
    looks: u8,
    look_at: Option<Instant>,
}

impl Default for Dock {
    fn default() -> Self {
        let now = Instant::now();
        let still = |at: f32| Tween::new(at, at, now, Duration::ZERO, ease_out);
        Self { drop_zone: None, bar: None, window: None, watcher: None, taskbar: None, settle_at: None, theme: Rc::default(), icons: RefCell::new(Icons::new(NAME)), apps: vec![], windows: vec![],
            pins: vec![], items: vec![], geometry: Geometry::default(), calm: false, pointer: (0.0, 0.0), inside: false, strength: still(0.0), hidden: still(0.0),
            hide_at: None, label: None, press: None, drag: None, opened: None, drop_mark: None, motions: HashMap::new(), panel: 0.0, bounces: HashMap::new(),
            flashing: HashMap::new(), front: 0, full_screen: false, keys: None, region: RectI::default(), last_frame: now, backdrop: 0, looks: 0, look_at: None }
    }
}

impl Component for Dock {
    fn name(&self) -> &'static str { NAME }

    fn start(&mut self, cx: &mut Cx) -> Result<()> {
        // Still hidden from a last time that ended badly?
        let dock = &cx.theme.theme.dock;
        if !(dock.enabled && dock.replace_taskbar) { self.settle(cx); }
        Ok(())
    }

    fn apply(&mut self, cx: &mut Cx) -> Result<()> {
        if !cx.theme.theme.dock.enabled {
            self.stop(cx);
            self.settle(cx);
            return Ok(());
        }
        self.theme = if comfort::high_contrast() { Rc::new(comfort::contrast_theme(&cx.theme)) } else { cx.theme.clone() };
        self.calm = !comfort::animations_on();
        self.icons.get_mut().attach(cx);
        match (cx.theme.theme.dock.replace_taskbar, self.taskbar.is_some()) {
            (true, false) => { self.settle_at = None; self.taskbar = Some(HiddenTaskbar::new()); }
            (false, true) => { self.taskbar = None; self.settle(cx); }
            _ => {}
        }
        if self.watcher.is_none() {
            let poster = cx.poster.clone();
            self.watcher = Some(Watcher::new(move |event| poster.to(NAME, event))?);
            self.windows = running::list();
            // Front to back; the ones at the back were usually opened first.
            self.windows.reverse();
            self.front = running::foreground();
            installed::list_for(&cx.poster, NAME);
        }
        if self.window.is_none() {
            let window = cx.create_window(&WindowOptions { name: "WinThemr Dock", z: Z::Top, ..Default::default() })?;
            self.drop_zone = DropZone::new(window.hwnd, &cx.poster);
            self.window = Some(window);
        }
        self.load_pins();
        self.rebuild();
        self.place(cx)?;
        if let Some(w) = &self.window { if !self.full_screen { w.show(); } }
        Ok(())
    }

    fn on_window(&mut self, cx: &mut Cx, _: WindowId, event: &WindowEvent) {
        match *event {
            WindowEvent::MouseMove { x, y } => self.pointer_at(cx, x, y),
            WindowEvent::MouseLeave => if self.drag.is_none() { self.leave(cx) },
            WindowEvent::MouseDown { x, y, .. } => {
                self.pointer_at(cx, x, y);
                self.press = self.hovered().map(|i| (i, x, y));
            }
            WindowEvent::MouseUp { button, x, y } => {
                let press = self.press.take();
                if self.drag.is_some() { self.finish_drag(cx); return; }
                self.pointer_at(cx, x, y);
                if let Some(i) = self.hovered().filter(|i| press.is_some_and(|p| p.0 == *i)) {
                    crate::rules::announce("dockClick", None);
                    match button {
                        Button::Left if unsafe { GetKeyState(VK_SHIFT.0 as i32) } >= 0 => self.activate(cx, i),
                        Button::Right => self.show_menu(cx, i),
                        _ => self.open(cx, i),
                    }
                }
            }
            WindowEvent::CaptureLost => { self.press = None; if self.drag.take().is_some() { self.load_pins(); self.rebuild(); cx.redraw(); } }
            WindowEvent::KeyDown { key } => self.key(cx, key),
            WindowEvent::Focus(false) => self.leave_keyboard(cx, false),
            WindowEvent::Destroyed => { self.drop_zone = None; self.window = None; let _ = self.apply(cx); }
            _ => {}
        }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        if *event == SystemEvent::ExplorerRestarted && self.taskbar.is_none() { self.settle(cx); }
        if self.window.is_none() { return; }
        match event {
            SystemEvent::ExplorerRestarted => {
                if let Some(t) = &mut self.taskbar { t.hide(); }
                self.bar = None;
                self.refresh_place(cx);
            }
            SystemEvent::ForegroundChanged => {
                if let Some(t) = &self.taskbar { t.keep_hidden(); }
                self.check_full_screen(cx);
            }
            SystemEvent::ColorsChanged => { let _ = self.apply(cx); cx.redraw(); }
            _ => {}
        }
    }

    fn on_command(&mut self, cx: &mut Cx, command: &Command) {
        // Any hotkey can hand the keyboard to the dock.
        if let Command::Run { action: Action::System { command }, .. } = command {
            if command == NAME && self.window.is_some() { self.enter_keyboard(cx); }
        }
    }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) {
        if self.window.is_none() { return; }
        let message = match message.downcast::<AppEvent>() { Ok(e) => return self.app_event(cx, *e), Err(m) => m };
        let message = match message.downcast::<IconLoaded>() { Ok(i) => { self.icons.get_mut().loaded(*i); cx.redraw(); return; } Err(m) => m };
        let message = match message.downcast::<AppBarEvent>() { Ok(e) => return self.bar_event(cx, *e), Err(m) => m };
        let message = match message.downcast::<DropMessage>() { Ok(d) => return self.dropped(cx, *d), Err(m) => m };
        let message = match message.downcast::<menu::Picked<Choice>>() { Ok(c) => return if let Some(c) = c.0 { self.chosen(cx, c) }, Err(m) => m };
        let message = match message.downcast::<PinRequest>() { Ok(pin) => return self.pin(cx, self.pins.len(), pin.0), Err(m) => m };
        if let Ok(apps) = message.downcast::<InstalledApps>() {
            if apps.0 == self.apps { return; }
            if !self.apps.is_empty() { self.icons.get_mut().clear(); }
            self.apps = apps.0;
            self.load_pins();
            self.changed(cx);
        }
    }

    fn frame(&mut self, cx: &mut Cx) -> Wake {
        let mut wake = Wake::Idle;
        if let Some(at) = self.settle_at {
            let done = cx.now >= at && taskbar::restore_leftover();
            self.settle_at = (!done).then(|| if cx.now >= at { cx.now + taskbar::SETTLE } else { at });
            wake = self.settle_at.map_or(Wake::Idle, Wake::At);
        }
        if self.window.is_none() || self.full_screen { return wake; }
        self.draw(cx).or(wake)
    }

    fn stop(&mut self, _cx: &mut Cx) {
        *self = Self::default();
    }

    fn preview(&mut self, p: &Painter, size: RectF) {
        let theme = p.theme;
        let dock = &theme.theme.dock;
        if !dock.enabled { return; }
        let items: Vec<Item> = items::build(&dock.items, &[], &[], false, items::pack_of(&theme.theme)).into_iter().take(8).collect();
        let items = if items.is_empty() { items::build(&preview_pins(), &[], &[], false, items::pack_of(&theme.theme)) } else { items };
        let sizes = |icon: f32| vec![icon; items.len()];
        let vertical = view::Edge::parse(&dock.edge).is_vertical();
        let g = Geometry::new(dock, if vertical { size.h } else { size.w }, true, |icon, spacing, _| {
            let l = layout::length(&Row { sizes: &sizes(icon), spacing, magnify: 1.0 }.rest());
            (l, l)
        });
        let slots = Row { sizes: &sizes(g.icon), spacing: g.spacing, magnify: 1.0 }.rest();
        let length = layout::length(&slots);
        let x0 = (g.length - length) / 2.0;
        let place = g.place(RectI::new(size.x as i32, size.y as i32, size.w as i32, size.h as i32), 1.0);
        let cells = items.iter().zip(&slots).map(|(item, s)| Cell { slot: Slot { start: s.start + x0, ..*s }, item: Some(item), grow: 1.0, lift: 0.0, flash: 0.0, active: false, dragged: false }).collect();
        let scene = Scene { cells, panel: (x0 - g.padding, length + 2.0 * g.padding), label: None, mark: None, ghost: None };
        // No shell icons here: previews must look the same on every PC.
        let mut icons = Icons::new("none");
        p.with_offset(place.x as f32, place.y as f32, |p| view::paint(p, &g, dock, &scene, &mut icons));
    }
}

fn preview_pins() -> Vec<LaunchItem> {
    ["startMenu", "search", "settings", "studio", "lock"].into_iter()
        .map(|c| LaunchItem { action: Action::System { command: c.into() }, ..Default::default() }).collect()
}

impl Dock {
    /// Puts the Windows taskbar back and keeps looking until it really is.
    fn settle(&mut self, cx: &mut Cx) {
        self.settle_at = (!taskbar::restore_leftover()).then(|| cx.now + taskbar::SETTLE);
        cx.redraw();
    }

    // ------------------------------------------------------------- contents

    fn load_pins(&mut self) {
        let theme = &self.theme.theme;
        self.pins = pins::load(NAME, &theme.meta.id, &theme.dock.items).unwrap_or_else(|| {
            if theme.dock.items.is_empty() { items::defaults(&self.apps) } else { theme.dock.items.clone() }
        });
    }

    fn save_pins(&self) {
        let theme = &self.theme.theme;
        pins::save(NAME, &theme.meta.id, &theme.dock.items, &self.pins);
    }

    /// Rebuilds the list and lets icons travel from their old places.
    fn rebuild(&mut self) {
        let center = |slots: &[Slot], i: usize, length: f32| slots[i].center() - length / 2.0;
        let old_row = self.row_sizes(&self.items);
        let old = self.row(&old_row).rest();
        let old_length = layout::length(&old);
        let before: HashMap<String, f32> = self.items.iter().enumerate().map(|(i, item)| (item.key.clone(), center(&old, self.cell_of(i), old_length))).collect();

        self.items = items::build(&self.pins, &self.windows, &self.apps, self.theme.theme.dock.show_running, items::pack_of(&self.theme.theme));

        let new_row = self.row_sizes(&self.items);
        let new = self.row(&new_row).rest();
        let new_length = layout::length(&new);
        let mut motions = HashMap::new();
        for (i, item) in self.items.iter().enumerate() {
            let earlier = self.motions.remove(&item.key);
            if self.calm || before.is_empty() { continue; }
            let motion = match before.get(&item.key) {
                Some(at) => Motion { offset: at - center(&new, self.cell_of(i), new_length) + earlier.as_ref().map_or(0.0, |m| m.offset), grow: earlier.map_or(1.0, |m| m.grow) },
                None => Motion { offset: 0.0, grow: 0.0 },
            };
            if motion.offset != 0.0 || motion.grow < 1.0 { motions.insert(item.key.clone(), motion); }
        }
        self.motions = motions;
        if self.calm || before.is_empty() { self.panel = new_length; }
    }

    fn changed(&mut self, cx: &mut Cx) {
        self.rebuild();
        // Everything that points into the old list.
        self.label = None;
        self.press = None;
        self.drag = None;
        if let Some((at, _)) = self.keys {
            if self.items.is_empty() { self.leave_keyboard(cx, true); } else { self.select(cx, at.min(self.items.len() - 1)); }
        }
        self.refresh_place(cx);
    }

    /// Pinned apps, then a line, then running ones.
    fn separator(&self) -> Option<usize> { separator(&self.items) }
    fn cell_of(&self, item: usize) -> usize { item + usize::from(self.separator().is_some_and(|s| item >= s)) }
    fn item_at(&self, cell: usize) -> Option<usize> {
        match self.separator() { Some(s) if cell == s => None, Some(s) if cell > s => Some(cell - 1), _ => Some(cell) }.filter(|i| *i < self.items.len())
    }
    fn row_sizes(&self, items: &[Item]) -> Vec<f32> { sizes(items, self.geometry.icon) }
    fn row<'a>(&self, sizes: &'a [f32]) -> Row<'a> { Row { sizes, spacing: self.geometry.spacing, magnify: self.geometry.magnify } }

    // ---------------------------------------------------------------- place

    fn place(&mut self, cx: &mut Cx) -> Result<()> {
        let Some(window) = &self.window else { return Ok(()) };
        let dock = &self.theme.theme.dock;
        let monitor = &cx.monitors[0];
        let screen = monitor.rect.to_dips(monitor.scale);
        let vertical = view::Edge::parse(&dock.edge).is_vertical();
        let items = &self.items;
        self.geometry = Geometry::new(dock, if vertical { screen.h } else { screen.w }, self.calm, |icon, spacing, magnify| {
            let sizes = sizes(items, icon);
            let row = Row { sizes: &sizes, spacing, magnify };
            (layout::length(&row.rest()), row.longest())
        });
        if self.bar.is_none() {
            let poster = cx.poster.clone();
            self.bar = AppBar::new(move |event| poster.to(NAME, event)).ok();
        }
        let strip = match &self.bar {
            Some(bar) if !dock.auto_hide => bar.reserve(&dock.edge, (self.geometry.thickness() * monitor.scale).round() as i32, monitor.rect.into()).into(),
            // Above the taskbar when there still is one.
            _ if self.taskbar.is_none() => monitor.work,
            _ => monitor.rect,
        };
        window.set_rect(self.geometry.place(strip, monitor.scale));
        if self.panel == 0.0 { self.panel = layout::length(&self.row(&self.row_sizes(&self.items)).rest()); }
        self.region = RectI::default();
        Ok(())
    }

    fn refresh_place(&mut self, cx: &mut Cx) {
        if let Err(e) = self.place(cx) { crate::log!("dock: {e:#}"); }
        cx.redraw();
    }

    fn bar_event(&mut self, cx: &mut Cx, event: AppBarEvent) {
        match event {
            AppBarEvent::Moved => self.refresh_place(cx),
            AppBarEvent::FullScreen(_) => self.check_full_screen(cx),
        }
    }

    fn check_full_screen(&mut self, cx: &mut Cx) {
        let front = running::foreground();
        let full = dwm::is_fullscreen_on(front, cx.monitors[0].rect);
        if full != self.full_screen {
            self.full_screen = full;
            if let Some(w) = &self.window { if full { w.hide() } else { w.show() } }
            cx.redraw();
        }
    }

    /// The window is larger than the dock so icons can swell and labels fit.
    /// At rest only the dock itself may take clicks.
    fn set_region(&mut self, wanted: RectI) {
        let Some(window) = &self.window else { return };
        if self.region != wanted {
            self.region = wanted;
            unsafe {
                let region = CreateRectRgn(wanted.x, wanted.y, wanted.right(), wanted.bottom());
                SetWindowRgn(window.hwnd, Some(region), false);
            }
        }
    }

    // -------------------------------------------------------------- actions

    /// Opens an app, or brings forward, steps through or minimises its windows.
    fn activate(&mut self, cx: &mut Cx, i: usize) {
        let Some(item) = self.items.get(i) else { return };
        if item.windows.is_empty() {
            let again = self.opened.as_ref().is_some_and(|(key, at)| *key == item.key && cx.now < *at + Duration::from_millis(1500));
            if again { return; }
            self.opened = Some((item.key.clone(), cx.now));
            return self.open(cx, i);
        }
        for w in &item.windows { self.flashing.remove(w); }
        running::cycle(&item.windows, running::foreground());
    }

    fn open(&mut self, cx: &mut Cx, i: usize) {
        let Some(item) = self.items.get(i) else { return };
        if item.action == Action::None { return; }
        cx.send(Command::Run { action: item.action.clone(), trusted: self.is_trusted(item) });
        if !self.calm && matches!(item.action, Action::Open { .. }) { self.bounces.insert(item.key.clone(), cx.now); }
        cx.redraw();
    }

    /// Things the user pinned or already runs need no question.
    fn is_trusted(&self, item: &Item) -> bool { self.theme.trusted || !item.pin.as_ref().is_some_and(|p| self.theme.theme.dock.items.contains(p)) }

    fn show_menu(&mut self, cx: &mut Cx, i: usize) {
        use menu::Row::{Line, Title};
        let Some(item) = self.items.get(i) else { return };
        let mut rows = vec![Title(item.name.clone())];
        for window in item.windows.iter().take(12) {
            let title = self.windows.iter().find(|w| w.hwnd == *window).map_or("Window", |w| &w.title);
            rows.push(menu::Row::Item(title.chars().take(60).collect(), Choice::Focus(*window)));
        }
        rows.push(Line);
        if let Action::Open { target } = &item.action {
            rows.push(menu::Row::item(if item.windows.is_empty() { "Open" } else { "New window" }, Choice::Open(item.key.clone())));
            // Not before the person said yes to this app at all.
            let known = trust::may_open(self.is_trusted(item), target);
            if known && installed::find(&self.apps, target).map_or(target.to_lowercase().ends_with(".exe"), |a| a.exe.is_some()) {
                rows.push(menu::Row::item("Run as administrator", Choice::Admin(target.clone())));
            }
        }
        if item.action != Action::None {
            rows.push(if item.pin.is_some() { menu::Row::item("Remove from dock", Choice::Unpin(item.key.clone())) } else { menu::Row::item("Keep in dock", Choice::Pin(item.key.clone())) });
        }
        match item.windows.len() {
            0 => {}
            1 => rows.extend([Line, menu::Row::item("Close window", Choice::Close(item.windows.clone()))]),
            _ => rows.extend([Line, menu::Row::item("Close all windows", Choice::Close(item.windows.clone()))]),
        }
        let Some(window) = &self.window else { return };
        let slot = self.slots(cx.now)[self.cell_of(i)];
        let at = self.geometry.rect(slot.start, 0.0, self.geometry.thickness() + 4.0, 0.0);
        let (scale, origin) = (window.scale(), window.rect());
        let at = (origin.x + (at.x * scale) as i32, origin.y + (at.y * scale) as i32);
        menu::show(&cx.poster, NAME, at, self.geometry.edge == view::Edge::Bottom, rows);
    }

    fn chosen(&mut self, cx: &mut Cx, choice: Choice) {
        let index = |key: &str| self.items.iter().position(|i| i.key == key);
        match choice {
            Choice::Open(key) => if let Some(i) = index(&key) { self.open(cx, i); },
            Choice::Admin(target) => launch::open_as_admin(&target),
            Choice::Focus(window) => running::focus(window),
            Choice::Close(windows) => windows.into_iter().for_each(running::close),
            Choice::Pin(key) => if let Some(item) = index(&key).map(|i| &self.items[i]) { self.pin(cx, self.pins.len(), LaunchItem { name: item.name.clone(), icon: None, action: item.action.clone() }); },
            Choice::Unpin(key) => if let Some(i) = index(&key).filter(|i| *i < self.pins.len()) { self.pins.remove(i); self.save_pins(); self.changed(cx); },
        }
    }

    fn pin(&mut self, cx: &mut Cx, at: usize, item: LaunchItem) {
        self.pins.insert(at.min(self.pins.len()), item);
        self.save_pins();
        self.changed(cx);
    }

    // -------------------------------------------------------------- windows

    fn app_event(&mut self, cx: &mut Cx, event: AppEvent) {
        let hwnd = |w: isize| windows::Win32::Foundation::HWND(w as *mut _);
        let known = |s: &Self, w: isize| s.windows.iter().position(|x| x.hwnd == w);
        match event {
            AppEvent::Opened(w) | AppEvent::Changed(w) | AppEvent::Focused(w) => {
                if let AppEvent::Focused(_) = event {
                    self.front = w;
                    self.flashing.remove(&w);
                    self.check_full_screen(cx);
                    cx.redraw();
                }
                match known(self, w) {
                    Some(i) => self.windows[i].title = running::title(hwnd(w)),
                    // Many windows get their title only after they are made.
                    None if w != 0 && running::is_app_window(hwnd(w)) => {
                        self.windows.push(running::describe(hwnd(w)));
                        self.bounces.clear();
                        self.changed(cx);
                    }
                    None => {}
                }
            }
            AppEvent::Closed(w) => if let Some(i) = known(self, w) { self.windows.remove(i); self.flashing.remove(&w); self.changed(cx); },
            AppEvent::Flash(w) => if w != running::foreground() && self.flashing.insert(w, cx.now).is_none() { cx.redraw(); },
            AppEvent::AppsChanged => installed::list_for(&cx.poster, NAME),
            AppEvent::TaskbarCreated => {} // `on_system` hears about it too
        }
    }
}

fn separator(items: &[Item]) -> Option<usize> {
    let pinned = items.iter().filter(|i| i.pin.is_some()).count();
    (pinned > 0 && pinned < items.len()).then_some(pinned)
}

fn sizes(items: &[Item], icon: f32) -> Vec<f32> {
    let mut sizes = vec![icon; items.len()];
    if let Some(at) = separator(items) { sizes.insert(at, SEPARATOR); }
    sizes
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_stem().map_or_else(|| path.to_string(), |s| s.to_string_lossy().into_owned())
}
