//! Widgets on the desktop. Each has its own small window; only layers whose
//! content changed are drawn again.
mod charts;
mod draw;
mod edit;
mod icons;
mod note;
mod nudge;
mod path;
mod pets;
pub mod place;
mod script;
mod values;

use crate::{render::*, sources::{self, audio, weather::Place, Sources}, trust};
use anyhow::Result;
use edit::Edit;
use script::{Script, Wish};
use std::{any::Any, cell::RefCell, collections::BTreeSet, rc::Rc, time::{Duration, Instant}};
use values::{LayerValues, Live, Shown};
use winthemr_theme::{binding::{Names, Refresh}, ipc::Event, Action, Content, Layer, Widget};

pub struct Item {
    widget: Widget,
    monitor: usize,
    window: SurfaceWindow,
    frame: place::Frame,
    values: Vec<LayerValues>,
    refresh: Refresh,
    place: Option<Place>,
    script: Option<Script>,
    /// When the script last loaded something from the internet.
    fetched: Option<Instant>,
    hover: bool,
    /// Hidden with a hotkey or button.
    gone: bool,
    glass: bool,
    fresh: bool,
}

#[derive(Default)]
pub struct WidgetsPart {
    items: Vec<Item>,
    sources: Option<Rc<RefCell<Sources>>>,
    notes: Option<note::Notes>,
    icons: Option<RefCell<crate::apps::Icons>>,
    ear: Option<audio::Ear>,
    edit: Option<Edit>,
    /// Space the desktop icons take, in screen pixels.
    desktop_icons: Vec<RectI>,
    pressed: Option<(usize, Target)>,
    begin: Option<Instant>,
    second: i64,
    minute: i64,
    shown_theme: String,
    /// A source or setting changed since the last look.
    stale: bool,
    backdrop: u64,
    names: Names,
    /// Spent per widget since the last question, for the studio's cost view.
    costs: Vec<(String, Duration)>,
}

#[derive(Debug, Clone, PartialEq)]
enum Target { Act(Action), Note(usize), Script(String) }

/// A script may load something from the internet this often.
const FETCH_PAUSE: Duration = Duration::from_secs(10);
/// Creatures are charming at a low frame rate and cost half as much.
const PET_FRAME: Duration = Duration::from_millis(66);

impl WidgetsPart {
    /// The theme's widgets, moved off the desktop icons where that is wanted.
    fn clear_of_icons(&self, cx: &Cx, theme: &ThemeCtx) -> Vec<Widget> {
        let mut widgets = theme.theme.widgets.clone();
        if !cx.placement.flexible || self.desktop_icons.is_empty() { return widgets; }
        for (index, m) in cx.monitors.iter().enumerate() {
            let on_monitor = |r: &RectI| { let r = r.to_dips(m.scale); RectF { x: r.x - m.rect.x as f32 / m.scale, y: r.y - m.rect.y as f32 / m.scale, ..r } };
            let (screen, free) = ((m.rect.w as f32 / m.scale, m.rect.h as f32 / m.scale), on_monitor(&m.work));
            let icons: Vec<_> = self.desktop_icons.iter().filter(|r| m.rect.contains(r.x + r.w / 2, r.y + r.h / 2)).map(on_monitor).collect();
            let here: Vec<usize> = (0..widgets.len()).filter(|i| widgets[*i].monitor as usize == index).collect();
            for &i in &here {
                let w = &widgets[i];
                if layer_z(&w.layer) != Z::Desktop || cx.placement.placed.contains(&w.id) { continue; }
                let others: Vec<_> = here.iter().filter(|o| **o != i).map(|o| place::place(&widgets[*o], screen)).collect();
                nudge::nudge(&mut widgets[i], screen, free, &icons, &others);
            }
        }
        widgets
    }

