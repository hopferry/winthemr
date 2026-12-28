// Makes the painted worlds ready to live: shadows under things that stand,
// water that moves, night over day. Run after art/build.sh, from the root:
//   node art/tools/livingart.mjs [world...]
// Everything is worked out from the painted files; nothing new is drawn.
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import sharp from 'sharp';
import { cutout, load } from './process.mjs';
import { shade as inShade } from './shade.mjs';

const OUT = 'content/images', CUT = 'art/raw/cut';
const read = async (file) => { const { data, info } = await sharp(file).ensureAlpha().raw().toBuffer({ resolveWithObject: true }); return { d: data, w: info.width, h: info.height }; };
/** The picture with shade under the desktop icons; the unshaded one is kept aside, so this can run again. */
async function shaded(world, name) {
  const kept = `${CUT}/${world}-${name}.jpg`;
  if (!existsSync(kept)) { mkdirSync(CUT, { recursive: true }); copyFileSync(`${OUT}/${world}/${name}.jpg`, kept); }
  writeFileSync(`${OUT}/${world}/${name}.jpg`, await inShade(readFileSync(kept)));
}
/** Any picture as art/build.sh made it, kept aside once. */
async function kept(world, file) {
  const at = `${CUT}/${world}-${file}`; if (!existsSync(at)) { mkdirSync(CUT, { recursive: true }); copyFileSync(`${OUT}/${world}/${file}`, at); }
  return readFileSync(at);
}
/** The carriage around its window: name, x, y, width, height. living.mjs puts them together again. */
const CARRIAGE = [['carriage-top', 0, 0, 1920, 104], ['carriage-left', 0, 102, 346, 676], ['carriage-right', 1860, 102, 60, 676], ['carriage-cup', 1290, 600, 270, 178], ['carriage-table', 0, 776, 1920, 304]];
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

/**
 * Painted things: a soft shadow for each cell. `how(n)` gives [right, down, blur, strength] in pixels, or null.
 * `scale` sets the final size, `wash` a colour that water or shade lays over it.
 */
