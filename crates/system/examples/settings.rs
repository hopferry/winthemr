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
            overview()?.save_png(Path::new(dir).join("overview.png"))?;
        }
        #[cfg(windows)]
        ["pointer"] => println!("{}", pointer::on_screen()?),
        _ => anyhow::bail!("capture | apply <dir> | crash <dir> <writes> | restore [id] | list | sheet <dir>"),
    }
    Ok(())
}

/// Other programs are told that every pointer is 32 pixels. Only a copy of the
/// screen, as a graphics card sees it, shows the real size.
#[cfg(windows)]
mod pointer {
    use anyhow::{bail, Context, Result};
    use windows::core::Interface;
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
    use windows::Win32::Graphics::Direct3D11::{D3D11CreateDevice, D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION};
    use windows::Win32::Graphics::Dxgi::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::{mouse_event, MOUSEEVENTF_MOVE};
    use windows::Win32::UI::WindowsAndMessaging::SetCursorPos;

    pub fn on_screen() -> Result<String> {
        // SAFETY: every out pointer lives through its call.
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            for a in 0.. {
                let adapter = factory.EnumAdapters1(a).context("no screen can be copied")?;
                let Ok(output) = adapter.EnumOutputs(0) else { continue };
                let mut device = None;
                D3D11CreateDevice(&adapter, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), D3D11_CREATE_DEVICE_FLAG(0), None, D3D11_SDK_VERSION, Some(&mut device), None, None)?;
                let copy = output.cast::<IDXGIOutput1>()?.DuplicateOutput(&device.context("no device")?)?;
                // Without a mouse, Windows hides the pointer until one moves.
                mouse_event(MOUSEEVENTF_MOVE, 5, 5, 0, 0);
                for i in 0..30 {
                    let _ = SetCursorPos(990 + i, 8);
                    let (mut info, mut frame) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
                    if copy.AcquireNextFrame(100, &mut info, &mut frame).is_err() {
                        continue;
                    }
                    if info.PointerShapeBufferSize > 0 {
                        let mut pixels = vec![0u8; info.PointerShapeBufferSize as usize];
                        let (mut used, mut shape) = (0, DXGI_OUTDUPL_POINTER_SHAPE_INFO::default());
                        copy.GetFramePointerShape(pixels.len() as u32, pixels.as_mut_ptr().cast(), &mut used, &mut shape)?;
                        return Ok(format!("{}px hotspot {},{}", shape.Width, shape.HotSpot.x, shape.HotSpot.y));
                    }
                    copy.ReleaseFrame()?;
                }
                bail!("no pointer appeared");
            }
        }
        unreachable!()
    }
}

fn theme(dir: &str) -> Result<Theme> {
    Ok(serde_json::from_slice(&std::fs::read(Path::new(dir).join("theme.json"))?)?)
}

fn print(lines: Vec<String>) {
    lines.iter().for_each(|l| println!("{l}"));
}

/// One row per set at 48 pixels, half on light and half on dark.
fn overview() -> Result<Pixmap> {
    const CELL: u32 = 56;
    let sets = winthemr_theme::builtin::cursor_sets();
    let mut out = Pixmap::new(CELL * ROLES.len() as u32, CELL * sets.len() as u32).context("size")?;
    let width = out.width();
    for (i, pixel) in out.pixels_mut().iter_mut().enumerate() {
        let gray = if i as u32 % width < width / 2 { 0xf2 } else { 0x20 };
        *pixel = PremultipliedColorU8::from_rgba(gray, gray, gray, 255).context("color")?;
    }
    for (row, art) in sets.iter().enumerate() {
        for (column, role) in ROLES.iter().enumerate() {
            let Some(drawing) = art.draw(role, Inks::default()) else { continue };
            let picture = system::testing::render(&drawing, drawing.frames.len() / 3, 48).context("size")?;
            for (n, pixel) in picture.rgba.chunks_exact(4).enumerate() {
                let n = n as u32;
                put(&mut out, column as u32 * CELL + 4 + n % 48, row as u32 * CELL + 4 + n / 48, pixel.try_into()?);
            }
        }
    }
    Ok(out)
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