    fn target_at(&self, index: usize, x: f32, y: f32) -> Option<Target> {
        let item = &self.items[index];
        let (x, y) = place::to_widget(&item.widget, &item.frame, x, y);
        for (n, l) in item.widget.layers.iter().enumerate().rev() {
            let area = RectF::new(l.x, l.y, l.width, l.height);
            if item.values[n].shown == Shown::Hidden || (l.hover_only && !item.hover) || !area.contains(x, y) { continue; }
            if let Content::Launcher { items, icon_size, columns } = &l.content {
                if let Some((i, _)) = draw::launcher_cells(items, *icon_size, *columns, area).into_iter().find(|(_, r)| r.inflate(4.0).contains(x, y)) { return Some(Target::Act(i.action.clone())); }
            }
            if let Some(a) = l.on_click.as_ref().filter(|a| **a != Action::None) { return Some(Target::Act(a.clone())); }
            if matches!(l.content, Content::Note { .. }) { return Some(Target::Note(n)); }
            if !l.id.is_empty() && item.script.as_ref().is_some_and(|s| s.has("click")) { return Some(Target::Script(l.id.clone())); }
        }
        None
    }

    fn note_key(theme: &ThemeCtx, w: &Widget, l: &Layer) -> String { format!("{}/{}/{}", theme.theme.meta.id, w.id, l.id) }

    fn activate(&mut self, cx: &mut Cx, index: usize, target: Target) {
        crate::rules::announce("widgetClick", None);
        match target {
            Target::Act(action) => cx.run(&action),
            Target::Script(layer) => {
                if let Some(s) = &mut self.items[index].script { s.call("click", (layer,)); }
                self.after_script(cx, index);
            }
            Target::Note(n) => {
                let item = &self.items[index];
                let l = &item.widget.layers[n];
                let Content::Note { style, .. } = &l.content else { return };
                let key = Self::note_key(&cx.theme, &item.widget, l);
                let (k, scale) = (item.widget.scale, item.window.scale());
                // The box stays upright, over the middle of the layer.
                let (dx, dy) = ((l.x + l.width / 2.0 - item.widget.width / 2.0) * k, (l.y + l.height / 2.0 - item.widget.height / 2.0) * k);
                let (s, c) = item.widget.rotation.to_radians().sin_cos();
                let at = (item.frame.center.0 + dx * c - dy * s - l.width * k / 2.0, item.frame.center.1 + dx * s + dy * c - l.height * k / 2.0);
                let r = item.window.rect();
                let rect = RectI::new(r.x + (at.0 * scale) as i32, r.y + (at.1 * scale) as i32, (l.width * k * scale) as i32, (l.height * k * scale) as i32);
                let text = self.notes.as_ref().and_then(|n| n.get(&key)).unwrap_or_default();
                if let Err(e) = note::edit(&cx.theme, &cx.poster, key, &text, style, rect, scale * k) { crate::log!("note: {}", e.message()); }
            }
        }
    }

