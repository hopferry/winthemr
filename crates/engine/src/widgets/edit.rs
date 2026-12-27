//! Arranging widgets on the real desktop: drag to move, drag a corner to
//! resize, with guides that snap to the screen and to other widgets.
use super::{place::{move_to, place}, Item};
use crate::render::{with_alpha, Cx, Monitor, Painter, RectF, RectI, Shape, SurfaceWindow, WindowOptions, Z};
use windows::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MENU}, WindowsAndMessaging::GetCursorPos}};
use winthemr_theme::{Fill, TextStyle, Widget};

/// Distance in DIPs at which an edge jumps to a guide.
const SNAP: f32 = 8.0;
/// Space kept from the screen edge when snapping to it.
const MARGIN: f32 = 24.0;
const HANDLE: f32 = 14.0;

struct Drag { index: usize, scaling: bool, mouse: (i32, i32), before: Widget, moved: bool }

#[derive(Default)]
pub struct Edit { pub selected: Option<usize>, drag: Option<Drag>, guides: Option<[SurfaceWindow; 2]>, pub done: Option<SurfaceWindow> }

impl Edit {
    pub fn start(cx: &mut Cx) -> Self {
        let mut edit = Self::default();
        let m = cx.monitors[0].clone();
        let (w, h) = (300.0, 44.0);
        let rect = RectI::new(m.work.x + (m.work.w - (w * m.scale) as i32) / 2, m.work.y + (18.0 * m.scale) as i32, (w * m.scale) as i32, (h * m.scale) as i32);
        if let Ok(window) = cx.create_window(&WindowOptions { name: "WinThemr Edit", rect, z: Z::Top, ..Default::default() }) {
            let _ = window.paint(&cx.theme, None, |p| {
                let area = RectF::new(1.0, 1.0, w - 2.0, h - 2.0);
                p.fill_color(&Shape::Round(area, h), with_alpha(p.theme.color("$bg"), 0.94));
                p.stroke_color(&Shape::Round(area, h), with_alpha(p.theme.color("$accent"), 0.7), 1.0);
                let text = |bold: bool, color: &str, align: &str| TextStyle { size: 14.0, weight: if bold { 600 } else { 400 }, align: align.into(), fill: Fill::Solid { color: color.into() }, ..Default::default() };
                p.text("Drag widgets where you like", RectF::new(20.0, 0.0, 200.0, h), &text(false, "$text", "left"));
                let button = RectF::new(w - 78.0, 7.0, 70.0, h - 14.0);
                p.fill_color(&Shape::Round(button, h), p.theme.color("$accent"));
                let light = p.theme.rgba("$accent").contrast(p.theme.rgba("#FFFFFF")) < 3.0;
                p.text("Done", button, &text(true, if light { "#101214" } else { "#FFFFFF" }, "center"));
            });
            window.show();
            edit.done = Some(window);
        }
        edit
    }

    /// `at` is in the widget's own coordinates.
    pub fn press(&mut self, items: &[Item], index: usize, at: (f32, f32)) {
        self.selected = Some(index);
        let w = &items[index].widget;
        if w.locked { return; }
        let near = HANDLE / w.scale;
        let scaling = (at.0 < near || at.0 > w.width - near) && (at.1 < near || at.1 > w.height - near);
        self.drag = Some(Drag { index, scaling, mouse: cursor(), before: w.clone(), moved: false });
    }

    /// Follows the mouse. Returns the widget that changed.
    pub fn motion(&mut self, cx: &mut Cx, items: &mut [Item]) -> Option<usize> {
        let drag = self.drag.as_mut()?;
        let index = drag.index;
        let monitor = cx.monitors.get(items[index].monitor)?.clone();
        let screen = monitor.rect.to_dips(monitor.scale);
        let screen = (screen.w, screen.h);
        let now = cursor();
        let (dx, dy) = ((now.0 - drag.mouse.0) as f32 / monitor.scale, (now.1 - drag.mouse.1) as f32 / monitor.scale);
        if !drag.moved && dx.abs() + dy.abs() < 3.0 { return None; }
        drag.moved = true;
        let old = place(&drag.before, screen);
        let mut w = drag.before.clone();
        let mut lines = (None, None);
        if drag.scaling {
            // Resizing keeps the centre; the distance from it is the new size.
            let (cx, cy) = old.center();
            let start = ((drag.mouse.0 - monitor.rect.x) as f32 / monitor.scale - cx).hypot((drag.mouse.1 - monitor.rect.y) as f32 / monitor.scale - cy);
            let end = ((now.0 - monitor.rect.x) as f32 / monitor.scale - cx).hypot((now.1 - monitor.rect.y) as f32 / monitor.scale - cy);
            w.scale = ((drag.before.scale * end / start.max(1.0)).clamp(0.25, 6.0) * 100.0).round() / 100.0;
            let (nw, nh) = (w.width * w.scale, w.height * w.scale);
            move_to(&mut w, screen, cx - nw / 2.0, cy - nh / 2.0);
        } else {
            let mut to = old.offset(dx, dy);
            // Alt switches snapping off for fine placement.
            if unsafe { GetAsyncKeyState(i32::from(VK_MENU.0)) } >= 0 {
                let others: Vec<_> = items.iter().enumerate().filter(|(i, o)| *i != index && o.monitor == items[index].monitor && !o.gone).map(|(_, o)| place(&o.widget, screen)).collect();
                let s = snap(to, screen, &others);
                to = to.offset(s.dx, s.dy);
                lines = (s.x, s.y);
            }
            // Always leave enough on screen to grab it again.
            let (x, y) = (to.x.clamp(30.0 - to.w, screen.0 - 30.0), to.y.clamp(30.0 - to.h, screen.1 - 30.0));
            move_to(&mut w, screen, x, y);
        }
        items[index].widget = w;
        self.show_guides(cx, &monitor, lines);
        Some(index)
    }

