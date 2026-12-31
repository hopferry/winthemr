//! Living wallpapers: scenes behind the desktop icons. See README.md.
//!
//! [`Theatre`] belongs to the wallpapers. It keeps one [`show::Show`] per
//! scene, also when several monitors show it, moves them on and takes the
//! pointer to them. A [`wall::SceneWall`] draws one on one monitor.
mod art;
mod cards;
mod hand;
mod memory;
mod script;
mod show;
mod wall;

use crate::{apps, render::*, rules, runtime, sources::audio::Ear, widgets::{self, icons::DesktopIcons, script::{Fetched, Wish}}, wallpaper::Source};
use hand::{Hand, Moved};
use show::{Life, Show};
use std::{any::Any, cell::RefCell, rc::Rc};
use wall::{Layout, SceneWall};
use winthemr_theme::{scene::Scene, Action};

/// The component that owns the scenes; messages for them go there.
pub const OWNER: &str = "wallpaper";

/// A scene on one monitor.
pub struct Seat {
    show: Rc<RefCell<Show>>,
    art: Rc<RefCell<art::Art>>,
    monitor: usize,
    rect: RectI,
    scale: f32,
    layout: Layout,
    awake: bool,
}
impl Seat {
    /// Screen pixels to stage units.
    fn to_stage(&self, at: (i32, i32)) -> (f32, f32) { self.layout.to_stage(((at.0 - self.rect.x) as f32 / self.scale, (at.1 - self.rect.y) as f32 / self.scale)) }
    fn hit(&self, at: (f32, f32)) -> Option<u32> {
        let (show, art) = (self.show.borrow(), self.art.borrow());
        let actors = &show.stage.scene.actors;
        show.hit(at, |v, u, w| art.is_solid(&actors[v.actor].look, v.cell, u, w))
    }
}

/// One scene of the theme with everything that belongs to it.
struct Act { slot: usize, scene: Scene, theme: String, show: Rc<RefCell<Show>> }

#[derive(Default)]
pub struct Theatre {
    acts: Vec<Act>,
    seats: Vec<Seat>,
    hand: Hand,
    icons: Option<Rc<RefCell<apps::Icons>>>,
    /// The person has just allowed a script something.
    allowed: bool,
}

impl Theatre {
    /// The screens are built again. Scenes that stay go on where they were.
    pub fn clear(&mut self) { self.seats.clear(); self.hand.stop(); }
    /// Call when all screens are there: forgets scenes nobody shows.
    pub fn tidy(&mut self) {
        let seats = &self.seats;
        self.acts.retain(|a| seats.iter().any(|s| Rc::ptr_eq(&s.show, &a.show)));
        if self.acts.is_empty() { self.icons = None; }
    }

    /// A scene for one monitor. `slot` is its number in the theme.
    pub fn wall(&mut self, cx: &Cx, slot: usize, scene: &Scene, monitor: usize, m: &Monitor) -> Box<dyn Source> {
        let id = &cx.theme.theme.meta.id;
        let place = self.acts.iter().position(|a| a.slot == slot && a.theme == *id);
        let show = match place.map(|i| &self.acts[i]) {
            Some(a) if a.scene == *scene && !self.allowed => a.show.clone(),
            _ => {
                let life = Life { names: widgets::system_names(), notebook: memory::Notebook::new(&if slot == 0 { id.clone() } else { format!("{id}.{slot}") }), script: load_script(cx, scene),
                    seed: runtime::state::unix_now() as u32 ^ (slot as u32) << 24 };
                // The old one writes down what it knows before the new one reads it.
                if let Some(i) = place { self.acts[i].show.borrow_mut().close_notebook(); }
                let mut show = Show::new(scene, &cx.theme, Some(life));
                if let Some(i) = place { show.go_on_from(&self.acts.remove(i).show.borrow()); }
                let show = Rc::new(RefCell::new(show));
                self.acts.push(Act { slot, scene: scene.clone(), theme: id.clone(), show: show.clone() });
                show
            }
        };
        let art = self.seats.iter().find(|s| Rc::ptr_eq(&s.show, &show)).map(|s| s.art.clone()).unwrap_or_default();
        if show.borrow().has_launcher() { self.icons.get_or_insert_with(|| Rc::new(RefCell::new(apps::Icons::new(OWNER)))).borrow_mut().attach(cx); }
        let layout = Layout::new(&show.borrow().stage.scene, (m.rect.w as f32 / m.scale, m.rect.h as f32 / m.scale), m.scale);
        self.seats.push(Seat { show: show.clone(), art: art.clone(), monitor, rect: m.rect, scale: m.scale, layout, awake: false });
        Box::new(SceneWall::new(show, art, self.icons.clone(), &cx.theme))
    }