    /// Takes over changed settings and carries out what the script asked for.
    fn after_script(&mut self, cx: &mut Cx, index: usize) {
        let item = &mut self.items[index];
        let Some(script) = &item.script else { return };
        if std::mem::take(&mut script.shared.borrow_mut().changed) {
            item.widget.props = script.shared.borrow().props.clone();
            self.stale = true;
            cx.redraw();
        }
        let widget = item.widget.id.clone();
        for wish in script.take_wishes() {
            match wish {
                Wish::Media(command) => cx.run(&Action::Media { command }),
                Wish::Open(target) => cx.run(&Action::Open { target }),
                Wish::Copy(text) => copy_text(cx, &text),
                Wish::Fetch { .. } if item.fetched.is_some_and(|t| t.elapsed() < FETCH_PAUSE) => crate::log!("script of {}: only one fetch every 10 seconds", item.widget.name),
                Wish::Fetch { url, callback } => {
                    item.fetched = Some(Instant::now());
                    let (poster, widget) = (cx.poster.clone(), widget.clone());
                    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
                        let body = sources::http::get(&url).unwrap_or_else(|e| { crate::log!("fetch: {e:#}"); String::new() });
                        poster.to("widgets", Fetched { widget, callback, body });
                    });
                }
            }
        }
    }

    fn load_script(&self, cx: &Cx, w: &Widget, place: Option<Place>) -> Option<Script> {
        let source = w.script.as_ref().filter(|s| !s.trim().is_empty())?;
        let mut allowed = w.permissions.clone();
        if !cx.theme.trusted && !allowed.is_empty() {
            let mut hash = std::hash::DefaultHasher::new();
            std::hash::Hash::hash(&(source, &allowed), &mut hash);
            let key = format!("script:{:016x}", std::hash::Hasher::finish(&hash));
            if !trust::is_allowed(&key) {
                let wants: Vec<_> = allowed.iter().map(|p| match p.as_str() { "network" => "use the internet", "media" => "control your music", "launch" => "open things", "clipboard" => "copy text to the clipboard", other => other }).collect();
                trust::ask(&cx.poster, Some("widgets"), key, format!("The widget \"{}\" in the theme \"{}\" wants to {}.\n\nAllow this?", w.name, cx.theme.theme.meta.name, wants.join(", ")));
                allowed.clear();
            }
        }
        Script::new(w, source, &allowed, self.sources.clone()?, place).inspect_err(|e| crate::log!("script of {}: {e}", w.name)).ok()
    }

    fn update_input(&self, item: &Item) {
        let live = item.widget.layers.iter().any(draw::is_interactive) || item.script.as_ref().is_some_and(|s| s.has("click"));
        item.window.set_click_through(self.edit.is_none() && (item.widget.click_through || !live));
    }

    fn paint(&self, cx: &Cx, index: usize, dirty: Option<RectF>, time: f32) {
        let item = &self.items[index];
        let bands = self.ear.as_ref().map(|e| e.bands());
        let theme = cx.theme.clone();
        let note = |layer: &str| {
            let l = item.widget.layers.iter().find(|l| l.id == layer)?;
            self.notes.as_ref()?.get(&Self::note_key(&theme, &item.widget, l))
        };
        let icon = |target: &str, px: f32| match self.icons.as_ref()?.borrow_mut().get(target, px) { crate::apps::Icon::Ready(b) => Some(b.clone()), _ => None };
        let scene = draw::Scene { time, hover: item.hover, hour: sources::local_now().hour, bands, note: &note, icon: &icon };
        let result = item.window.paint(&cx.theme, dirty, |p| {
            draw::widget(p, &item.widget, &item.values, &scene, item.frame.center);
            if let Some(edit) = &self.edit { around(p, item, |p| edit.outline(p, &item.widget, index)); }
        });
        if let Err(e) = result { crate::log!("widget {}: {e:#}", item.widget.name); }
    }

    /// Everything the widgets on screen need, and nothing else.
    fn update_demand(&mut self) {
        let mut wanted = BTreeSet::new();
        let mut places = vec![];
        for item in self.items.iter().filter(|i| !i.gone) {
            wanted.extend(item.values.iter().flat_map(|v| v.sources()).map(String::from));
            if let Some(s) = &item.widget.script { wanted.extend(script::sources_in(s)); }
            if let Some(p) = &item.place { if !places.contains(p) { places.push(p.clone()); } }
        }
        let music = self.items.iter().any(|i| !i.gone && i.widget.layers.iter().any(|l| matches!(l.content, Content::Visualizer { .. })));
        if !music { self.ear = None; } else if self.ear.is_none() { self.ear = Some(audio::Ear::new()); }
        if let Some(s) = &self.sources { s.borrow_mut().set_demand(&wanted, places); }
    }

    fn moved(&mut self, cx: &mut Cx, index: usize) {
        let item = &mut self.items[index];
        let Some(m) = cx.monitors.get(item.monitor) else { return };
        item.frame = place::frame(&item.widget, m);
        item.window.set_rect(item.frame.window);
        item.fresh = true;
        cx.redraw();
    }
}

struct Fetched { widget: String, callback: String, body: String }

fn around(p: &Painter, item: &Item, draw: impl FnOnce(&Painter)) {
    use windows_numerics::Matrix3x2;
    let w = &item.widget;
    p.with_transform(Matrix3x2::translation(-w.width / 2.0, -w.height / 2.0) * Matrix3x2::scale(w.scale, w.scale) * Matrix3x2::rotation(w.rotation) * Matrix3x2::translation(item.frame.center.0, item.frame.center.1), draw);
}

