//! The mouse over the dock: magnifying, dragging icons and dropping files.
use super::*;

impl Dock {
    /// Slots in window coordinates, as they are drawn now.
    pub(super) fn slots(&self, now: Instant) -> Vec<Slot> {
        let sizes = self.row_sizes(&self.items);
        let row = self.row(&sizes);
        let x0 = (self.geometry.length - layout::length(&row.rest())) / 2.0;
        let mut slots = row.magnified(self.pointer.0 - x0, self.strength.value(now));
        slots.iter_mut().for_each(|s| s.start += x0);
        slots
    }

    pub(super) fn hovered(&self) -> Option<usize> {
        if let Some((i, _)) = self.keys { return Some(i); }
        if !self.inside { return None; }
        layout::hit(&self.slots(Instant::now()), self.geometry.spacing, self.pointer.0).and_then(|c| self.item_at(c))
    }

    pub(super) fn pointer_at(&mut self, cx: &mut Cx, x: f32, y: f32) {
        let (along, across) = self.geometry.locate(x, y);
        self.pointer = (along, across);
        if let (Some((index, px, py)), None) = (self.press, &self.drag) {
            if (x - px).hypot(y - py) > DRAG_START && self.items.get(index).is_some_and(|i| i.action != Action::None) {
                self.drag = Some(Drag { index, along, across, changed: false });
                self.label = None;
            }
        }
        if self.drag.is_some() { return self.drag_to(cx, along, across); }
        let g = &self.geometry;
        let grown = if self.inside { g.icon * (g.magnify - 1.0) } else { 0.0 };
        let half = self.panel / 2.0 + g.padding + grown;
        let inside = across <= g.thickness() + grown && (along - g.length / 2.0).abs() <= half;
        if inside { self.enter(cx); } else { self.leave(cx); }
        let hovered = self.hovered();
        if hovered != self.label.as_ref().map(|l| l.0) {
            if hovered.is_some() { crate::rules::announce("dockHover", None); }
            let shown = self.label.as_ref().map_or(0.0, |l| l.1.value(cx.now));
            let length = if self.calm { 0 } else { 140 };
            self.label = hovered.map(|i| (i, Tween::new(shown, 1.0, cx.now, Duration::from_millis(length), ease_out)));
            if let Some(w) = &self.window { w.set_cursor(if hovered.is_some() { Cursor::Hand } else { Cursor::Arrow }); }
        }
        cx.redraw();
    }

    pub(super) fn enter(&mut self, cx: &mut Cx) {
        self.hide_at = None;
        self.inside = true;
        self.go(cx, 1.0, 0.0);
    }

    pub(super) fn leave(&mut self, cx: &mut Cx) {
        if !std::mem::take(&mut self.inside) && self.strength.to == 0.0 { return; }
        self.label = None;
        self.go(cx, 0.0, self.hidden.to);
        if self.theme.theme.dock.auto_hide { self.hide_at = Some(cx.now + HIDE_DELAY); }
        cx.redraw();
    }

    pub(super) fn go(&mut self, cx: &mut Cx, strength: f32, hidden: f32) {
        let ms = |n| Duration::from_millis(if self.calm { 0 } else { n });
        if self.strength.to != strength { self.strength = Tween::new(self.strength.value(cx.now), strength, cx.now, ms(180), ease_out); }
        if self.hidden.to != hidden { self.hidden = Tween::new(self.hidden.value(cx.now), hidden, cx.now, ms(220), ease_out); }
    }

    pub(super) fn drag_to(&mut self, cx: &mut Cx, along: f32, across: f32) {
        // The pointer keeps the row still while something is carried over it.
        let slots = { self.strength = Tween::new(0.0, 0.0, cx.now, Duration::ZERO, ease_out); self.slots(cx.now) };
        let pinned = self.pins.len();
        let Some(drag) = &mut self.drag else { return };
        (drag.along, drag.across) = (along, across);
        let over = across < self.geometry.thickness() * 1.8;
        if over && drag.index < pinned {
            let to = slots.iter().take(pinned).enumerate().min_by(|a, b| (a.1.center() - along).abs().total_cmp(&(b.1.center() - along).abs())).map_or(0, |s| s.0);
            if to != drag.index {
                let item = self.pins.remove(drag.index);
                self.pins.insert(to, item);
                (drag.index, drag.changed) = (to, true);
                self.rebuild();
            }
        }
        cx.redraw();
    }

    pub(super) fn finish_drag(&mut self, cx: &mut Cx) {
        let Some(drag) = self.drag.take() else { return };
        let away = drag.across > self.geometry.thickness() * 1.8;
        if drag.index < self.pins.len() {
            if away { self.pins.remove(drag.index); }
            if away || drag.changed { self.save_pins(); }
        } else if !away {
            // A running app carried into the pinned part stays there.
            let slots = self.slots(cx.now);
            let to = layout::drop_index(&slots[..self.pins.len()], drag.along);
            if self.separator().is_none_or(|s| drag.along < slots[s].center()) {
                let item = &self.items[drag.index];
                self.pins.insert(to, LaunchItem { name: item.name.clone(), icon: None, action: item.action.clone() });
                self.save_pins();
            }
        }
        self.changed(cx);
        self.leave(cx);
    }

    pub(super) fn dropped(&mut self, cx: &mut Cx, message: DropMessage) {
        let Some(window) = &self.window else { return };
        let (scale, origin) = (window.scale(), window.rect());
        let mut index_at = |x: i32, y: i32| {
            let (along, _) = self.geometry.locate((x - origin.x) as f32 / scale, (y - origin.y) as f32 / scale);
            let slots = self.slots(cx.now);
            let index = layout::drop_index(&slots[..self.pins.len()], along);
            let mark = match (slots.get(index), index) {
                (Some(s), _) => s.start - self.geometry.spacing / 2.0,
                (None, 0) => self.geometry.length / 2.0,
                (None, i) => slots[i - 1].start + slots[i - 1].size + self.geometry.spacing / 2.0,
            };
            self.drop_mark = Some(mark);
            index
        };
        match message {
            DropMessage::Over(x, y) => { index_at(x, y); self.hide_at = None; self.go(cx, 0.0, 0.0); }
            DropMessage::Left => { self.drop_mark = None; if self.theme.theme.dock.auto_hide { self.hide_at = Some(cx.now + HIDE_DELAY); } }
            DropMessage::Files(files, x, y) => {
                let index = index_at(x, y);
                self.drop_mark = None;
                for file in files.into_iter().rev() {
                    let pin = match installed::find(&self.apps, &file) {
                        Some(app) => items::pin_for(app),
                        None => LaunchItem { name: file_name(&file), icon: None, action: Action::Open { target: file } },
                    };
                    self.pins.insert(index.min(self.pins.len()), pin);
                }
                self.save_pins();
                self.changed(cx);
            }
        }
        cx.redraw();
    }
}