    /// Returns the widget that was moved, once.
    pub fn release(&mut self) -> Option<usize> {
        self.guides = None;
        self.drag.take().filter(|d| d.moved).map(|d| d.index)
    }

    /// Guides are two thin windows, not a full-screen one.
    fn show_guides(&mut self, cx: &mut Cx, m: &Monitor, lines: (Option<f32>, Option<f32>)) {
        if self.guides.is_none() {
            let mut line = |rect: RectI| -> Option<SurfaceWindow> {
                let w = cx.create_window(&WindowOptions { name: "WinThemr Guide", rect, z: Z::Top, click_through: true, ..Default::default() }).ok()?;
                let _ = w.paint(&cx.theme, None, |p| p.fill_color(&Shape::Rect(RectF::new(0.0, 0.0, 1e5, 1e5)), with_alpha(p.theme.color("$accent"), 0.9)));
                Some(w)
            };
            let thick = (1.5 * m.scale).round().max(1.0) as i32;
            if let (Some(a), Some(b)) = (line(RectI { w: thick, ..m.rect }), line(RectI { h: thick, ..m.rect })) { self.guides = Some([a, b]); }
        }
        let Some([v, h]) = &self.guides else { return };
        match lines.0 { Some(x) => { v.set_rect(RectI { x: m.rect.x + (x * m.scale) as i32, ..v.rect() }); if !v.is_visible() { v.show(); } } None => v.hide() }
        match lines.1 { Some(y) => { h.set_rect(RectI { y: m.rect.y + (y * m.scale) as i32, ..h.rect() }); if !h.is_visible() { h.show(); } } None => h.hide() }
    }

    /// The frame around a widget, in the widget's own coordinates.
    pub fn outline(&self, p: &Painter, w: &Widget, index: usize) {
        let k = 1.0 / w.scale;
        let area = RectF::new(0.0, 0.0, w.width, w.height);
        let accent = p.theme.color("$accent");
        let chosen = self.selected == Some(index);
        // A nearly invisible fill makes the whole box easy to grab.
        p.fill_color(&Shape::Round(area, 6.0 * k), with_alpha(accent, if chosen { 0.10 } else { 0.04 }));
        p.stroke_color(&Shape::Round(area, 6.0 * k), with_alpha(accent, if chosen { 1.0 } else { 0.45 }), if chosen { 1.6 * k } else { k });
        if !chosen || w.locked { return; }
        let s = 9.0 * k;
        for (x, y) in [(0.0, 0.0), (w.width - s, 0.0), (0.0, w.height - s), (w.width - s, w.height - s)] {
            let dot = Shape::Ellipse(RectF::new(x, y, s, s));
            p.fill_color(&dot, p.theme.color("#FFFFFF"));
            p.stroke_color(&dot, accent, 1.6 * k);
        }
    }
}

fn cursor() -> (i32, i32) { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } (p.x, p.y) }

#[derive(Debug, Default, PartialEq)]
struct Snap { dx: f32, dy: f32, x: Option<f32>, y: Option<f32> }

fn snap(b: RectF, screen: (f32, f32), others: &[RectF]) -> Snap {
    // Along one axis: the box's edges and middle against every guide.
    let axis = |start: f32, size: f32, guides: Vec<f32>| -> (f32, Option<f32>) {
        let mut best = (SNAP, None);
        for guide in guides {
            for point in [start, start + size / 2.0, start + size] {
                let d = guide - point;
                if d.abs() < best.0 { best = (d.abs(), Some((d, guide))); }
            }
        }
        best.1.map_or((0.0, None), |(d, guide)| (d, Some(guide)))
    };
    let mut xs = vec![MARGIN, screen.0 / 2.0, screen.0 - MARGIN];
    let mut ys = vec![MARGIN, screen.1 / 2.0, screen.1 - MARGIN];
    for o in others { xs.extend([o.x, o.x + o.w / 2.0, o.right()]); ys.extend([o.y, o.y + o.h / 2.0, o.bottom()]); }
    let ((dx, x), (dy, y)) = (axis(b.x, b.w, xs), axis(b.y, b.h, ys));
    Snap { dx, dy, x, y }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snaps_to_the_middle_and_to_neighbours() {
        let s = snap(RectF::new(497.0, 300.0, 200.0, 50.0), (1200.0, 800.0), &[]);
        assert_eq!((s.dx, s.x), (3.0, Some(600.0)));
        assert_eq!((s.dy, s.y), (0.0, None));
        let s = snap(RectF::new(105.0, 300.0, 200.0, 50.0), (1200.0, 800.0), &[RectF::new(100.0, 500.0, 80.0, 80.0)]);
        assert_eq!((s.dx, s.x), (-5.0, Some(100.0)));
    }
}