/// A rectangle in widget coordinates as the upright area it covers in the window.
fn in_window(item: &Item, r: RectF) -> RectF {
    let w = &item.widget;
    let (s, c) = w.rotation.to_radians().sin_cos();
    let turn = |x: f32, y: f32| {
        let (x, y) = ((x - w.width / 2.0) * w.scale, (y - w.height / 2.0) * w.scale);
        RectF::new(item.frame.center.0 + x * c - y * s, item.frame.center.1 + x * s + y * c, 0.0, 0.0)
    };
    turn(r.x, r.y).union(&turn(r.right(), r.y)).union(&turn(r.x, r.bottom())).union(&turn(r.right(), r.bottom()))
}

fn layer_z(layer: &str) -> Z { match layer { "top" => Z::Top, "normal" => Z::Normal, _ => Z::Desktop } }

impl Component for WidgetsPart {
    fn name(&self) -> &'static str { "widgets" }

    fn start(&mut self, cx: &mut Cx) -> Result<()> {
        audio::init(cx.poster.clone());
        self.sources = Some(Rc::new(RefCell::new(Sources::new(cx.poster.clone()))));
        self.notes = Some(note::Notes::load());
        self.names = system_names();
        self.begin = Some(cx.now);
        Ok(())
    }

    fn apply(&mut self, cx: &mut Cx) -> Result<()> {
        let theme = cx.theme.clone();
        let mut old: Vec<Item> = std::mem::take(&mut self.items);
        self.pressed = None;
        if cx.placement.flexible && self.shown_theme != theme.theme.meta.id { icons::look(&cx.poster); }
        self.shown_theme.clone_from(&theme.theme.meta.id);
        let widgets = self.clear_of_icons(cx, &theme);
        for w in &widgets {
            // A widget for a screen that is not connected waits for it.
            let Some(m) = cx.monitors.get(w.monitor as usize) else { continue };
            let frame = place::frame(w, m);
            let z = layer_z(&w.layer);
            // While the studio previews changes, windows are kept so nothing flickers.
            let reuse = old.iter().position(|o| o.widget.id == w.id && o.widget.layer == w.layer && o.window.belongs_to(&cx.gfx)).map(|i| old.remove(i));
            let same_script = reuse.as_ref().is_some_and(|o| o.widget.script == w.script && o.widget.permissions == w.permissions && o.script.is_some());
            let (window, history, script, fetched, gone, hover) = match reuse {
                Some(o) => { o.window.set_rect(frame.window); (o.window, o.values.into_iter().map(|v| v.history).collect(), o.script, o.fetched, o.gone, o.hover) }
                None => (cx.create_window(&WindowOptions { name: "WinThemr Widget", rect: frame.window, z, click_through: true, focusable: false, parent: None })?, vec![], None, None, false, false),
            };
            let mut values: Vec<_> = w.layers.iter().map(LayerValues::new).collect();
            for (v, h) in values.iter_mut().zip(history) { v.history = h; }
            let used = values.iter().flat_map(|v| v.sources()).map(String::from).chain(w.script.iter().flat_map(|s| script::sources_in(s))).collect();
            let place = values::weather_place(w, &used);
            let script = if same_script { script.inspect(|s| s.shared.borrow_mut().place = place.clone()) } else { self.load_script(cx, w, place.clone()) };
            let mut widget = w.clone();
            if let Some(s) = &script { widget.props = s.shared.borrow().props.clone(); }
            let refresh = values.iter().zip(&w.layers).map(|(v, l)| v.refresh(l)).fold(if script.as_ref().is_some_and(|s| s.has("tick")) { Refresh::Second } else { Refresh::Never }, Refresh::max);
            window.set_opacity(w.opacity);
            let item = Item { monitor: w.monitor as usize, frame, values, refresh, place, script, fetched, hover, gone, glass: draw::uses_glass(w), fresh: true, widget, window };
            self.update_input(&item);
            self.items.push(item);
        }
        if self.items.iter().any(|i| i.widget.layers.iter().any(|l| matches!(l.content, Content::Launcher { .. }))) {
            self.icons.get_or_insert_with(|| RefCell::new(crate::apps::Icons::new("widgets"))).borrow_mut().attach(cx);
        } else { self.icons = None; }
        if let Some(e) = &mut self.edit { e.selected = e.selected.filter(|i| *i < self.items.len()); }
        self.update_demand();
        self.stale = true;
        Ok(())
    }

