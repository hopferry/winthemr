//! Drives the crate by hand. CI uses it on throw-away Windows machines.
//!
//! settings capture | apply <theme folder> | crash <theme folder> <writes>
//!        | restore [point id] | list | sheet <folder>
use anyhow::{Context, Result};
use std::path::Path;
use tiny_skia::{Pixmap, PremultipliedColorU8};
use winthemr_system as system;
use winthemr_theme::cursor::{CursorArt, Inks, CANVAS, ROLES};
use winthemr_theme::Theme;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["capture"] => {
            let point = system::capture()?;
            println!("{}: {} settings", point.id, point.values.len());
        }
        ["apply", dir] => print(system::apply(&theme(dir)?, Path::new(dir))),
        ["crash", dir, writes] => system::testing::apply_and_die(&theme(dir)?, Path::new(dir), writes.parse()?)?,
        ["restore"] => print(system::restore_windows()),
        ["restore", id] => {
            let point = system::list_restore_points().into_iter().find(|p| p.id == id);
            print(system::restore(&point.context("no such restore point")?));
        }
        ["list"] => system::list_restore_points().iter().for_each(|p| println!("{}\t{}", p.id, p.created)),
        ["sheet", dir] => {
            std::fs::create_dir_all(dir)?;
            for art in winthemr_theme::builtin::cursor_sets() {
                sheet(art)?.save_png(Path::new(dir).join(format!("{}.png", art.id)))?;
            }
        }
        _ => anyhow::bail!("capture | apply <dir> | crash <dir> <writes> | restore [id] | list | sheet <dir>"),
    }
    Ok(())
}

fn theme(dir: &str) -> Result<Theme> {
    Ok(serde_json::from_slice(&std::fs::read(Path::new(dir).join("theme.json"))?)?)
}

fn print(lines: Vec<String>) {
    lines.iter().for_each(|l| println!("{l}"));
}

/// Every role at 32, 48 and 96 pixels, on light and dark, with the clicking
/// pixel in magenta on the large ones.
fn sheet(art: &CursorArt) -> Result<Pixmap> {
    const CELL: u32 = 104;
    const PER_ROW: u32 = 5;
    let block = [CELL * 2, CELL * 2];
    let rows = (ROLES.len() as u32).div_ceil(PER_ROW);
    let mut out = Pixmap::new(block[0] * PER_ROW, block[1] * rows).context("size")?;
    for (i, role) in ROLES.iter().enumerate() {
        let corner = [i as u32 % PER_ROW * block[0], i as u32 / PER_ROW * block[1]];
        for y in 0..block[1] {
            for x in 0..block[0] {
                let gray = if y < CELL { 0xf2 } else { 0x20 };
                put(&mut out, corner[0] + x, corner[1] + y, [gray, gray, gray, 255]);
            }
        }
        let Some(drawing) = art.draw(role, Inks::default()) else { continue };
        let frame = drawing.frames.len() / 3;
        for half in [0, CELL] {
            for (size, x, y) in [(96, 4, 4), (48, 108, 4), (32, 108, 60)] {
                let picture = system::testing::render(&drawing, frame, size).context("size")?;
                let at = [corner[0] + x, corner[1] + half + y];
                for (n, pixel) in picture.rgba.chunks_exact(4).enumerate() {
                    let n = n as u32;
                    put(&mut out, at[0] + n % size, at[1] + n / size, pixel.try_into()?);
                }
                if size == 96 {
                    let scale = size as f32 / CANVAS;
                    let hot = drawing.hotspot.map(|v| (v * scale) as u32);
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        put(&mut out, at[0] + hot[0] + dx, at[1] + hot[1] + dy, [255, 0, 255, 255]);
                    }
                }
            }
        }
    }
    Ok(out)
}

fn put(out: &mut Pixmap, x: u32, y: u32, [r, g, b, a]: [u8; 4]) {
    let i = (y * out.width() + x) as usize;
    let old = out.pixels()[i];
    let mix = |new: u8, old: u8| ((u32::from(new) * u32::from(a) + u32::from(old) * (255 - u32::from(a))) / 255) as u8;
    if let Some(p) = PremultipliedColorU8::from_rgba(mix(r, old.red()), mix(g, old.green()), mix(b, old.blue()), 255) {
        out.pixels_mut()[i] = p;
    }
}
