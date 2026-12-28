// Desktop icons stand on the left and Windows writes their names in white, so on
// a light picture that side has to lie in a soft shade.
import sharp from 'sharp';

/**
 * `strength` at the edge, `reach` as a part of the width, `ink` = its colour.
 * `grain` makes it look rolled on instead of like light, 0..1; `soft` lets it end without an edge.
 */
export async function shade(picture, { strength = 0.42, reach = 0.17, ink = [28, 42, 56], grain = 0, soft = false, quality = 88 } = {}) {
  const { width, height } = await sharp(picture).metadata(), veil = Buffer.alloc(width * height * 4);
  // The same grain every time.
  let seed = 7; const random = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed / 2 ** 32; };
  for (let x = 0; x < width; x++) {
    const u = x / width / reach; if (u >= 1) break;
    const v = Math.max(0, (u - 0.3) / 0.7);
    const a = strength * (soft ? 1 - v * v * (3 - 2 * v) : u < 0.45 ? 1 - u / 3 : 0.85 * (1 - (u - 0.45) / 0.55));
    for (let y = 0; y < height; y++) veil.set([...ink, Math.round(255 * Math.max(0, Math.min(1, a * (1 + (random() - 0.5) * grain * 2))))], (y * width + x) * 4);
  }
  return sharp(picture).composite([{ input: veil, raw: { width, height, channels: 4 } }]).jpeg({ quality, mozjpeg: true, chromaSubsampling: '4:4:4' }).toBuffer();
}
