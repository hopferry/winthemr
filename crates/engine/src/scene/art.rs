//! Pictures on the stage. Each is decoded once, at the size it has on screen,
//! together with a small map of which places are empty.
use crate::render::{image, Gfx, Painter, RectF, ThemeCtx};
use anyhow::{Context, Result};
use std::{collections::HashMap, rc::Rc};
use windows::{core::Interface, Win32::Graphics::{Direct2D::ID2D1Bitmap1, Imaging::*}};
use winthemr_theme::{scene::Look, Fit};

/// All pictures of a scene together, in pixels. About 128 MB at the very most.
const MOST_PIXELS: f32 = 32.0e6;
/// Longest side of a map of empty places.
const MASK: u32 = 64;
/// Less than this much colour does not count as a visible place.
const FAINT: u8 = 40;

/// A sheet of cells. Every cell has an empty pixel around it, so neighbours do
/// not show at its edges when it is drawn between two pixels.
pub struct Sheet {
    pub bitmap: ID2D1Bitmap1,
    columns: u32,
    pub cell: (u32, u32),
    /// Drawn without smoothing.
    pub hard: bool,
    /// Without any see-through places.
    pub opaque: bool,
    mask: Vec<bool>,
    mask_size: (u32, u32),
}

impl Sheet {
    /// Where a cell is in the bitmap.
    pub fn source(&self, cell: u32) -> RectF {
        let (c, r) = (cell % self.columns, cell / self.columns);
        RectF::new((c * (self.cell.0 + 2) + 1) as f32, (r * (self.cell.1 + 2) + 1) as f32, self.cell.0 as f32, self.cell.1 as f32)
    }
    /// Whether something can be seen at a place of a cell, 0..1 each way.
    pub fn is_solid(&self, cell: u32, u: f32, v: f32) -> bool {
        let (w, h) = self.mask_size;
        let at = |k: f32, n: u32| ((k * n as f32) as u32).min(n - 1);
        self.mask.get((cell * w * h + at(v, h) * w + at(u, w)) as usize).copied().unwrap_or(false)
    }
}

/// A gap with something visible on all four sides belongs to the thing: nobody
/// expects a click between the horn and the box of a gramophone to miss it.
fn fill_gaps(mask: &mut [bool], width: usize) {
    let seen = mask.to_vec();
    let height = seen.len() / width;
    let row = |y: usize, mut xs: std::ops::Range<usize>| xs.any(|x| seen[y * width + x]);
    let column = |x: usize, mut ys: std::ops::Range<usize>| ys.any(|y| seen[y * width + x]);
    for y in 0..height {
        for x in 0..width {
            if !seen[y * width + x] { mask[y * width + x] = row(y, 0..x) && row(y, x + 1..width) && column(x, 0..y) && column(x, y + 1..height); }
        }
    }
}

/// The pictures of one scene for one graphics device.
#[derive(Default)]
pub struct Art { sheets: HashMap<String, Option<(f32, Rc<Sheet>)>>, used: f32 }

impl Art {
    /// `size` is how large one cell is on screen, in pixels. A picture that is
    /// missing or broken is remembered as such.
    pub fn sheet(&mut self, gfx: &Gfx, theme: &ThemeCtx, asset: &str, (columns, rows): (u32, u32), size: (f32, f32), hard: bool) -> Option<Rc<Sheet>> {
        let want = size.0.max(size.1);
        match self.sheets.get(asset) {
            Some(None) => return None,
            // Growing a little is fine; growing a lot deserves a sharper copy.
            Some(Some((have, sheet))) if want <= have * 1.3 || hard => return Some(sheet.clone()),
            _ => {}
        }
        // A little larger than now, for hover effects.
        let made = load(gfx, theme, asset, (columns, rows), (size.0 * 1.1, size.1 * 1.1), hard, MOST_PIXELS - self.used).inspect_err(|e| crate::log!("scene picture {asset}: {e:#}")).ok();
        let kept = made.map(|(sheet, whole)| {
            self.used += unsafe { sheet.bitmap.GetPixelSize() }.width as f32 * unsafe { sheet.bitmap.GetPixelSize() }.height as f32;
            // Already as sharp as the file is.
            (if whole { f32::MAX } else { want * 1.1 }, Rc::new(sheet))
        });
        self.sheets.insert(asset.into(), kept.clone());
        kept.map(|k| k.1)
    }

    /// Whether a place of an actor is more than empty. Areas have no picture
    /// and count everywhere.
    pub fn is_solid(&self, look: &Look, cell: Option<u32>, u: f32, v: f32) -> bool {
        match look {
            Look::Picture { asset } | Look::Sprite { asset, .. } => self.sheets.get(asset).and_then(|s| s.as_ref()).is_some_and(|(_, s)| s.is_solid(cell.unwrap_or(0), u, v)),
            _ => true,
        }
    }
}