    fn on_window(&mut self, cx: &mut Cx, window: WindowId, event: &WindowEvent) {
        if let Some(edit) = &self.edit {
            if edit.done.as_ref().is_some_and(|d| d.id() == window) {
                if matches!(event, WindowEvent::MouseUp { x, .. } if *x > 220.0) { cx.send(Command::EditMode(false)); }
                return;
            }
        }
        let Some(index) = self.items.iter().position(|i| i.window.id() == window) else { return };
        if let Some(edit) = &mut self.edit {
            match event {
                WindowEvent::MouseDown { button: Button::Left, x, y, .. } => {
                    let at = place::to_widget(&self.items[index].widget, &self.items[index].frame, *x, *y);
                    edit.press(&self.items, index, at);
                    cx.send(Command::Notify(Event::WidgetSelected { id: self.items[index].widget.id.clone() }));
                    for i in &mut self.items { i.fresh = true; }
                    cx.redraw();
                }
                WindowEvent::MouseMove { .. } => if let Some(i) = edit.motion(cx, &mut self.items) { self.moved(cx, i); } else { self.items[index].window.set_cursor(Cursor::Move); },
                WindowEvent::MouseUp { .. } | WindowEvent::CaptureLost => if let Some(i) = edit.release() {
                    let w = &self.items[i].widget;
                    cx.send(Command::Notify(Event::WidgetMoved { id: w.id.clone(), x: w.x, y: w.y, width: w.width, height: w.height, monitor: w.monitor, scale: w.scale }));
                },
                _ => {}
            }
            return;
        }
        match event {
            WindowEvent::MouseMove { x, y } => {
                let hand = self.target_at(index, *x, *y).is_some();
                self.items[index].window.set_cursor(if hand { Cursor::Hand } else { Cursor::Arrow });
                let item = &mut self.items[index];
                if !std::mem::replace(&mut item.hover, true) { item.fresh |= item.widget.layers.iter().any(|l| l.hover_only); cx.redraw(); }
            }
            WindowEvent::MouseLeave => { self.items[index].hover = false; self.items[index].fresh = true; cx.redraw(); }
            WindowEvent::MouseDown { button: Button::Left, x, y, .. } => self.pressed = self.target_at(index, *x, *y).map(|t| (index, t)),
            WindowEvent::MouseUp { button: Button::Left, x, y } => {
                let released = self.target_at(index, *x, *y).map(|t| (index, t));
                if let (Some(a), Some(b)) = (self.pressed.take(), released) { if a == b { self.activate(cx, index, b.1); } }
            }
            _ => {}
        }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        if matches!(event, SystemEvent::DisplaysChanged | SystemEvent::ExplorerRestarted) && cx.placement.flexible { icons::look(&cx.poster); }
        if matches!(event, SystemEvent::PowerChanged) { if let Some(s) = &self.sources { s.borrow_mut().power_changed(); } self.stale = true; cx.redraw(); }
    }

    fn on_command(&mut self, cx: &mut Cx, command: &Command) {
        match command {
            Command::EditMode(on) => {
                cx.edit_mode = *on;
                self.edit = on.then(|| Edit::start(cx));
                for i in 0..self.items.len() { self.update_input(&self.items[i]); self.items[i].fresh = true; }
                cx.redraw();
            }
            Command::ToggleWidget(id) => {
                for i in self.items.iter_mut().filter(|i| i.widget.id == *id) {
                    i.gone = !i.gone;
                    if i.gone { i.window.hide(); } else { i.fresh = true; }
                }
                self.update_demand();
                self.stale = true;
                cx.redraw();
            }
            _ => {}
        }
    }

    fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) {
        cx.redraw();
        let message = match message.downcast::<crate::apps::IconLoaded>() {
            Ok(icon) => {
                if let Some(i) = &self.icons { i.borrow_mut().loaded(*icon); }
                for i in &mut self.items { if i.widget.layers.iter().any(|l| matches!(l.content, Content::Launcher { .. })) { i.fresh = true; } }
                return;
            }
            Err(other) => other,
        };
        let message = match message.downcast::<icons::DesktopIcons>() {
            Ok(found) => {
                // Not while somebody is arranging: things must not jump then.
                if self.edit.is_none() && self.desktop_icons != found.0 {
                    self.desktop_icons = found.0;
                    if let Err(e) = self.apply(cx) { crate::log!("widgets: {e:#}"); }
                }
                return;
            }
            Err(other) => other,
        };
        let message = match message.downcast::<note::Written>() {
            Ok(n) => { if let Some(notes) = &mut self.notes { notes.set(n.key, n.text); } for i in &mut self.items { i.fresh = true; } return; }
            Err(other) => other,
        };
        let message = match message.downcast::<Fetched>() {
            Ok(f) => {
                if let Some(index) = self.items.iter().position(|i| i.widget.id == f.widget) {
                    if let Some(s) = &mut self.items[index].script { s.call(&f.callback, (f.body,)); }
                    self.after_script(cx, index);
                }
                return;
            }
            Err(other) => other,
        };
        if let Some(answer) = message.downcast_ref::<trust::Answer>() {
            if answer.allowed {
                for i in 0..self.items.len() {
                    let (w, place) = (self.items[i].widget.clone(), self.items[i].place.clone());
                    if !w.permissions.is_empty() { self.items[i].script = self.load_script(cx, &w, place); }
                }
            }
        }
        // `Changed` and `SoundStarted` only need another look.
        self.stale = true;
    }

    fn frame(&mut self, cx: &mut Cx) -> Wake {
        let Some(sources) = self.sources.clone() else { return Wake::Idle };
        let mut wake = Wake::Idle;
        if let Some(at) = sources.borrow_mut().poll(cx.now) { wake = Wake::At(at); }
        let now = sources::local_now();
        let time = self.begin.map_or(0.0, |b| cx.now.duration_since(b).as_secs_f32()) % 14_400.0;
        let unix = now.unix();
        let tick = std::mem::replace(&mut self.second, unix) != unix;
        let minute = std::mem::replace(&mut self.minute, unix / 60) != unix / 60;
        let stale = std::mem::take(&mut self.stale);
        let backdrop = cx.gfx.backdrops.version();
        let glass_changed = std::mem::replace(&mut self.backdrop, backdrop) != backdrop;
        let quiet = self.ear.as_ref().is_none_or(|e| e.is_silent());
        for index in 0..self.items.len() {
            let item = &self.items[index];
            if item.gone || cx.hidden(item.monitor) { continue; }
            if tick && item.script.as_ref().is_some_and(|s| s.has("tick")) {
                if let Some(s) = &mut self.items[index].script { s.call("tick", ()); }
                self.after_script(cx, index);
            }
            let begin = Instant::now();
            let item = &mut self.items[index];
            let look = stale || item.fresh || (tick && item.refresh >= Refresh::Second) || (minute && item.refresh > Refresh::Never);
            let mut dirty: Option<RectF> = None;
            let mut everything = item.fresh || (glass_changed && item.glass);
            {
                let sources = sources.borrow();
                let live = Live { sources: &sources, props: &item.widget.props, place: item.place.as_ref(), names: &self.names, now };
                for (l, v) in item.widget.layers.iter().zip(&mut item.values) {
                    let was = v.shown == Shown::Hidden;
                    let mut changed = look && v.update(l, &live, tick);
                    if v.shown == Shown::Hidden && was { continue; }
                    if draw::moves(l, item.hover) { changed = true; wake = wake.or(if matches!(l.content, Content::Pet { .. } | Content::Sprite { .. }) && l.animation.is_none() { Wake::At(cx.now + pets::pause(l, time, now.hour).unwrap_or(PET_FRAME)) } else { Wake::Frame }); }
                    if matches!(l.content, Content::Visualizer { .. }) && !quiet { changed = true; wake = wake.or(Wake::Frame); }
                    if changed { let r = place::reach(l); dirty = Some(dirty.map_or(r, |d| d.union(&r))); }
                }
            }
            if item.refresh >= Refresh::Second { wake = wake.or(Wake::At(Instant::now() + until(1000))); }
            else if item.refresh > Refresh::Never { wake = wake.or(Wake::At(Instant::now() + until(60_000))); }
            // An outline around the whole widget moves with it.
            if self.edit.is_some() && dirty.is_some() { everything = true; }
            if everything { self.paint(cx, index, None, time); } else if let Some(r) = dirty { let r = in_window(&self.items[index], r); self.paint(cx, index, Some(r), time); } else { continue; }
            let item = &mut self.items[index];
            if std::mem::take(&mut item.fresh) && !item.window.is_visible() { item.window.show(); }
            let id = item.widget.id.clone();
            match self.costs.iter_mut().find(|c| c.0 == id) { Some(c) => c.1 += begin.elapsed(), None => self.costs.push((id, begin.elapsed())) }
        }
        wake
    }

    fn costs(&mut self) -> Vec<(String, f32)> { self.costs.drain(..).map(|(id, d)| (id, d.as_secs_f32() * 1000.0)).collect() }

    fn stop(&mut self, _cx: &mut Cx) {
        self.items.clear();
        self.edit = None;
        self.ear = None;
        self.sources = None;
    }

    fn preview(&mut self, p: &Painter, size: RectF) {
        for w in &p.theme.theme.widgets { if w.monitor == 0 { preview(p, w, size); } }
    }
}

