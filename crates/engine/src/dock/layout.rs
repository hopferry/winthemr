//! Where dock icons go, and how they swell under the pointer.

/// One icon along the dock: start and size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub start: f32,
    pub size: f32,
}

impl Slot {
    pub fn center(&self) -> f32 {
        self.start + self.size / 2.0
    }
}

pub struct Row<'a> {
    /// Resting size of each item (separators are thinner than icons).
    pub sizes: &'a [f32],
    pub spacing: f32,
    /// Largest scale, 1 = no magnification.
    pub magnify: f32,
}

impl Row<'_> {
    pub fn rest(&self) -> Vec<Slot> {
        let mut at = 0.0;
        self.sizes
            .iter()
            .map(|&size| {
                let slot = Slot { start: at, size };
                at += size + self.spacing;
                slot
            })
            .collect()
    }

    /// Slots with the pointer at `pointer` (in resting coordinates).
    /// `strength` 0..1 fades the effect in and out. What is under the pointer
    /// stays under it, so icons never slip away from a click.
    pub fn magnified(&self, pointer: f32, strength: f32) -> Vec<Slot> {
        let rest = self.rest();
        let reach = self.sizes.iter().copied().fold(0.0, f32::max) * 2.4 + self.spacing;
        let grow = (self.magnify - 1.0) * strength;
        let mut at = 0.0;
        let mut slots: Vec<Slot> = rest
            .iter()
            .map(|r| {
                let near = (1.0 - (r.center() - pointer).abs() / reach).max(0.0);
                // Smooth at both ends, unlike a plain triangle.
                let size = r.size * (1.0 + grow * near * near * (3.0 - 2.0 * near));
                let slot = Slot { start: at, size };
                at += size + self.spacing;
                slot
            })
            .collect();
        let shift = pointer - map(&rest, &slots, pointer);
        slots.iter_mut().for_each(|s| s.start += shift);
        slots
    }

    /// The largest length the row can reach while magnified.
    pub fn longest(&self) -> f32 {
        let middle = length(&self.rest()) / 2.0;
        length(&self.magnified(middle, 1.0))
    }
}

pub fn length(slots: &[Slot]) -> f32 {
    slots.last().map_or(0.0, |last| last.start + last.size - slots[0].start)
}

/// The same relative place in another arrangement of the same items.
pub fn map(from: &[Slot], to: &[Slot], at: f32) -> f32 {
    for (i, (f, t)) in from.iter().zip(to).enumerate() {
        if at < f.start {
            // In the gap before this item (or left of the first).
            return match i {
                0 => t.start - (f.start - at),
                _ => t.start - (f.start - at) * gap(to, i) / gap(from, i).max(0.001),
            };
        }
        if at <= f.start + f.size {
            return t.start + (at - f.start) / f.size.max(0.001) * t.size;
        }
    }
    match (from.last(), to.last()) {
        (Some(f), Some(t)) => t.start + t.size + (at - f.start - f.size),
        _ => at,
    }
}

fn gap(slots: &[Slot], i: usize) -> f32 {
    slots[i].start - slots[i - 1].start - slots[i - 1].size
}

/// Which item is at `at`; half of the spacing belongs to each neighbour so
/// there are no dead spots.
pub fn hit(slots: &[Slot], spacing: f32, at: f32) -> Option<usize> {
    slots.iter().position(|s| at >= s.start - spacing / 2.0 && at < s.start + s.size + spacing / 2.0)
}

/// Where a dragged item would land.
pub fn drop_index(slots: &[Slot], at: f32) -> usize {
    slots.iter().take_while(|s| at > s.center()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [f32; 6] = [48.0; 6];
    const ROW: Row = Row { sizes: &SIZES, spacing: 8.0, magnify: 1.6 };

    #[test]
    fn rest_is_even() {
        let r = ROW.rest();
        assert_eq!(length(&r), 6.0 * 48.0 + 5.0 * 8.0);
        assert_eq!(ROW.magnified(100.0, 0.0), r);
    }

    #[test]
    fn the_icon_under_the_pointer_is_largest_and_stays_put() {
        let rest = ROW.rest();
        for i in 0..SIZES.len() {
            let at = rest[i].center();
            let big = ROW.magnified(at, 1.0);
            assert!((big[i].center() - at).abs() < 0.01);
            assert!((big[i].size - 48.0 * 1.6).abs() < 0.01);
            assert!(big.iter().all(|s| s.size <= big[i].size));
            assert_eq!(hit(&big, 8.0, at), Some(i));
        }
    }

    #[test]
    fn moving_the_pointer_never_makes_icons_jump() {
        let mut before = ROW.magnified(0.0, 1.0);
        for x in 1..328 {
            let now = ROW.magnified(x as f32, 1.0);
            for (a, b) in before.iter().zip(&now) {
                assert!((a.start - b.start).abs() < 3.0, "jump at {x}");
            }
            before = now;
        }
    }

    #[test]
    fn dropping_picks_the_nearest_gap() {
        let r = ROW.rest();
        assert_eq!(drop_index(&r, -5.0), 0);
        assert_eq!(drop_index(&r, r[2].center() + 1.0), 3);
        assert_eq!(drop_index(&r, 9999.0), 6);
    }
}
