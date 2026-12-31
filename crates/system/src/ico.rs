//! Windows icons from one large picture.
use crate::cursors::{encode, Picture};
use tiny_skia::{IntSize, Pixmap, PremultipliedColorU8};

/// What Windows asks for between 100 and 300 percent, on the desktop and in
/// lists. The largest one is stored as PNG, like Windows' own icons.
const SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 96, 128];
const LARGE: u32 = 256;

pub fn from_png(png: &[u8]) -> anyhow::Result<Vec<u8>> {
    let picture = Pixmap::decode_png(png)?;
    let side = picture.width().max(picture.height());
    anyhow::ensure!((SIZES[0]..=4096).contains(&side), "the picture is too small or too large");
    let small: Vec<Picture> = SIZES.iter().filter(|s| **s <= side).map(|s| straight(&shrink(&picture, side, *s))).collect();
    let large = if side >= LARGE { Some(shrink(&picture, side, LARGE).encode_png()?) } else { None };
    Ok(encode::ico(&small, large.as_deref()))
}

/// A picture as Windows hands it out: BGRA with premultiplied alpha.
pub fn to_png(width: u32, height: u32, bgra: &[u8]) -> anyhow::Result<Vec<u8>> {
    let rgba = bgra.chunks_exact(4).flat_map(|p| [p[2].min(p[3]), p[1].min(p[3]), p[0].min(p[3]), p[3]]).collect();
    let picture = IntSize::from_wh(width, height).and_then(|size| Pixmap::from_vec(rgba, size));
    Ok(picture.ok_or_else(|| anyhow::anyhow!("the picture has no size"))?.encode_png()?)
}

fn straight(p: &Pixmap) -> Picture {
    let rgba = p.pixels().iter().map(|p| p.demultiply()).flat_map(|c| [c.red(), c.green(), c.blue(), c.alpha()]).collect();
    Picture { size: p.width(), hotspot: [0, 0], rgba }
}

/// Averages whole areas, which stays crisp where sampling would flicker. The
/// picture is centred on a square of `side`.
fn shrink(picture: &Pixmap, side: u32, size: u32) -> Pixmap {
    let step = side as f32 / size as f32;
    let (left, top) = ((side - picture.width()) as f32 / 2.0, (side - picture.height()) as f32 / 2.0);
    // The pixels under one new pixel, and how much of each.
    let parts = |i: u32, offset: f32, end: u32| {
        let (from, to) = (i as f32 * step - offset, (i + 1) as f32 * step - offset);
        (from.max(0.0) as u32..end).take_while(move |p| (*p as f32) < to).map(move |p| (p, (to.min(p as f32 + 1.0) - from.max(p as f32)).max(0.0))).collect::<Vec<_>>()
    };
    let columns: Vec<_> = (0..size).map(|x| parts(x, left, picture.width())).collect();
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        let rows = parts(y, top, picture.height());
        for column in &columns {
            let mut sum = [0.0; 4];
            for (py, h) in &rows {
                for (px, w) in column {
                    let p = picture.pixel(*px, *py).unwrap_or(PremultipliedColorU8::TRANSPARENT);
                    for (sum, c) in sum.iter_mut().zip([p.red(), p.green(), p.blue(), p.alpha()]) { *sum += f32::from(c) * w * h; }
                }
            }
            let [r, g, b, a] = sum.map(|c| (c / (step * step)).round().min(255.0) as u8);
            data.extend([r.min(a), g.min(a), b.min(a), a]);
        }
    }
    let size = IntSize::from_wh(size, size).expect("sizes are not zero");
    Pixmap::from_vec(data, size).expect("one entry per pixel")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiny_skia::Color;

    #[test]
    fn has_every_size_and_keeps_colours() {
        let mut picture = Pixmap::new(256, 128).unwrap();
        picture.fill(Color::from_rgba8(200, 100, 50, 255));
        let ico = from_png(&picture.encode_png().unwrap()).unwrap();
        let number = |at: usize, len: usize| ico[at..at + len].iter().rev().fold(0usize, |n, b| n << 8 | *b as usize);
        assert_eq!((number(0, 2), number(2, 2), number(4, 2)), (0, 1, SIZES.len() + 1));
        let mut end = 6 + 16 * (SIZES.len() + 1);
        for (i, size) in SIZES.iter().chain([&0]).enumerate() {
            let entry = 6 + 16 * i;
            assert_eq!((number(entry, 1), number(entry + 4, 2), number(entry + 6, 2), number(entry + 12, 4)), (*size as usize, 1, 32, end));
            end += number(entry + 8, 4);
        }
        assert_eq!(end, ico.len());

        // Centred: half the height is empty, and the middle has the exact colour.
        let small = shrink(&picture, 256, 16);
        assert_eq!(small.pixel(8, 1).unwrap().alpha(), 0);
        let c = small.pixel(8, 8).unwrap().demultiply();
        assert_eq!((c.red(), c.green(), c.blue(), c.alpha()), (200, 100, 50, 255));
        assert!(from_png(b"no picture").is_err());
        assert!(from_png(&Pixmap::new(8, 8).unwrap().encode_png().unwrap()).is_err());
    }

    #[test]
    fn windows_pictures_keep_their_colours() {
        let png = to_png(2, 1, &[0, 0, 128, 128, 1, 2, 3, 255]).unwrap();
        let back = Pixmap::decode_png(&png).unwrap();
        let [half, full] = [0, 1].map(|x| back.pixel(x, 0).unwrap());
        assert_eq!((half.red(), half.alpha(), full.red(), full.green(), full.blue()), (128, 128, 3, 2, 1));
        assert!(to_png(2, 2, &[0; 4]).is_err());
    }
}