/// Also says whether it is as large as the file.
fn load(gfx: &Gfx, theme: &ThemeCtx, asset: &str, (columns, rows): (u32, u32), size: (f32, f32), hard: bool, room: f32) -> Result<(Sheet, bool)> {
    anyhow::ensure!(room > 4096.0, "this scene has too many large pictures");
    let (bytes, extension) = theme.asset(asset)?;
    let (pixels, cell, whole) = if extension == "svg" {
        let cell = ((size.0.ceil() as u32).clamp(1, 4096), (size.1.ceil() as u32).clamp(1, 4096));
        let (w, h) = (cell.0 * columns, cell.1 * rows);
        anyhow::ensure!((w as f32) * (h as f32) <= room, "too large");
        let target = gfx.create_target(w, h)?;
        Painter::offscreen(gfx, theme, &target, 1.0, (0, 0), |p| { p.image(asset, RectF::new(0.0, 0.0, w as f32, h as f32), Fit::Stretch, 0.0, None); })?;
        (gfx.read_pixels(&target)?.2, cell, false)
    } else {
        let source = Source::open(gfx, &bytes)?;
        let native = (source.width as f32 / columns as f32, source.height as f32 / rows as f32);
        // Never larger than the file; pixel art stays as it is while it is not shrunk.
        let k = (size.0 / native.0).max(size.1 / native.1).min(1.0);
        let k = if hard && k > 0.6 { 1.0 } else { k };
        let k = k * (room / (source.width as f32 * k * source.height as f32 * k)).sqrt().min(1.0);
        let cell = (((native.0 * k).round() as u32).max(1), ((native.1 * k).round() as u32).max(1));
        anyhow::ensure!((cell.0 + 2) * columns <= 16_384 && (cell.1 + 2) * rows <= 16_384, "too large");
        (source.read(gfx, cell.0 * columns, cell.1 * rows)?, cell, k >= 1.0)
    };
    let (w, h) = ((cell.0 + 2) * columns, (cell.1 + 2) * rows);
    let row = (cell.0 * columns * 4) as usize;
    let mut apart = vec![0u8; (w * h * 4) as usize];
    for y in 0..cell.1 * rows {
        let to_y = y / cell.1 * (cell.1 + 2) + 1 + y % cell.1;
        for c in 0..columns {
            let from = y as usize * row + (c * cell.0 * 4) as usize;
            let to = ((to_y * w + c * (cell.0 + 2) + 1) * 4) as usize;
            let n = (cell.0 * 4) as usize;
            apart[to..to + n].copy_from_slice(&pixels[from..from + n]);
        }
    }
    let step = cell.0.max(cell.1).div_ceil(MASK).max(1);
    let mask_size = (cell.0.div_ceil(step), cell.1.div_ceil(step));
    let mut mask = vec![false; (mask_size.0 * mask_size.1 * columns * rows) as usize];
    for y in 0..cell.1 * rows {
        for x in 0..cell.0 * columns {
            if pixels[y as usize * row + x as usize * 4 + 3] <= FAINT { continue; }
            let index = (y / cell.1 * columns + x / cell.0) * mask_size.0 * mask_size.1 + (y % cell.1 / step) * mask_size.0 + x % cell.0 / step;
            mask[index as usize] = true;
        }
    }
    for cell in mask.chunks_exact_mut((mask_size.0 * mask_size.1) as usize) { fill_gaps(cell, mask_size.0 as usize); }
    let bitmap = gfx.bitmap_from_bgra(w, h, &apart)?;
    let opaque = pixels.iter().skip(3).step_by(4).all(|a| *a > 250);
    Ok((Sheet { bitmap, opaque, columns, cell, hard, mask, mask_size }, whole))
}

/// A picture file that is open but not decoded yet.
struct Source { frame: IWICBitmapSource, width: u32, height: u32 }
impl Source {
    fn open(gfx: &Gfx, bytes: &[u8]) -> Result<Self> {
        unsafe {
            let decoder = gfx.wic.CreateDecoderFromStream(&image::memory_stream(bytes)?, std::ptr::null(), WICDecodeMetadataCacheOnDemand).context("unknown picture format")?;
            let frame: IWICBitmapSource = decoder.GetFrame(0)?.cast()?;
            let (mut width, mut height) = (0, 0);
            frame.GetSize(&mut width, &mut height)?;
            anyhow::ensure!(width > 0 && height > 0 && width <= 32_768 && height <= 32_768, "unusable size");
            Ok(Self { frame, width, height })
        }
    }
    /// Premultiplied BGRA pixels at exactly this size.
    fn read(self, gfx: &Gfx, width: u32, height: u32) -> Result<Vec<u8>> {
        unsafe {
            // Premultiplied first, or the colour of empty places would bleed in.
            let flat = gfx.wic.CreateFormatConverter()?;
            flat.Initialize(&self.frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut source: IWICBitmapSource = flat.cast()?;
            if (width, height) != (self.width, self.height) {
                let scaler = gfx.wic.CreateBitmapScaler()?;
                scaler.Initialize(&source, width, height, WICBitmapInterpolationModeFant)?;
                source = scaler.cast()?;
            }
            let mut pixels = vec![0u8; (width * height * 4) as usize];
            source.CopyPixels(std::ptr::null(), width * 4, &mut pixels)?;
            Ok(pixels)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn enclosed_gaps_can_be_clicked_and_open_ones_not() {
        let picture = ["..##.", ".#..#", ".####", ".#...", ".####"];
        let mut mask: Vec<bool> = picture.iter().flat_map(|r| r.chars().map(|c| c == '#')).collect();
        super::fill_gaps(&mut mask, 5);
        let now: Vec<String> = mask.chunks(5).map(|r| r.iter().map(|on| if *on { '#' } else { '.' }).collect()).collect();
        assert_eq!(now, ["..##.", ".####", ".####", ".#...", ".####"]);
    }
}