    /// Moves every scene that can be seen on. Call before drawing.
    pub fn frame(&mut self, cx: &mut Cx, ear: Option<&Ear>, settling: bool) -> Wake {
        if self.seats.is_empty() { return Wake::Idle; }
        for s in &mut self.seats { s.awake = settling || !(cx.hidden(s.monitor) || cx.saving()); }
        let playable = self.seats.iter().any(|s| s.awake && s.show.borrow().is_playable());
        let mut wake = if playable { self.hand.look(cx, &self.seats) } else { self.hand.sleep(); Wake::Idle };
        let theme = cx.theme.clone();
        for (i, act) in self.acts.iter().enumerate() {
            let mut show = act.show.borrow_mut();
            if !self.seats.iter().any(|s| s.awake && Rc::ptr_eq(&s.show, &act.show)) { show.pause(); continue; }
            show.resume();
            show.bands = ear.map(Ear::bands);
            show.update(cx.now, &theme, ear.map_or(0.0, Ear::loudness));
            for wish in show.script().map(script::SceneScript::wishes).unwrap_or_default() {
                match wish {
                    Wish::Media(command) => cx.run(&Action::Media { command }),
                    Wish::Open(target) => cx.run(&Action::Open { target }),
                    Wish::Copy(text) => widgets::copy_text(cx, &text),
                    Wish::Fetch { url, callback } => widgets::script::fetch(&cx.poster, OWNER, i.to_string(), url, callback, cx.theme.trusted),
                }
            }
            if let Some(at) = show.write_memory(cx.now) { wake = wake.or(Wake::At(at)); }
        }
        wake
    }

    /// Returns true when the wallpapers have to be built again.
    pub fn on_message(&mut self, cx: &mut Cx, message: Box<dyn Any + Send>) -> bool {
        cx.redraw();
        let message = match message.downcast::<rules::Orders>() {
            Ok(m) => {
                if let Some(a) = self.acts.iter().find(|a| a.show.borrow().rules_id() == Some(m.set)) { a.show.borrow_mut().receive(m.orders); }
                return false;
            }
            Err(other) => other,
        };
        let message = match message.downcast::<apps::IconLoaded>() {
            Ok(icon) => {
                if let Some(i) = &self.icons { i.borrow_mut().loaded(*icon); }
                for a in &self.acts { a.show.borrow_mut().icons_changed(); }
                return false;
            }
            Err(other) => other,
        };
        let message = match message.downcast::<DesktopIcons>() { Ok(found) => { self.hand.found_icons(found.0); return false; } Err(other) => other };
        let message = match message.downcast::<Fetched>() {
            Ok(f) => {
                if let Some(a) = f.owner.parse().ok().and_then(|i: usize| self.acts.get(i)) { a.show.borrow_mut().fetched(f.callback, f.body); }
                return false;
            }
            Err(other) => other,
        };
        if message.is::<rules::Changed>() { for a in &self.acts { a.show.borrow_mut().values_changed(); } }
        if let Some(answer) = message.downcast_ref::<crate::trust::Answer>() { self.allowed = answer.allowed; return answer.allowed; }
        debug_assert!(message.is::<Moved>() || message.is::<rules::Changed>());
        false
    }

    /// Returns whether the window was one of ours.
    pub fn on_window(&mut self, cx: &mut Cx, window: WindowId, event: &WindowEvent) -> bool {
        let ours = self.hand.owns(window);
        if ours { self.hand.on_window(cx, &self.seats, event); }
        ours
    }
    /// Something is in the hand, so frames have to follow it.
    pub fn is_holding(&self) -> bool { self.hand.is_holding() }
    pub fn built(&mut self) { self.allowed = false; }
}

fn load_script(cx: &Cx, scene: &Scene) -> Option<script::SceneScript> {
    let source = scene.script.as_deref().filter(|s| !s.trim().is_empty())?;
    let allowed = widgets::script::granted(cx, OWNER, "The wallpaper", source, &scene.permissions);
    script::SceneScript::new(&format!("the scene in {}", cx.theme.theme.meta.name), source, &allowed).inspect_err(|e| crate::log!("scene script: {e}")).ok()
}

/// A picture of a scene that is already going, for galleries.
pub fn picture(scene: &Scene, theme: &ThemeCtx) -> Box<dyn Source> {
    let mut show = Show::new(scene, theme, None);
    show.warm_up(12.0);
    Box::new(SceneWall::new(Rc::new(RefCell::new(show)), Default::default(), None, theme))
}
