// Makes the painted worlds ready to live: shadows under things that stand,
// water that moves, night over day. Run after art/build.sh, from the root:
//   node art/tools/livingart.mjs [world...]
// Everything is worked out from the painted files; nothing new is drawn.
import { existsSync, mkdirSync } from 'node:fs';
import sharp from 'sharp';

const OUT = 'content/images', CUT = 'art/raw/cut';
const read = async (file) => { const { data, info } = await sharp(file).ensureAlpha().raw().toBuffer({ resolveWithObject: true }); return { d: data, w: info.width, h: info.height }; };
/** The cut-out as art/build.sh made it. Kept aside once, so this can run again. */
async function original(world, name) {
  const kept = `${CUT}/${world}-${name}.png`;
  if (!existsSync(kept)) { mkdirSync(CUT, { recursive: true }); await sharp(`${OUT}/${world}/${name}.png`).toFile(kept); }
  return read(kept);
}
const blank = (w, h) => ({ d: Buffer.alloc(w * h * 4), w, h });
const at = (i, x, y) => (y * i.w + x) * 4;
const save = async (world, name, i, options = {}) => { const info = await sharp(i.d, { raw: { width: i.w, height: i.h, channels: 4 } }).png({ palette: true, colours: 256, dither: 0, compressionLevel: 9, effort: 10, ...options }).toFile(`${OUT}/${world}/${name}.png`); console.log(`${world}/${name}`.padEnd(28), `${i.w}x${i.h}`, `${Math.round(info.size / 1024)} KB`); };
function paste(to, from, [sx, sy, w, h], [dx, dy]) {
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const p = at(from, sx + x, sy + y), q = at(to, dx + x, dy + y);
    if (dx + x < 0 || dx + x >= to.w || dy + y < 0 || dy + y >= to.h || !from.d[p + 3]) continue;
    const a = from.d[p + 3] / 255, b = to.d[q + 3] / 255, o = a + b * (1 - a);
    for (let c = 0; c < 3; c++) to.d[q + c] = Math.round((from.d[p + c] * a + to.d[q + c] * b * (1 - a)) / o);
    to.d[q + 3] = Math.round(o * 255);
  }
}

/** Pixel art: a flat shadow on the paving, for the cells that stand on it. */
function shade(sheet, columns, rows, standing, { deep = 3, ink = [24, 22, 58], strength = 88 } = {}) {
  const w = sheet.w / columns, h = sheet.h / rows, more = 2, out = blank(sheet.w, (h + more) * rows);
  for (let n = 0; n < columns * rows; n++) {
    const cx = (n % columns) * w, cy = Math.floor(n / columns), solid = (x, y) => sheet.d[at(sheet, cx + x, cy * h + y) + 3] > 100;
    if (standing.includes(n)) {
      let left = w, right = 0;
      for (let y = h - 5; y < h; y++) for (let x = 0; x < w; x++) if (solid(x, y)) { left = Math.min(left, x); right = Math.max(right, x); }
      // The sun is high on the left, as on the bollard.
      const mid = (left + right) / 2 + 1.5, half = (right - left) / 2 + 2.5;
      for (let y = 0; y < deep + 1; y++) for (let x = 0; x < w; x++) {
        const dy = (y - deep / 2) / (deep / 2 + 0.6);
        if (Math.abs(x - mid) / half > Math.sqrt(Math.max(0, 1 - dy * dy))) continue;
        const q = at(out, cx + x, cy * (h + more) + h + more - deep - 1 + y);
        ink.forEach((v, c) => { out.d[q + c] = v; }); out.d[q + 3] = strength;
      }
    }
    paste(out, sheet, [cx, cy * h, w, h], [cx, cy * (h + more)]);
  }
  return out;
}

/** A boat in the water: the lowest rows shine through, with a broken line of foam. */
function afloat(sheet, rows = 5) {
  const { w, h, d } = sheet, half = w / 2;
  for (let x = 0; x < w; x++) {
    let foot = h - 1; while (foot >= 0 && d[at(sheet, x, foot) + 3] < 100) foot--;
    const line = h - rows - 1 + [0, 0, 1, 1, 1, 0, 0, 0][x % 8];
    if (foot < line - 3) continue;
    for (let y = line; y < h; y++) { const p = at(sheet, x, y); if (y > line) d[p + 3] = Math.min(d[p + 3], y > line + 2 ? 40 : 90); else if (d[p + 3] > 100 && (x + half) % 5) { d[p] = 205; d[p + 1] = 243; d[p + 2] = 245; } }
  }
  return sheet;
}

