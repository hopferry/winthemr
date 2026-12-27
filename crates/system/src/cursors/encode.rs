//! The `.cur` and `.ani` file formats.
use super::render::Picture;

/// One cursor in several sizes.
pub fn cur(pictures: &[Picture]) -> Vec<u8> {
    let mut out = vec![0, 0, 2, 0];
    out.extend((pictures.len() as u16).to_le_bytes());
    let images: Vec<Vec<u8>> = pictures.iter().map(bitmap).collect();
    let mut offset = 6 + 16 * pictures.len();
    for (p, image) in pictures.iter().zip(&images) {
        // 256 does not fit in a byte and is written as 0.
        out.extend([p.size as u8, p.size as u8, 0, 0]);
        out.extend(p.hotspot[0].to_le_bytes());
        out.extend(p.hotspot[1].to_le_bytes());
        out.extend((image.len() as u32).to_le_bytes());
        out.extend((offset as u32).to_le_bytes());
        offset += image.len();
    }
    out.extend(images.concat());
    out
}

/// 32-bit colour, then the one-bit mask old programs use, both bottom-up.
fn bitmap(p: &Picture) -> Vec<u8> {
    let size = p.size as usize;
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::with_capacity(40 + size * size * 4 + mask_row * size);
    out.extend(40u32.to_le_bytes());
    out.extend(p.size.to_le_bytes());
    out.extend((p.size * 2).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend([0; 24]);
    let rows = || p.rgba.chunks_exact(size * 4).rev();
    for row in rows() {
        out.extend(row.chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], c[3]]));
    }
    for row in rows() {
        let mut bits = vec![0u8; mask_row];
        for (x, pixel) in row.chunks_exact(4).enumerate() {
            if pixel[3] == 0 {
                bits[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend(bits);
    }
    out
}

/// Frames that each hold a whole `.cur`, shown for `ms` milliseconds.
pub fn ani(frames: &[Vec<u8>], ms: u32) -> Vec<u8> {
    let sixtieths = (ms * 60 + 500) / 1000;
    let header: Vec<u8> =
        [36, frames.len() as u32, frames.len() as u32, 0, 0, 0, 0, sixtieths.max(1), 1].iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut list = b"fram".to_vec();
    for frame in frames {
        chunk(&mut list, b"icon", frame);
    }
    let mut body = b"ACON".to_vec();
    chunk(&mut body, b"anih", &header);
    chunk(&mut body, b"LIST", &list);
    let mut out = vec![];
    chunk(&mut out, b"RIFF", &body);
    out
}

fn chunk(out: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    out.extend(name);
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    if data.len() % 2 != 0 {
        out.push(0);
    }
}