/// Draws a widget with made-up values, for gallery pictures.
fn preview(p: &Painter, w: &Widget, size: RectF) {
    let sample = values::Sample { props: &w.props };
    let mut values: Vec<_> = w.layers.iter().map(LayerValues::new).collect();
    for (l, v) in w.layers.iter().zip(&mut values) {
        v.update(l, &sample, true);
        if let Content::Graph { samples, .. } = &l.content { v.history = values::sample_history(*samples, 0.45); }
    }
    let bands = std::array::from_fn(|i| { let x = i as f32 / 63.0; ((0.85 - 0.5 * x) * (0.55 + 0.45 * (x * 21.0).sin().abs())).clamp(0.05, 1.0) });
    let scene = draw::Scene { time: 0.35, hover: false, hour: 10, bands: Some(bands), note: &|_| None, icon: &|_, _| None };
    let at = place::place(w, (size.w, size.h));
    p.with_opacity(w.opacity, |p| draw::widget(p, w, &values, &scene, at.center()));
}

/// Time to the next full second or minute, plus a moment to be surely past it.
fn until(step: u64) -> Duration {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    Duration::from_millis(step - ms % step + 4)
}

/// Month and day names in the user's Windows language.
fn system_names() -> Names {
    use windows::{core::PCWSTR, Win32::Globalization::*};
    let get = |kind: u32| {
        let mut text = [0u16; 80];
        let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), kind, Some(&mut text)) };
        String::from_utf16_lossy(&text[..(n.max(1) - 1) as usize])
    };
    // The numbers of the seven days and twelve months follow each other.
    Names { days: std::array::from_fn(|i| get(LOCALE_SDAYNAME1 + i as u32)), days_short: std::array::from_fn(|i| get(LOCALE_SABBREVDAYNAME1 + i as u32)),
        months: std::array::from_fn(|i| get(LOCALE_SMONTHNAME1 + i as u32)), months_short: std::array::from_fn(|i| get(LOCALE_SABBREVMONTHNAME1 + i as u32)),
        am_pm: [get(LOCALE_S1159), get(LOCALE_S2359)] }
}

fn copy_text(cx: &Cx, text: &str) {
    use windows::Win32::{Foundation::HANDLE, System::{DataExchange::*, Memory::*, Ole::CF_UNICODETEXT}};
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) else { return };
        let to = GlobalLock(memory).cast::<u16>();
        if to.is_null() { return; }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), to, wide.len());
        let _ = GlobalUnlock(memory);
        if OpenClipboard(Some(cx.host_window)).is_ok() {
            // From here on the memory belongs to the clipboard.
            let _ = EmptyClipboard();
            let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(memory.0)));
            let _ = CloseClipboard();
        }
    }
}
