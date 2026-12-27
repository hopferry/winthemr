//! Using the dock without a mouse.
use super::*;

impl Dock {
    pub(super) fn enter_keyboard(&mut self, cx: &mut Cx) {
        if self.items.is_empty() || self.keys.is_some() { return; }
        self.keys = Some((0, running::foreground()));
        self.enter(cx);
        if let Some(w) = &self.window { w.set_focusable(true); crate::start::take_focus(w.hwnd); }
        self.select(cx, 0);
    }

    pub(super) fn select(&mut self, cx: &mut Cx, to: usize) {
        let Some((current, _)) = &mut self.keys else { return };
        *current = to;
        let sizes = self.row_sizes(&self.items);
        let rest = self.row(&sizes).rest();
        self.pointer.0 = rest[self.cell_of(to)].center() + (self.geometry.length - layout::length(&rest)) / 2.0;
        self.label = Some((to, Tween::new(1.0, 1.0, cx.now, Duration::ZERO, ease_out)));
        let item = &self.items[to];
        let state = match item.windows.len() { 0 => String::new(), 1 => ", running".into(), n => format!(", {n} windows") };
        if let Some(w) = &self.window { crate::apps::announce::announce(w.hwnd, &format!("{}{state}, {} of {}", item.name, to + 1, self.items.len())); }
        cx.redraw();
    }

    pub(super) fn key(&mut self, cx: &mut Cx, key: u16) {
        let Some((at, _)) = self.keys else { return };
        let last = self.items.len() - 1;
        match key {
            0x25 | 0x26 => self.select(cx, if at == 0 { last } else { at - 1 }),
            0x27 | 0x28 | 0x09 => self.select(cx, if at >= last { 0 } else { at + 1 }),
            0x24 => self.select(cx, 0),
            0x23 => self.select(cx, last),
            0x0D | 0x20 => { self.leave_keyboard(cx, self.items[at].windows.is_empty()); self.activate(cx, at); }
            0x5D | 0x79 => self.show_menu(cx, at),
            0x1B => self.leave_keyboard(cx, true),
            _ => {}
        }
    }

    pub(super) fn leave_keyboard(&mut self, cx: &mut Cx, give_back: bool) {
        let Some((_, before)) = self.keys.take() else { return };
        if let Some(w) = &self.window { w.set_focusable(false); }
        if give_back { running::focus(before); }
        self.inside = true; // so that `leave` really fades out
        self.leave(cx);
    }
}
