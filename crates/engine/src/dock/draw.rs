//! One frame of the dock: moves everything on and says when to draw again.
use super::*;

impl Dock {
    /// How strongly an icon that wants attention glows: it pulses for a few
    /// seconds and then stays lit, so nothing has to be drawn for hours.
    pub(super) fn pulse(&self, now: Instant, since: Instant) -> f32 {
        let t = now.saturating_duration_since(since).as_secs_f32();
        if self.calm || t > PULSE_SECONDS { 1.0 } else { (0.5 - 0.5 * (t * std::f32::consts::TAU / 1.5).cos()).min(0.999) }
    }

    /// Glass has to follow a moving wallpaper. Looks again only for as long as
    /// the last looks found something new.
    pub(super) fn follow_wallpaper(&mut self, cx: &Cx) -> Wake {
        if !matches!(self.theme.theme.dock.background, Fill::Glass { .. }) { return Wake::Idle; }
        let version = cx.gfx.backdrops.version();
        if std::mem::replace(&mut self.backdrop, version) != version { self.looks = 2; self.look_at = Some(cx.now + LOOK_AGAIN); }
        else if self.look_at.is_some_and(|t| cx.now >= t) {
            self.looks -= 1;
            self.look_at = (self.looks > 0).then(|| cx.now + LOOK_AGAIN);
        }
        self.look_at.map_or(Wake::Idle, Wake::At)
    }

    pub(super) fn draw(&mut self, cx: &mut Cx) -> Wake {
        let now = cx.now;
        let dt = now.saturating_duration_since(self.last_frame).as_secs_f32().min(0.05);
        self.last_frame = now;
        let mut wake = Wake::Idle;

        if self.hide_at.is_some_and(|t| now >= t) { self.hide_at = None; self.go(cx, 0.0, 1.0); }
        if let Some(t) = self.hide_at { wake = Wake::At(t); }
        // First show of an auto-hiding dock: let the user see it, then hide.
        if self.theme.theme.dock.auto_hide && !self.inside && self.keys.is_none() && self.hidden.to == 0.0 && self.hide_at.is_none() && self.drop_mark.is_none() {
            self.hide_at = Some(now + HIDE_DELAY * 2);
            wake = Wake::At(now + HIDE_DELAY * 2);
        }

        let settle = (-14.0 * dt).exp();
        for motion in self.motions.values_mut() {
            motion.offset *= settle;
            motion.grow = 1.0 - (1.0 - motion.grow) * settle;
        }
        self.motions.retain(|_, m| m.offset.abs() > 0.3 || m.grow < 0.99);
        let sizes = self.row_sizes(&self.items);
        let rest = layout::length(&self.row(&sizes).rest());
        self.panel = if (self.panel - rest).abs() < 0.3 { rest } else { rest + (self.panel - rest) * settle };
        self.bounces.retain(|_, t| now.duration_since(*t).as_secs_f32() < BOUNCE * 3.0);

        let slots = self.slots(now);
        let stretch = layout::length(&slots) - rest;
        let (hidden, strength) = (self.hidden.value(now), self.strength.value(now));
        let moving = !self.motions.is_empty() || self.panel != rest || !self.bounces.is_empty() || !self.strength.done(now) || !self.hidden.done(now)
            || self.label.as_ref().is_some_and(|l| !l.1.done(now));
        if moving { wake = Wake::Smooth; } else if self.flashing.values().any(|t| self.pulse(now, *t) != 1.0) { wake = wake.or(Wake::Frame); }

        let first = slots.first().map_or(0.0, |s| s.start);
        let start = first - self.geometry.padding + (rest - self.panel) / 2.0;
        let panel = (start, self.panel + stretch + 2.0 * self.geometry.padding);
        let cells = slots.iter().enumerate().map(|(c, slot)| {
            let index = self.item_at(c);
            let item = index.map(|i| &self.items[i]);
            let motion = item.and_then(|i| self.motions.get(&i.key));
            let lift = item.and_then(|i| self.bounces.get(&i.key)).map_or(0.0, |t| {
                let t = now.duration_since(*t).as_secs_f32() / BOUNCE;
                (t.fract() * std::f32::consts::PI).sin() * self.geometry.icon * 0.3 / (1.0 + t.floor())
            });
            Cell { slot: Slot { start: slot.start + motion.map_or(0.0, |m| m.offset), ..*slot }, item, grow: motion.map_or(1.0, |m| m.grow), lift,
                flash: item.and_then(|i| i.windows.iter().find_map(|w| self.flashing.get(w))).map_or(0.0, |t| self.pulse(now, *t)),
                active: item.is_some_and(|i| i.windows.contains(&self.front)), dragged: index.is_some() && index == self.drag.as_ref().map(|d| d.index) }
        }).collect();
        let label = self.label.as_ref().filter(|_| self.theme.theme.dock.labels && self.drag.is_none())
            .and_then(|(i, t)| Some((slots.get(self.cell_of(*i))?.center(), self.items.get(*i)?.name.as_str(), t.value(now))));
        let ghost = self.drag.as_ref().and_then(|d| Some((d.along, d.across, self.items.get(d.index)?)));
        let scene = Scene { cells, panel, label, mark: self.drop_mark, ghost };

        let Some(window) = &self.window else { return Wake::Idle };
        let (dx, dy) = self.geometry.slide(hidden);
        window.set_offset(dx, dy);
        let (geometry, dock) = (self.geometry, &self.theme.theme.dock);
        // Fully hidden: nothing to draw until the pointer comes back.
        if hidden < 1.0 {
            let icons = &mut *self.icons.borrow_mut();
            if let Err(e) = window.paint(&self.theme, None, |p| view::paint(p, &geometry, dock, &scene, icons)) { crate::log!("dock: {e:#}"); }
        }
        drop(scene);

        let scale = window.scale();
        let g = &self.geometry;
        let area = if hidden > 0.5 { g.rect(panel.0, panel.1, 0.0, 2.0) }
            else if strength > 0.0 || self.drag.is_some() || self.label.is_some() || !self.bounces.is_empty() { let (w, h) = g.size(); RectF::new(0.0, 0.0, w, h) }
            else { g.rect(panel.0, panel.1, 0.0, g.thickness()) };
        self.set_region(RectI::new((area.x * scale).floor() as i32, (area.y * scale).floor() as i32, (area.w * scale).ceil() as i32, (area.h * scale).ceil() as i32));
        wake.or(self.follow_wallpaper(cx))
    }
}
