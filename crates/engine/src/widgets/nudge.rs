//! Moves desktop widgets off the icons when a theme was made for a different
//! screen: the shortest way to a free place, a little smaller if necessary.
//! Where there is no room, the widget stays where the theme wants it.
use super::place::{move_to, place};
use crate::render::RectF;
use winthemr_theme::Widget;

const GAP: f32 = 8.0;

/// `busy` are the other widgets. All rectangles are in DIPs on this monitor;
/// `free` is the part of it without the taskbar.
pub fn nudge(w: &mut Widget, screen: (f32, f32), free: RectF, icons: &[RectF], busy: &[RectF]) {
    let wanted = place(w, screen);
    if !icons.iter().any(|i| overlap(i, &wanted)) { return; }
    // A widget as large as the desktop is meant to be behind everything.
    if wanted.w > free.w * 0.7 && wanted.h > free.h * 0.7 { return; }
    let scale = w.scale;
    for smaller in [1.0, 0.85, 0.7] {
        w.scale = scale * smaller;
        let size = place(w, screen);
        let (x, y) = (wanted.x + (wanted.w - size.w) / 2.0, wanted.y + (wanted.h - size.h) / 2.0);
        if let Some((x, y)) = nearest(RectF::new(x, y, size.w, size.h), free, icons, busy) { return move_to(w, screen, x, y); }
    }
    w.scale = scale;
}

/// The best place always touches something or keeps one coordinate, so only
/// those need a look.
fn nearest(r: RectF, free: RectF, icons: &[RectF], busy: &[RectF]) -> Option<(f32, f32)> {
    let all = || icons.iter().chain(busy);
    let mut xs: Vec<f32> = [r.x, free.x + GAP, free.right() - r.w - GAP].into_iter().chain(all().flat_map(|o| [o.right() + GAP, o.x - r.w - GAP])).collect();
    let mut ys: Vec<f32> = [r.y, free.y + GAP, free.bottom() - r.h - GAP].into_iter().chain(all().flat_map(|o| [o.bottom() + GAP, o.y - r.h - GAP])).collect();
    for (list, low, high) in [(&mut xs, free.x, free.right() - r.w), (&mut ys, free.y, free.bottom() - r.h)] {
        list.retain(|v| *v >= low && *v <= high);
        list.sort_by(f32::total_cmp);
        list.dedup_by(|a, b| (*a - *b).abs() < 0.5);
    }
    let far = |x: f32, y: f32| (x - r.x).hypot(y - r.y);
    let mut best: Option<(f32, f32)> = None;
    for &x in &xs {
        for &y in &ys {
            if best.is_some_and(|b| far(b.0, b.1) <= far(x, y)) { continue; }
            let here = RectF::new(x, y, r.w, r.h);
            if !all().any(|o| overlap(o, &here)) { best = Some((x, y)); }
        }
    }
    best
}

fn overlap(a: &RectF, b: &RectF) -> bool { a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom() }

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: (f32, f32) = (1024.0, 768.0);
    const FREE: RectF = RectF { x: 0.0, y: 0.0, w: 1024.0, h: 720.0 };
    fn column() -> Vec<RectF> { (0..6).map(|i| RectF::new(0.0, 100.0 * i as f32, 76.0, 88.0)).collect() }
    fn widget(x: f32, y: f32, width: f32, height: f32) -> Widget { Widget { x, y, width, height, ..Default::default() } }

    #[test]
    fn moves_beside_the_icons_by_the_shortest_way() {
        let mut w = widget(40.0, 40.0, 300.0, 300.0);
        nudge(&mut w, SCREEN, FREE, &column(), &[]);
        assert_eq!((w.x, w.y, w.scale), (84.0, 40.0, 1.0));
    }
    #[test]
    fn keeps_clear_of_other_widgets() {
        let mut w = widget(40.0, 40.0, 300.0, 300.0);
        let other = RectF::new(200.0, 0.0, 300.0, 360.0);
        nudge(&mut w, SCREEN, FREE, &column(), &[other]);
        let now = place(&w, SCREEN);
        assert!(!overlap(&now, &other) && !column().iter().any(|i| overlap(i, &now)));
    }
    #[test]
    fn shrinks_when_only_that_helps() {
        let mut w = widget(40.0, 10.0, 1000.0, 300.0);
        nudge(&mut w, SCREEN, FREE, &column(), &[]);
        assert_eq!(w.scale, 0.85);
    }
    #[test]
    fn stays_put_without_icons_below_or_room() {
        let mut w = widget(500.0, 40.0, 300.0, 300.0);
        nudge(&mut w, SCREEN, FREE, &column(), &[]);
        assert_eq!((w.x, w.y), (500.0, 40.0));
        let mut w = widget(0.0, 0.0, 300.0, 300.0);
        nudge(&mut w, SCREEN, FREE, &[RectF::new(0.0, 0.0, 1024.0, 720.0)], &[]);
        assert_eq!((w.x, w.y, w.scale), (0.0, 0.0, 1.0));
    }
}