/** Rows of water that slide a pixel to and fro, more so towards the front. */
function waves(picture, [top, bottom], isWater, frames = 4) {
  const out = blank(picture.w, (bottom - top) * frames);
  for (let f = 0; f < frames; f++) for (let y = top; y < bottom; y++) {
    const near = (y - top) / (bottom - top), shift = Math.round(Math.sin(y * 1.9 + Math.sin(y * 0.7) * 2 + (f / frames) * Math.PI * 2) * (0.6 + near * 1.1));
    for (let x = 0; x < picture.w; x++) {
      if (!isWater(x, y)) continue;
      const from = isWater(x + shift, y) ? x + shift : x, p = at(picture, from, y), q = at(out, x, y - top + f * (bottom - top));
      picture.d.copy(out.d, q, p, p + 3); out.d[q + 3] = 255;
    }
  }
  return out;
}

const jobs = {
  async 'pocket-harbour'() {
    const w = 'pocket-harbour', make = async (name, columns, rows, standing) => save(w, name, shade(await original(w, name), columns, rows, standing));
    await make('cat', 4, 3, [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11]);
    await make('gull', 4, 3, [0, 1, 2, 3, 4, 5, 6, 7, 11]);
    for (const name of ['lemons', 'crate', 'pot', 'bucket', 'fish']) {
      // Two cells: standing, and in the hand without a shadow.
      const one = await original(w, name), two = blank(one.w * 2, one.h);
      paste(two, one, [0, 0, one.w, one.h], [0, 0]); paste(two, one, [0, 0, one.w, one.h], [one.w, 0]);
      await save(w, name, shade(two, 2, 1, [0]));
    }
    for (const name of ['trawler', 'dinghy', 'rowboat']) await save(w, name, afloat(await original(w, name)));
    const day = await read(`${OUT}/${w}/day.png`), night = await original(w, 'night');
    // Far quay, bollard and lamp stay where they are.
    const quay = (x) => (x < 214 ? 152 : x < 300 ? 169 + (x - 214) * 0.115 : 180 + (x - 300) * 0.12), water = (x, y) => x >= 0 && x < 480 && y >= Math.ceil(quay(x)) + 2 && y < 221 && !(x > 381 && y > 202 && x < 413) && !(x > 450 && x < 478);
    await save(w, 'water-day', waves(day, [152, 222], water));
    // Night is a veil over everything, with holes where lamps and windows shine;
    // the picture below is brighter to match, so that together they are the painting.
    const L = [10, 14, 62], veil = blank(480, 270), under = blank(480, 270);
    for (let y = 0; y < 270; y++) for (let x = 0; x < 480; x++) {
      const p = at(night, x, y);
      let a = 0.5;
      // Lamplight on the paving, in steps like the painting.
      const d = Math.hypot((x - 442) / 88, (y - 243) / 26); if (y > 200) a = Math.min(a, 0.1 + Math.floor(Math.max(0, d) * 5) * 0.09);
      const e = Math.hypot((x - 464) / 26, (y - 104) / 26); a = Math.min(a, 0.05 + Math.floor(e * 5) * 0.1);
      for (let c = 0; c < 3; c++) if (night.d[p + c] > L[c]) a = Math.min(a, (255 - night.d[p + c]) / (255 - L[c]));
      a = Math.max(0, Math.floor(a * 20) / 20);
      for (let c = 0; c < 3; c++) { under.d[p + c] = Math.max(0, Math.min(255, Math.round((night.d[p + c] - a * L[c]) / (1 - a)))); veil.d[p + c] = L[c]; }
      under.d[p + 3] = 255; veil.d[p + 3] = Math.round(a * 255);
    }
    await save(w, 'night', under); await save(w, 'veil', veil); await save(w, 'water-night', waves(under, [152, 222], water));
  },
};
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(jobs)) await jobs[name]();
