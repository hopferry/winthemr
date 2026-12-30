//! Where windows go in each layout, and how a movement speeds up and slows
//! down. Pure arithmetic: the engine moves real windows with it. The studio has
//! the same in TypeScript; `tests/arrange-cases.json` keeps the two equal.
use crate::Arrange;

pub const LAYOUTS: [&str; 8] = ["free", "columns", "rows", "grid", "main", "centre", "spiral", "single"];
pub const CURVES: [&str; 5] = ["smooth", "snappy", "spring", "bounce", "linear"];

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Place { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Place {
    fn inset(self, by: f32) -> Self {
        // Always leaves some room, however large the space around it.
        let (dx, dy) = (by.min(self.w * 0.4), by.min(self.h * 0.4));
        Self { x: self.x + dx, y: self.y + dy, w: self.w - dx * 2.0, h: self.h - dy * 2.0 }
    }

    /// In two, side by side or one above the other. `part` goes to the first.
    fn cut(self, across: bool, part: f32, gap: f32) -> (Self, Self) {
        let whole = if across { self.w } else { self.h };
        let gap = gap.min(whole * 0.4);
        let first = (whole - gap) * part;
        let rest = whole - gap - first;
        if across {
            (Self { w: first, ..self }, Self { x: self.x + first + gap, w: rest, ..self })
        } else {
            (Self { h: first, ..self }, Self { y: self.y + first + gap, h: rest, ..self })
        }
    }

    /// In `count` equal parts.
    fn share(self, across: bool, count: usize, gap: f32) -> Vec<Self> {
        let n = count.max(1) as f32;
        let whole = if across { self.w } else { self.h };
        let gap = if count > 1 { gap.min(whole * 0.4 / (n - 1.0)) } else { 0.0 };
        let each = (whole - gap * (n - 1.0)) / n;
        (0..count).map(|i| {
            let at = i as f32 * (each + gap);
            if across { Self { x: self.x + at, w: each, ..self } } else { Self { y: self.y + at, h: each, ..self } }
        }).collect()
    }
}

/// One place per window, in order; the first window is the main one. `scale`
/// is pixels per DIP. Empty when windows stay where people put them.
pub fn places(a: &Arrange, room: Place, count: usize, scale: f32) -> Vec<Place> {
    if count == 0 || a.layout == "free" { return vec![]; }
    let gap = a.gap.max(0.0) * scale;
    let alone = count == 1 || a.layout == "single";
    let room = if alone && !a.margin_when_alone { room } else { room.inset(a.margin.max(0.0) * scale) };
    let part = (a.main_share / 100.0).clamp(0.2, 0.8);
    match a.layout.as_str() {
        "single" => vec![room; count],
        _ if count == 1 => vec![room],
        "rows" => room.share(false, count, gap),
        "grid" => {
            let columns = (count as f32).sqrt().ceil() as usize;
            let rows = count.div_ceil(columns);
            let mut left = count;
            room.share(false, rows, gap).into_iter().flat_map(|row| {
                // The last row shares its width among the few it has.
                let here = left.min(columns);
                left -= here;
                row.share(true, here, gap)
            }).collect()
        }
        "main" => main_and_stack(a, room, count, part, gap),
        "centre" if count == 2 => main_and_stack(a, room, count, part, gap),
        "centre" => {
            let gap = gap.min(room.w * 0.2);
            let side = (room.w - gap * 2.0) * (1.0 - part) / 2.0;
            let main = Place { x: room.x + side + gap, w: room.w - (side + gap) * 2.0, ..room };
            let rest = count - 1;
            let mut right = Place { x: main.x + main.w + gap, w: side, ..room }.share(false, rest.div_ceil(2), gap).into_iter();
            let mut left = Place { w: side, ..room }.share(false, rest / 2, gap).into_iter();
            std::iter::once(main).chain((0..rest).filter_map(|i| if i % 2 == 0 { right.next() } else { left.next() })).collect()
        }
        "spiral" => {
            let mut out = Vec::with_capacity(count);
            let mut left = room;
            for i in 0..count - 1 {
                let (one, rest) = left.cut(i % 2 == 0, if i == 0 { part } else { 0.5 }, gap);
                out.push(one);
                left = rest;
            }
            out.push(left);
            out
        }
        _ => room.share(true, count, gap),
    }
}

fn main_and_stack(a: &Arrange, room: Place, count: usize, part: f32, gap: f32) -> Vec<Place> {
    let across = !matches!(a.main_side.as_str(), "top" | "bottom");
    let (main, stack) = if matches!(a.main_side.as_str(), "right" | "bottom") {
        let (stack, main) = room.cut(across, 1.0 - part, gap);
        (main, stack)
    } else {
        room.cut(across, part, gap)
    };
    std::iter::once(main).chain(stack.share(!across, count - 1, gap)).collect()
}

/// How far a movement is after `t` of its time: 0 at the start, 1 at the end,
/// and with `spring` a little past it in between.
pub fn ease(curve: &str, t: f32) -> f32 {
    if t <= 0.0 { return 0.0; }
    if t >= 1.0 { return 1.0; }
    match curve {
        "linear" => t,
        "snappy" => 1.0 - (1.0 - t).powi(6),
        "spring" => 1.0 - (-6.5 * t).exp() * (12.0 * t).cos() * (1.0 - t * t * t),
        "bounce" => {
            let (k, d) = (7.5625, 2.75);
            if t < 1.0 / d { k * t * t }
            else if t < 2.0 / d { let t = t - 1.5 / d; k * t * t + 0.75 }
            else if t < 2.5 / d { let t = t - 2.25 / d; k * t * t + 0.9375 }
            else { let t = t - 2.625 / d; k * t * t + 0.984375 }
        }
        _ => 1.0 - (1.0 - t).powi(3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ROOM: Place = Place { x: 100.0, y: 50.0, w: 1920.0, h: 1040.0 };
    fn with(layout: &str) -> Arrange { Arrange { layout: layout.into(), ..Default::default() } }

    #[test]
    fn windows_never_overlap_and_keep_the_gap() {
        for layout in LAYOUTS.into_iter().filter(|l| !["free", "single"].contains(l)) {
            for side in ["left", "right", "top", "bottom"] {
                for count in 1..=9 {
                    let a = Arrange { main_side: side.into(), ..with(layout) };
                    let all = places(&a, ROOM, count, 1.5);
                    assert_eq!(all.len(), count, "{layout}");
                    for (i, p) in all.iter().enumerate() {
                        assert!(p.w > 40.0 && p.h > 40.0, "{layout} {count}: {p:?}");
                        assert!(p.x >= ROOM.x + 17.9 && p.y >= ROOM.y + 17.9 && p.x + p.w <= ROOM.x + ROOM.w - 17.9 && p.y + p.h <= ROOM.y + ROOM.h - 17.9, "{layout} {count}: {p:?}");
                        for q in &all[i + 1..] {
                            let apart = (q.x - p.x - p.w).max(p.x - q.x - q.w).max(q.y - p.y - p.h).max(p.y - q.y - q.h);
                            assert!(apart >= 17.9, "{layout} {side} {count}: {p:?} and {q:?} are {apart} apart");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_window_alone_may_fill_the_screen() {
        let a = Arrange { margin_when_alone: false, ..with("spiral") };
        assert_eq!(places(&a, ROOM, 1, 1.0), [ROOM]);
        assert!(places(&a, ROOM, 2, 1.0)[0].x > ROOM.x);
        assert!(places(&with("free"), ROOM, 3, 1.0).is_empty());
    }

    #[test]
    fn the_main_window_gets_its_share_on_its_side() {
        let a = Arrange { main_side: "right".into(), main_share: 70.0, gap: 0.0, margin: 0.0, ..with("main") };
        let all = places(&a, ROOM, 3, 1.0);
        assert!((all[0].w - ROOM.w * 0.7).abs() < 0.1 && (all[0].x + all[0].w - ROOM.x - ROOM.w).abs() < 0.1);
        assert!(all[1].y < all[2].y && all[1].x == ROOM.x);
    }

    #[test]
    fn absurd_numbers_still_leave_room() {
        let a = Arrange { gap: 9000.0, margin: 9000.0, main_share: 900.0, ..with("grid") };
        assert!(places(&a, ROOM, 7, 2.0).iter().all(|p| p.w > 0.0 && p.h > 0.0));
    }

    #[test]
    fn curves_begin_and_end_in_place_without_a_jump() {
        for curve in CURVES {
            assert_eq!((ease(curve, 0.0), ease(curve, 1.0)), (0.0, 1.0));
            for i in 0..400 {
                let (a, b) = (ease(curve, i as f32 / 400.0), ease(curve, (i + 1) as f32 / 400.0));
                assert!((a - b).abs() < 0.06, "{curve} jumps at {i}: {a} to {b}");
                assert!((-0.01..1.3).contains(&a), "{curve} goes too far: {a}");
            }
        }
    }
}
