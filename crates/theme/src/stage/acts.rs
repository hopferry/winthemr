//! Carries out what rules and scripts ask of the stage.
use super::{body::{Doing, Speech, Tween, SPAWNED}, sparks, within, PageChange, Stage, MOST_BODIES};
use crate::{rules::Happening, scene::{Do, Look}};

impl Stage {
    /// The copies a name means. If the name fits the one that set the rule off,
    /// only that one is meant; an empty name or "this" always is.
    pub fn who_is(&self, name: &str, by: &[String]) -> Vec<u32> {
        if let Some(uid) = name.strip_prefix('#').and_then(|n| n.parse().ok()) { return vec![uid]; }
        let own = by.last().and_then(|n| n.strip_prefix('#')).and_then(|n| n.parse::<u32>().ok());
        if let Some(uid) = own.filter(|_| name.is_empty() || name == "this" || by.iter().any(|n| n == name)) { return vec![uid]; }
        self.bodies.iter().filter(|b| self.means(name, b.actor)).map(|b| b.uid).collect()
    }

    /// `false` when this is somebody else's job: sounds, music, opening things.
    pub fn carry_out(&mut self, what: &Do, by: &[String]) -> bool {
        let named = match what {
            Do::Animate { actor, .. } | Do::MoveTo { actor, .. } | Do::Tween { actor, .. } | Do::Show { actor } | Do::Hide { actor } | Do::Remove { actor } | Do::Say { actor, .. } | Do::Burst { actor, .. } => self.who_is(actor, by),
            _ => vec![],
        };
        let scene = self.scene.clone();
        for uid in named {
            let Some(b) = self.bodies.iter_mut().find(|b| b.uid == uid) else { continue };
            let a = &scene.actors[b.actor];
            match what {
                Do::Animate { animation, .. } => if let Look::Sprite { animations, .. } = &a.look { b.wake_up(); b.play(animation, animations); },
                Do::MoveTo { x, y, seconds, ease, .. } => {
                    // Not out of somebody's hand.
                    if b.is_in_hand() { continue; }
                    let to = (within(*x, -40_000.0, 40_000.0, b.x), within(*y, -40_000.0, 40_000.0, b.y));
                    let seconds = within(*seconds, 0.0, 3600.0, 1.0);
                    b.wake_up();
                    (b.goal, b.vx, b.vy) = (None, 0.0, 0.0);
                    if !matches!(a.look, Look::Layers { .. }) && (to.0 - b.x).abs() > b.width * 0.1 { b.left = to.0 < b.x; }
                    b.gait = ((to.0 - b.x).hypot(to.1 - b.y) / seconds.max(0.1)).max(1.0);
                    b.doing = Doing::Going { from: (b.x, b.y), to, at: 0.0, seconds: seconds.max(0.001), ease: ease.clone(), back: false };
                }
                Do::Tween { property, to, seconds, ease, .. } => {
                    let to = match property.as_str() { "opacity" => within(*to, 0.0, 1.0, 1.0), "width" | "height" => within(*to, 1.0, 16_384.0, 1.0), _ => within(*to, -40_000.0, 40_000.0, 0.0) };
                    let Some(from) = b.property(property).map(|v| *v) else { continue };
                    b.tweens.retain(|t| t.property != *property);
                    b.tweens.push(Tween { property: property.clone(), from, to, at: 0.0, seconds: within(*seconds, 0.001, 3600.0, 1.0), ease: ease.clone() });
                }
                Do::Show { .. } => b.shown = true,
                Do::Hide { .. } => b.shown = false,
                Do::Remove { .. } => { b.leaving.get_or_insert(0.0); }
                Do::Say { text, seconds, .. } => {
                    let text: String = text.trim().chars().take(240).collect();
                    b.speech = (!text.is_empty()).then(|| Speech { text, at: 0.0, seconds: within(*seconds, 0.5, 600.0, 3.0) });
                }
                Do::Burst { style, colors, .. } => {
                    let (at, size) = ((b.x, b.y - b.lift), b.width.max(b.height));
                    sparks::burst(&mut self.sparks, &mut self.dice, style, colors, at, size);
                }
                _ => {}
            }
        }
        match what {
            Do::Spawn { actor, at_pointer, limit } => self.spawn(actor, *at_pointer, *limit),
            Do::Page { page } => self.open_page(page),
            Do::Animate { .. } | Do::MoveTo { .. } | Do::Tween { .. } | Do::Show { .. } | Do::Hide { .. } | Do::Remove { .. } | Do::Say { .. } | Do::Burst { .. } | Do::Nothing => {}
            Do::Sound { .. } | Do::Music { .. } | Do::Set { .. } | Do::Add { .. } | Do::Signal { .. } | Do::Act { .. } => return false,
        }
        true
    }

    fn spawn(&mut self, name: &str, at_pointer: bool, limit: u32) {
        let Some(actor) = self.names.get(name).and_then(|l| l.first().copied()) else { return };
        if self.bodies.len() >= MOST_BODIES || self.bodies.iter().filter(|b| b.actor == actor).count() >= limit as usize { return; }
        let a = &self.scene.actors[actor];
        let half = a.height / 2.0;
        let at = match self.pointer.filter(|_| at_pointer) {
            Some((x, y)) => (x, y + half),
            None if self.homes[actor].is_some() => self.free_place(actor),
            None => (a.x, a.y),
        };
        self.add(actor, SPAWNED, at, true);
    }

    /// A page by name, or "next" and "previous".
    pub fn open_page(&mut self, page: &str) {
        let pages = &self.scene.pages;
        let now = pages.iter().position(|p| *p == self.page).unwrap_or(0);
        let to = match page {
            _ if pages.is_empty() => return,
            "next" => (now + 1) % pages.len(),
            "previous" => (now + pages.len() - 1) % pages.len(),
            name => match pages.iter().position(|p| p == name) { Some(i) => i, None => return },
        };
        if to == now { return; }
        let forward = match page { "next" => true, "previous" => false, _ => to > now };
        let name = pages[to].clone();
        self.cancel();
        self.hover(None);
        let from = std::mem::replace(&mut self.page, name.clone());
        self.page_change = (self.scene.page_change != "none").then_some(PageChange { from, at: 0.0, forward });
        self.tell(Happening::PageOpened { page: name });
    }
}
