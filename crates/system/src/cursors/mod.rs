//! Turns a theme's cursor set into cursor files Windows can load.
pub mod encode;
mod render;

pub use render::{render, Picture};

use crate::look::Context;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use winthemr_theme::cursor::{CursorArt, Drawing, Inks, ROLES};
use winthemr_theme::{builtin, try_resolve_color, CursorSet};

/// Windows picks the closest size and scales it, so the usual ones are drawn
/// exactly: 100% to 300% display scaling at the normal pointer size.
const SIZES: [u32; 5] = [32, 48, 64, 96, 128];
/// Animated cursors repeat every size in every frame.
const ANIMATED_SIZES: [u32; 3] = [32, 48, 64];

/// Writes the files and returns them by registry name. Roles the set does not
/// cover are missing from the result.
pub fn install(cx: &Context, set: &CursorSet, warnings: &mut Vec<String>) -> BTreeMap<&'static str, PathBuf> {
    let mut files = BTreeMap::new();
    if let Some(art) = art(set, warnings) {
        let mut ink = |color: &Option<String>| {
            let color = color.as_ref()?;
            let found = try_resolve_color(cx.theme, color).ok();
            if found.is_none() {
                warnings.push(format!("The pointer colour \"{color}\" is not a colour, so it was skipped."));
            }
            found
        };
        let inks = Inks { fill: ink(&set.fill), outline: ink(&set.outline), accent: None };
        for role in ROLES {
            let Some(drawing) = art.draw(role, inks) else { continue };
            let (extension, bytes) = encode_drawing(&drawing, cx.theme.mouse.size);
            match cx.keep_bytes(extension, &bytes) {
                Ok(path) => {
                    files.insert(registry_name(role), path);
                }
                Err(e) => warnings.push(format!("The {role} pointer could not be saved: {e}.")),
            }
        }
    }
    for (role, asset) in &set.files {
        let Some(role) = ROLES.iter().find(|r| r.eq_ignore_ascii_case(role)) else {
            warnings.push(format!("Windows has no pointer called \"{role}\"."));
            continue;
        };
        match cx.keep_asset(asset, &["cur", "ani"]) {
            Ok(path) => {
                files.insert(registry_name(role), path);
            }
            Err(e) => warnings.push(format!("The pointer \"{asset}\" could not be used: {e}.")),
        }
    }
    files
}

fn art(set: &CursorSet, warnings: &mut Vec<String>) -> Option<&'static CursorArt> {
    let id = set.builtin.as_ref()?;
    // Accept `builtin:cursor/<id>` too, the way other built-in content is named.
    let id = id.rsplit('/').next().unwrap_or(id);
    let found = builtin::cursor_sets().iter().find(|a| a.id == id);
    if found.is_none() {
        warnings.push(format!("There is no pointer set called \"{id}\"."));
    }
    found
}

/// The registry spells one role differently.
fn registry_name(role: &'static str) -> &'static str {
    if role == "Cross" { "Crosshair" } else { role }
}

/// Returns the file extension and the file. `chosen` is the pointer size the
/// theme asks for, which is then drawn exactly as well.
fn encode_drawing(drawing: &Drawing, chosen: Option<u32>) -> (&'static str, Vec<u8>) {
    let animated = drawing.frames.len() > 1;
    let mut sizes: BTreeSet<u32> = if animated { ANIMATED_SIZES.into() } else { SIZES.into() };
    if let Some(size) = chosen.map(|s| s.clamp(32, 256)) {
        // Also at 150% and 200% display scaling.
        let largest = if animated { size.max(128) } else { 256 };
        sizes.extend([size, size * 3 / 2, size * 2].into_iter().filter(|s| *s <= largest));
    }
    let frame = |i: usize| encode::cur(&sizes.iter().filter_map(|s| render(drawing, i, *s)).collect::<Vec<_>>());
    if animated {
        let frames: Vec<Vec<u8>> = (0..drawing.frames.len()).map(frame).collect();
        ("ani", encode::ani(&frames, drawing.ms))
    } else {
        ("cur", frame(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winthemr_theme::cursor::{Motion, RoleArt, Shape};

    fn square(frames: u32) -> Drawing {
        let shape = Shape {
            d: Some("M4 4H28V28H4Z".into()),
            fill: Some("fill".into()),
            animate: Some(Motion { spin: 90.0, ..Default::default() }),
            ..Default::default()
        };
        let role = RoleArt { hotspot: [4.0, 5.0], frames, ms: 50, shapes: vec![shape], ..Default::default() };
        CursorArt { fill: "#FF8000".into(), roles: [("Arrow".to_string(), role)].into(), ..Default::default() }
            .draw("Arrow", Inks::default())
            .unwrap()
    }
    fn u16_at(b: &[u8], i: usize) -> usize {
        u16::from_le_bytes([b[i], b[i + 1]]).into()
    }
    fn u32_at(b: &[u8], i: usize) -> usize {
        u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize
    }

    #[test]
    fn every_size_has_its_pixels_mask_and_hotspot() {
        let (extension, file) = encode_drawing(&square(1), Some(256));
        assert_eq!(extension, "cur");
        let count = u16_at(&file, 4);
        assert_eq!(count, 6);
        let mut end = 6 + 16 * count;
        for (i, size) in [32usize, 48, 64, 96, 128, 256].into_iter().enumerate() {
            let entry = &file[6 + 16 * i..];
            assert_eq!(usize::from(entry[0]), size % 256);
            assert_eq!((u16_at(entry, 4), u16_at(entry, 6)), (size / 8, size * 5 / 32));
            let (len, offset) = (u32_at(entry, 8), u32_at(entry, 12));
            assert_eq!((offset, len), (end, 40 + size * size * 4 + size.div_ceil(32) * 4 * size));
            end += len;
            let image = &file[offset..offset + len];
            let pixel = |x: usize, y: usize| &image[40 + ((size - 1 - y) * size + x) * 4..][..4];
            assert_eq!(pixel(size / 2, size / 2), [0, 0x80, 0xff, 0xff]);
            assert_eq!(pixel(0, 0)[3], 0);
            // The mask's first row is the bottom one, all see-through.
            assert_eq!(image[40 + size * size * 4], 0xff);
        }
        assert_eq!(end, file.len());
        assert!(winthemr_theme::safe::sound_picture("cur", &file), "a theme can carry it");
    }

    #[test]
    fn animated_file_is_well_formed() {
        let (extension, file) = encode_drawing(&square(3), None);
        assert_eq!(extension, "ani");
        assert_eq!((&file[..4], u32_at(&file, 4), &file[8..16]), (&b"RIFF"[..], file.len() - 8, &b"ACONanih"[..]));
        assert_eq!((u32_at(&file, 16), u32_at(&file, 24), u32_at(&file, 48)), (36, 3, 3));
        assert_eq!(file.windows(4).filter(|w| w == b"icon").count(), 3);
        assert!(winthemr_theme::safe::sound_picture("ani", &file), "a theme can carry it");
    }
}
