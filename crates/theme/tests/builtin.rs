//! Every built-in must load, be free of problems, and be complete.
use std::collections::HashSet;
use winthemr_theme::{builtin, cursor::{self, Inks}};

fn unique<'a>(ids: impl Iterator<Item = &'a str>) -> usize {
    let mut seen = HashSet::new();
    let mut count = 0;
    for id in ids {
        assert!(!id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "bad id {id:?}");
        assert!(seen.insert(id.to_string()), "{id} appears twice");
        count += 1;
    }
    count
}

#[test]
fn cursor_sets_draw_every_role() {
    let sets = builtin::cursor_sets();
    assert!(unique(sets.iter().map(|s| s.id.as_str())) >= 15);
    for set in sets {
        assert!(!set.name.is_empty() && !set.description.is_empty());
        for role in cursor::ROLES {
            let name = format!("{} {role}", set.id);
            let art = &set.roles.get(role).unwrap_or_else(|| panic!("{name} is missing"));
            let drawing = set.draw(role, Inks::default()).unwrap();
            assert!(drawing.hotspot.iter().all(|n| (0.0..cursor::CANVAS).contains(n)), "{name} hotspot");
            for frame in &drawing.frames {
                assert_eq!(frame.len(), art.shapes.len(), "{name} has a shape that cannot be drawn");
                assert!(frame.iter().all(|p| p.fill.is_some() || p.stroke.is_some()), "{name} has an invisible shape");
                for painted in frame {
                    let edge = painted.stroke.map_or(0.0, |s| s.1 / 2.0);
                    for p in painted.path.iter().flat_map(|s| match *s {
                        cursor::Segment::Move(p) | cursor::Segment::Line(p) | cursor::Segment::Cubic(_, _, p) => Some(p), cursor::Segment::Close => None }) {
                        assert!(p.iter().all(|n| n - edge >= -1.0 && n + edge <= 33.0), "{name} is cut off at {p:?}");
                    }
                }
            }
        }
        assert!(set.draw("Wait", Inks::default()).unwrap().frames.len() > 4, "{} should have a moving Wait cursor", set.id);
    }
}