async function lit(sheet, columns, rows, how, { scale = 1, pad = 14, ink = [38, 34, 48], wash } = {}) {
  const cw = sheet.w / columns, ch = sheet.h / rows, w = Math.round(cw * scale), h = Math.round(ch * scale), W = w + pad * 2, H = h + pad * 2;
  const png = { raw: { width: sheet.w, height: sheet.h, channels: 4 } }, pieces = [];
  for (let n = 0; n < columns * rows; n++) {
    const piece = await sharp(sheet.d, png).extract({ left: Math.round((n % columns) * cw), top: Math.round(Math.floor(n / columns) * ch), width: Math.floor(cw), height: Math.floor(ch) }).resize(w, h, { fit: 'fill' }).raw().toBuffer();
    if (wash) for (let i = 0; i < piece.length; i += 4) { for (let c = 0; c < 3; c++) piece[i + c] = Math.round(piece[i + c] * (1 - wash[3]) + wash[c] * wash[3]); piece[i + 3] = Math.round(piece[i + 3] * (wash[4] ?? 1)); }
    const at = [Math.floor(n / columns) * H, (n % columns) * W], shadow = how(n);
    if (shadow) {
      const [dx, dy, blur, strength] = shadow, mask = Buffer.alloc(W * H * 4);
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const tx = x + pad + dx, ty = y + pad + dy; if (tx < 0 || ty < 0 || tx >= W || ty >= H) continue; mask[(ty * W + tx) * 4 + 3] = piece[(y * w + x) * 4 + 3] * strength; }
      for (let i = 0; i < mask.length; i += 4) ink.forEach((v, c) => { mask[i + c] = v; });
      pieces.push({ input: await sharp(mask, { raw: { width: W, height: H, channels: 4 } }).blur(blur).png().toBuffer(), left: at[1], top: at[0] });
    }
    pieces.push({ input: await sharp(piece, { raw: { width: w, height: h, channels: 4 } }).png().toBuffer(), left: at[1] + pad, top: at[0] + pad });
  }
  const { data, info } = await sharp({ create: { width: W * columns, height: H * rows, channels: 4, background: '#0000' } }).composite(pieces).raw().toBuffer({ resolveWithObject: true });
  return { d: data, w: info.width, h: info.height };
}
/** Things that stand on a table: a dark line where they touch it and a soft shadow to the right. Cells not in `standing` get none. */
async function stood(sheet, columns, rows, standing, { scale = 1, pad = 30, below = 14, ink = [52, 34, 22], strength = 0.6, reach = 0.16 } = {}) {
  const cw = sheet.w / columns, ch = sheet.h / rows, w = Math.round(cw * scale), h = Math.round(ch * scale), W = w + pad * 2, H = h + below, png = { raw: { width: sheet.w, height: sheet.h, channels: 4 } }, pieces = [];
  for (let n = 0; n < columns * rows; n++) {
    const piece = await sharp(sheet.d, png).extract({ left: Math.round((n % columns) * cw), top: Math.round(Math.floor(n / columns) * ch), width: Math.floor(cw), height: Math.floor(ch) }).resize(w, h, { fit: 'fill' }).raw().toBuffer(), X = (n % columns) * W, Y = Math.floor(n / columns) * H;
    if (standing.includes(n)) {
      let left = w, right = 0, foot = 0;
      for (let y = h - 1; y > 0 && !foot; y--) for (let x = 0; x < w; x++) if (piece[(y * w + x) * 4 + 3] > 120) foot = y;
      for (let y = foot - Math.round(h * 0.05); y <= foot; y++) for (let x = 0; x < w; x++) if (piece[(y * w + x) * 4 + 3] > 120) { left = Math.min(left, x); right = Math.max(right, x); }
      const wide = right - left, mid = pad + (left + right) / 2, y = foot - 1, far = Math.min(wide * reach, pad * 0.9);
      const ellipse = (cx, cy, rx, ry, a, blur) => `<g filter="url(#b${blur})"><ellipse cx="${cx}" cy="${cy}" rx="${rx}" ry="${ry}" fill="rgb(${ink})" fill-opacity="${a}"/></g>`;
      pieces.push({ input: Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}"><defs>${[2, 6].map((b) => `<filter id="b${b}" x="-50%" y="-200%" width="200%" height="500%"><feGaussianBlur stdDeviation="${b}"/></filter>`).join('')}</defs>${ellipse(mid + far, y - 1, wide / 2 + 6, 8, strength * 0.65, 6)}${ellipse(mid + 1, y, wide / 2 + 1, 3.5, strength, 2)}</svg>`), left: X, top: Y });
    }
    pieces.push({ input: await sharp(piece, { raw: { width: w, height: h, channels: 4 } }).png().toBuffer(), left: X + pad, top: Y });
  }
  const { data, info } = await sharp({ create: { width: W * columns, height: H * rows, channels: 4, background: '#0000' } }).composite(pieces).raw().toBuffer({ resolveWithObject: true });
  return { d: data, w: info.width, h: info.height };
}
/** Cells of several sheets in one row; each is [sheet, columns, cells], standing on the same line. */
function row(...parts) {
  const cells = parts.flatMap(([s, columns, list]) => list.map((n) => [s, Math.floor(s.w / columns), n])), w = Math.max(...cells.map((c) => c[1])), h = Math.max(...cells.map((c) => c[0].h)), out = blank(w * cells.length, h);
  cells.forEach(([s, cw, n], i) => paste(out, s, [n * cw, 0, cw, s.h], [i * w + ((w - cw) >> 1), h - s.h]));
  return out;
}
const inside = (points, x, y) => points.reduce((odd, [ax, ay], i) => { const [bx, by] = points[(i + 1) % points.length]; return (ay > y) !== (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax ? !odd : odd; }, false);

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
    // The town has no black lines, so the lines round things take a dark shade of what they enclose.
    const sprite = async (name) => {
      const i = await original(w, name), to = { ...i, d: Buffer.from(i.d) }, light = (p) => i.d[p] * 0.3 + i.d[p + 1] * 0.59 + i.d[p + 2] * 0.11;
      const seen = (x, y) => x >= 0 && y >= 0 && x < i.w && y < i.h && i.d[at(i, x, y) + 3] > 127;
      for (let y = 0; y < i.h; y++) for (let x = 0; x < i.w; x++) {
        const p = at(i, x, y); if (!seen(x, y) || light(p) > 62) continue;
        const edge = !seen(x - 1, y) || !seen(x + 1, y) || !seen(x, y - 1) || !seen(x, y + 1), sum = [0, 0, 0]; let n = 0;
        for (let v = -2; v <= 2; v++) for (let u = -2; u <= 2; u++) if (seen(x + u, y + v)) { const q = at(i, x + u, y + v); if (light(q) > 62) { n++; for (let c = 0; c < 3; c++) sum[c] += i.d[q + c]; } }
        if (n) for (let c = 0; c < 3; c++) { const k = edge ? 0.85 : 0.4; to.d[p + c] = Math.round(i.d[p + c] * (1 - k) + (sum[c] / n) * [0.5, 0.5, 0.58][c] * k); }
      }
      return to;
    };
    const w = 'pocket-harbour', make = async (name, columns, rows, standing) => save(w, name, shade(await sprite(name), columns, rows, standing));
    await make('cat', 4, 3, [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11]);
    await make('gull', 4, 3, [0, 1, 2, 3, 4, 5, 6, 7, 11]);
    for (const name of ['lemons', 'crate', 'pot', 'bucket', 'fish']) {
      // Two cells: standing, and in the hand without a shadow.
      const one = await sprite(name), two = blank(one.w * 2, one.h);
      paste(two, one, [0, 0, one.w, one.h], [0, 0]); paste(two, one, [0, 0, one.w, one.h], [one.w, 0]);
      await save(w, name, shade(two, 2, 1, [0]));
    }
    for (const name of ['trawler', 'dinghy', 'rowboat']) await save(w, name, afloat(await sprite(name)));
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
  async 'tide-pool'() {
    await shaded('tide-pool', 'beach');
    const w = 'tide-pool', soft = { dither: 0.6, quality: 92 }, put = async (name, columns, rows, how, options) => { const i = await lit(await original(w, name), columns, rows, how, options); await save(w, name, i, soft); };
    const sand = [5, 7, 4, 0.4], up = [14, 26, 7, 0.24], water = [46, 128, 134, 0.16], deep = { ink: [6, 52, 66], wash: water };
    await put('crab', 4, 3, (n) => (n === 8 ? up : n > 9 ? null : sand), { scale: 0.62, pad: 26 });
    const walks = await original(w, 'hermit'), home = await original(w, 'hermit-in');
    await save(w, 'hermit', await lit(row([walks, 4, [0, 1, 2, 3]], [home, 1, [0, 0]]), 6, 1, (n) => (n === 5 ? up : sand), { scale: 0.56, pad: 26 }), soft);
    for (const [name, scale] of [['scallop', 0.5], ['whelk', 0.5], ['glass', 0.36]]) { const one = await original(w, name); await save(w, name, await lit(row([one, 1, [0, 0]]), 2, 1, (n) => (n ? up : sand), { scale, pad: 26 }), soft); }
    await put('goby', 4, 1, () => [12, 22, 6, 0.4], { scale: 0.62, pad: 26, ...deep }); await put('blenny', 4, 1, () => [12, 22, 6, 0.4], { scale: 0.68, pad: 26, ...deep });
    await put('anemone', 3, 1, () => [5, 8, 6, 0.45], { scale: 0.62, pad: 18, ...deep }); await put('anemone-green', 1, 1, () => [5, 8, 6, 0.45], { scale: 0.6, pad: 18, ...deep });
    await put('urchin', 1, 1, () => [5, 8, 6, 0.45], { scale: 0.46, pad: 18, ...deep }); await put('starfish', 1, 1, () => [4, 6, 5, 0.45], { scale: 0.62, pad: 18, ...deep });
    // The net of light on the ground of the pool, to be laid over it once more and moved.
    const POOL = [[790, 400], [900, 300], [1010, 235], [1150, 190], [1290, 130], [1480, 140], [1640, 290], [1770, 340], [1810, 420], [1660, 470], [1530, 520], [1560, 620], [1400, 670], [1180, 700], [1080, 690], [1020, 610], [900, 540]], W = 1060, H = 600, X = 780, Y = 120;
    const cutout = sharp(`${OUT}/${w}/beach.jpg`).resize(1920, 1080).extract({ left: X, top: Y, width: W, height: H }), one = await cutout.clone().greyscale().raw().toBuffer(), wide = await cutout.clone().greyscale().blur(16).raw().toBuffer();
    const mask = Buffer.alloc(W * H); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) mask[y * W + x] = inside(POOL, x + X, y + Y) ? 255 : 0;
    const edge = await sharp(mask, { raw: { width: W, height: H, channels: 1 } }).blur(16).extractChannel(0).raw().toBuffer(), light = blank(W, H);
    for (let p = 0; p < W * H; p++) { light.d.set([238, 255, 236], p * 4); light.d[p * 4 + 3] = Math.max(0, Math.min(170, (one[p] - wide[p] - 5) * 7)) * Math.max(0, edge[p] / 127.5 - 1); }
    // Two nets that drift through each other, as one short film at half size: the engine then paints that
    // third of the screen three times a second instead of thirty. No step is longer than two pixels.
    const net = await sharp(light.d, { raw: { width: W, height: H, channels: 4 } }).blur(1).extractChannel(3).raw().toBuffer();
    const FRAMES = 24, COLUMNS = 4, HW = W / 2, HH = H / 2, film = blank(HW * COLUMNS, HH * FRAMES / COLUMNS);
    const seen = (x, y) => { const l = Math.floor(x), t = Math.floor(y), u = x - l, v = y - t, a = (i, j) => (i < 0 || j < 0 || i >= W || j >= H ? 0 : net[j * W + i]); return (a(l, t) * (1 - u) + a(l + 1, t) * u) * (1 - v) + (a(l, t + 1) * (1 - u) + a(l + 1, t + 1) * u) * v; };
    for (let n = 0; n < FRAMES; n++) {
      const turn = n / FRAMES * Math.PI * 2, one = [Math.cos(turn) * 6, Math.sin(turn) * 5], two = [Math.cos(2 - turn) * 7, Math.sin(2 - turn) * 6], swell = 1 + 0.12 * Math.sin(turn);
      for (let y = 0; y < HH; y++) for (let x = 0; x < HW; x++) {
        const first = seen(x * 2 + 0.5 + one[0], y * 2 + 0.5 + one[1]) / 255 * 0.75 * swell, second = seen(x * 2 + 0.5 + two[0], y * 2 + 0.5 + two[1]) / 255 * 0.5 * (2 - swell);
        film.d.set([238, 255, 236, Math.round(255 * (1 - (1 - first) * (1 - second)))], at(film, (n % COLUMNS) * HW + x, Math.floor(n / COLUMNS) * HH + y));
      }
    }
    await save(w, 'light', film, { colours: 48, dither: 0 });
    // A ring on the water that widens and fades: bright on one side, dark on the other.
    const N = 14, RW = 240, RH = 190, ring = blank(RW * N, RH);
    for (let n = 0; n < N; n++) for (let y = 0; y < RH; y++) for (let x = 0; x < RW; x++) {
      const t = (n + 0.6) / N, size = 1 - (1 - t) ** 1.7, dx = (x - RW / 2) / (RW / 2), dy = (y - RH / 2) / (RH / 2), r = Math.hypot(dx, dy), p = at(ring, n * RW + x, y); let v = 0;
      for (const [part, much] of [[0.94, 1], [0.62, 0.6]]) { const wide = 0.02 + size * 0.03, d = r - part * size; v += (Math.exp(-((d / wide) ** 2)) - 0.6 * Math.exp(-(((d + wide * 2) / wide) ** 2))) * much; }
      ring.d.set(v > 0 ? [240, 255, 250] : [4, 60, 76], p); ring.d[p + 3] = Math.min(255, Math.abs(v) * 300 * (1 - t) ** 0.9 * (0.7 + 0.3 * Math.sin(Math.atan2(dy, dx) * 3 + 1)));
    }
    await save(w, 'ring', ring, { colours: 160, dither: 0.6 });
  },
  async 'toy-shelf'() {
    await shaded('toy-shelf', 'shelf');
    const w = 'toy-shelf', soft = { dither: 0.6, quality: 92 };
    const robot = await stood(await original(w, 'robot'), 4, 2, [0, 1, 2, 3, 4, 5, 7], { scale: 0.72 }), wide = robot.w / 4, slim = 226, tidy = blank(slim * 4, robot.h);
    // No wider than the robot, or a click on the rocket beside it would wind it up.
    for (let n = 0; n < 8; n++) paste(tidy, robot, [(n % 4) * wide + 33, (n >> 2) * robot.h / 2, slim, robot.h / 2], [(n % 4) * slim, (n >> 2) * robot.h / 2]);
    await save(w, 'robot', tidy, soft);
    await save(w, 'jack', await stood(await original(w, 'jack'), 4, 1, [0, 1, 2, 3], { scale: 0.66 }), soft);
    for (const [name, scale] of [['ball', 0.55], ['heart', 0.45], ['star', 0.45], ['mouse', 0.56], ['rocket', 0.62]]) { const one = await original(w, name); await save(w, name, await stood(row([one, 1, [0, 0]]), 2, 1, [0], { scale }), soft); }
    // The spinning top: 0 lies on its side, 1-8 spin with a small wobble, 9 and 10 fall, 11 is in the hand.
    const top = await original(w, 'top'), side = 640, png = { raw: { width: top.w, height: top.h, channels: 4 } }, still = await sharp(top.d, png).png().toBuffer(), cells = [];
    // Fast paint runs together sideways: each row takes the mean of the rows' colours, with a shine that travels.
    const fast = (phase) => {
      const out = Buffer.from(top.d);
      for (let y = Math.round(top.h * 0.3); y < top.h * 0.93; y++) {
        const at = (x) => (y * top.w + x) * 4; let from = -1, to = 0; const sum = [0, 0, 0]; let n = 0;
        for (let x = 0; x < top.w; x++) if (top.d[at(x) + 3] > 200) { if (from < 0) from = x; to = x; for (let c = 0; c < 3; c++) sum[c] += top.d[at(x) + c]; n++; }
        if (n < 8) continue;
        for (let x = from; x <= to; x++) { const u = (x - from) / (to - from), round = 0.6 + 0.62 * Math.sin(Math.PI * Math.min(1, u * 1.12 + 0.02)) + 0.05 * Math.sin(u * 9 + phase); for (let c = 0; c < 3; c++) out[at(x) + c] = Math.max(0, Math.min(255, Math.round((sum[c] / n) * 0.8 * round + top.d[at(x) + c] * 0.16))); }
      }
      return sharp(out, png).png().toBuffer();
    };
    const lean = async (picture, degrees) => {
      // Turned around its tip, which stays in the lower middle of the cell; one on its side rests on its rim.
      const turned = await sharp({ create: { width: 1400, height: 1400, channels: 4, background: '#0000' } }).composite([{ input: picture, left: 700 - (top.w >> 1), top: 700 - top.h + 4 }]).png().toBuffer();
      const r = await sharp(turned).rotate(degrees, { background: '#0000' }).png().toBuffer(), m = await sharp(r).metadata();
      const whole = await sharp(r).extract({ left: (m.width >> 1) - side / 2, top: (m.height >> 1) - side + 110, width: side, height: side }).raw().toBuffer();
      let foot = 0; for (let y = side - 1; y > 0 && !foot; y--) for (let x = 0; x < side; x++) if (whole[(y * side + x) * 4 + 3] > 120) { foot = y; break; }
      const out = blank(side, side); paste(out, { d: whole, w: side, h: side }, [0, 0, side, side], [0, side - 1 - foot]); return out;
    };
    cells.push(await lean(still, 64));
    for (let n = 0; n < 8; n++) cells.push(await lean(await fast(n * 0.8), Math.round(Math.sin((n / 8) * Math.PI * 2) * 30) / 10));
    cells.push(await lean(await fast(2), 18), await lean(await fast(4), 42), await lean(still, 0));
    const all = blank(side * 12, side); cells.forEach((c, n) => paste(all, c, [0, 0, side, side], [n * side, 0]));
    await save(w, 'top', await stood(all, 12, 1, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], { scale: 0.5, pad: 6 }), soft);
  },
  async 'grand-hotel'() {
    await shaded('grand-hotel', 'lobby');
    await shaded('grand-hotel', 'desk');
    const w = 'grand-hotel', soft = { dither: 0.5, quality: 92 }, poster = { ink: [38, 58, 66], strength: 0.5, reach: 0.3 };
    // As tall as they would be where they stand; the lift door is 2.1 metres.
    for (const [name, height, more] of [['armchair', 205], ['papers', 218], ['gramophone', 300], ['palm', 345], ['dachshund', 128], ['bell', 58], ['telephone', 128], ['lilies', 170], ['bell-big', 170, 'bell'], ['telephone-big', 330, 'telephone']]) {
      const one = await original(w, more ?? name); await save(w, name, await stood(one, 1, 1, [0], { scale: height / one.h, pad: Math.round(height * 0.12) + 8, below: 12, ...poster }), soft);
    }
    await save(w, 'page', await stood(await original(w, 'page'), 4, 1, [0, 1, 2, 3], { scale: 0.8, ...poster }), soft);
    const lobby = sharp(`${OUT}/${w}/lobby.jpg`).resize(1920, 1080), flat = async (name, picture) => { const i = await picture.jpeg({ quality: 88, mozjpeg: true }).toFile(`${OUT}/${w}/${name}.jpg`); console.log(`${w}/${name}`.padEnd(28), `${i.width}x${i.height}`, `${Math.round(i.size / 1024)} KB`); };
    await flat('door-left', lobby.clone().extract({ left: 1541, top: 347, width: 105, height: 485 })); await flat('door-right', lobby.clone().extract({ left: 1646, top: 347, width: 100, height: 485 }));
    await flat('cabin', sharp(await sharp(`${OUT}/${w}/lift.jpg`).resize(1920, 1080).extract({ left: 60, top: 0, width: 456, height: 1080 }).toBuffer()).resize(205, 485).modulate({ brightness: 0.8 }));
  },
  async 'slow-train'() {
    const w = 'slow-train';
    // The magenta is in the middle of the picture, not at its edge, so the key is named here.
    const cut = cutout(await load(`art/raw/${w}/inside/out.png`), [255, 0, 255]), all = sharp(cut.d, { raw: { width: cut.w, height: cut.h, channels: 4 } }).resize(1920, 1080);
    // Every frame paints all of this again, so nothing is kept that cannot be seen: the carriage without its
    // empty panes, in pieces that overlap where they are solid, and of the country only what the next layer leaves open.
    const whole = await all.png().toBuffer();
    for (const [name, left, top, width, height] of CARRIAGE) await sharp(whole).extract({ left, top, width, height }).png({ palette: true, quality: 95, dither: 0.8, effort: 10 }).toFile(`${OUT}/${w}/${name}.png`);
    for (const [name, top, height] of [['hills', 470, 216], ['fields', 151, 540], ['near', 198, 270]]) await save(w, name, await read(await sharp((await kept(w, `${name}.png`))).extract({ left: 0, top, width: 1920, height }).png().toBuffer()), { quality: 95 });
    writeFileSync(`${OUT}/${w}/sky.jpg`, await sharp(await kept(w, 'sky.jpg')).extract({ left: 0, top: 0, width: 1920, height: 362 }).jpeg({ quality: 92, mozjpeg: true, chromaSubsampling: '4:4:4' }).toBuffer());
  },
  async 'rooftop-rain'() {
    const w = 'rooftop-rain', soft = { dither: 0.5, quality: 92 };
    // The magenta they were painted on still shines through hair and edges.
    const clean = (s, all) => { for (let p = 0; p < s.d.length; p += 4) { const extra = Math.min(s.d[p], s.d[p + 2]) - s.d[p + 1]; if (extra > 6 && (all || s.d[p + 3] < 250)) { s.d[p] -= extra; s.d[p + 2] -= extra * 0.8; } } return s; };
    const small = async (s, width, height) => { const { data, info } = await sharp(s.d, { raw: { width: s.w, height: s.h, channels: 4 } }).resize(width, height, { fit: 'fill' }).raw().toBuffer({ resolveWithObject: true }); return { w: info.width, h: info.height, d: data }; };
    await save(w, 'cat', await small(clean(await original(w, 'cat'), true), 488, 278), soft);
    const birds = await small(clean(await original(w, 'pigeon'), false), 184, 80); birds.d.forEach((v, p) => { if (p % 4 < 3) birds.d[p] = v * [0.8, 0.84, 0.92][p % 4]; }); // it is dusk
    await save(w, 'pigeon', birds, soft);
    await save(w, 'train', await small(clean(await original(w, 'train'), true), 514, 80), soft);
    // Only the paper globe with its ring; the bracket stays behind.
    const lamp = clean(await original(w, 'lantern'), true), globe = blank(150, 172);
    for (let y = 0; y < 172; y++) for (let x = 0; x < 150; x++) { const from = ((y + 86) * lamp.w + x) * 4; if (y + 86 < lamp.h && x < lamp.w && !(y < 26 && x > 96)) globe.d.set(lamp.d.subarray(from, from + 4), at(globe, x, y)); }
    await save(w, 'globe', await small(globe, 75, 86), soft);
    // What the train goes behind: the pole, the awning, its struts and the wall.
    const [X, Y, W2, H2] = [935, 430, 565, 170], z = (points) => `<polygon points="${points.map(([a, b]) => `${880 + a / 3 - X},${380 + b / 3 - Y}`).join(' ')}"/>`;
    const mask = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${W2}" height="${H2}" fill="#fff">${z([[187, 100], [227, 100], [223, 700], [181, 700]])}${z([[894, 368], [1125, 240], [1260, 150], [1870, 150], [1870, 700], [1120, 700], [1080, 640], [1080, 530], [1090, 445], [1060, 450], [990, 448], [955, 441], [910, 452]])}${z([[938, 440], [960, 440], [1000, 700], [977, 700]])}</svg>`);
    const roof = await sharp(`${OUT}/${w}/roof.jpg`).resize(1920, 1080).extract({ left: X, top: Y, width: W2, height: H2 }).toBuffer();
    await sharp(roof).ensureAlpha().composite([{ input: mask, blend: 'dest-in' }]).png({ palette: true, quality: 95, dither: 0.6 }).toFile(`${OUT}/${w}/front.png`);
    // The line the lanterns hang from: from the crossbar of the pole down and up to the eaves.
    await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="256" height="42"><path d="M1 2 Q 120 62 255 16" fill="none" stroke="#1d2233" stroke-width="2"/></svg>')).png({ palette: true }).toFile(`${OUT}/${w}/line.png`);
    // Rain on the wet roof: a drop's ring widens and is gone; then the place is still for a while.
    const N = 12, RW = 60, RH = 24, drop = blank(RW * N, RH);
    for (let n = 0; n < 7; n++) for (let y = 0; y < RH; y++) for (let x = 0; x < RW; x++) {
      const t = (n + 0.5) / 7, r = Math.hypot((x + 0.5 - RW / 2) / (RW / 2), (y + 0.5 - RH / 2) / (RH / 2)), v = Math.exp(-(((r - 0.15 - t * 0.7) / 0.13) ** 2)) * (1 - t);
      const p = at(drop, n * RW + x, y); drop.d.set([206, 220, 240, Math.round(210 * v)], p);
    }
    await save(w, 'drop', drop, soft);
    const G = 128, glow = blank(G, G);
    for (let y = 0; y < G; y++) for (let x = 0; x < G; x++) glow.d.set([255, 206, 128, Math.round(120 * Math.max(0, 1 - Math.hypot(x - 63.5, y - 63.5) / 64) ** 2)], at(glow, x, y));
    await save(w, 'glow', glow, { dither: 1, quality: 100 });
  },
};
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(jobs)) await jobs[name]();
