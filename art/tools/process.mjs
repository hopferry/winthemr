// Turns raw painted pictures into finished files. Setup once: cd art/tools && npm install
//
//   node art/tools/process.mjs icons   <sheet.png> <out folder> <role,role,...> [columns=3]
//       Cuts a sheet of objects on a flat colour into 256 px transparent icons.
//   node art/tools/process.mjs sprites <sheet.png> <out.png> <columns>x<rows> [options]
//       Cuts out a sheet of frames and puts every frame on one ground line.
//       --height 160   longest frame height in pixels (default: as painted)
//       --pixels 7     pixel art: size of one art pixel in the raw picture
//       --middle       line frames up by their middle (seen from above), --top by their top
//       --free         keep each frame's height in its cell (birds in flight)
//       --despill      art without violet: take the last tint of the key off (works for every cut)
//       --only 0,1,4   keep these frames   --cols 4   columns in the result
//   node art/tools/process.mjs cut     <in.png> <out.png> [--height n] [--keep-size]
//       One object, or a full-size layer with holes, on a flat colour.
//   node art/tools/process.mjs photo   <in.png> <out.jpg> [width]x[height] [--neutral 0.5] [--quality 88]
//       Painted background: crop to shape, take off a colour wash, save.
//   node art/tools/process.mjs snap    <in.png> <out.png> <columns>x<rows> [--colors 64]
//       Pixel art background: one art pixel becomes one real pixel.
//   node art/tools/process.mjs strip   <in.png> <out.png> [--blend 160] [--width n] [--opaque]
//       Makes a layer repeat sideways without a seam.
//   node art/tools/process.mjs lift    <in> <out.png> <polygon...> [--box x,y,w,h]
//       Takes the foreground of a finished picture as a layer of its own.
//   node art/tools/process.mjs pitch   <files...>
//       Measures the size of one art pixel, for --pixels.
//   node art/tools/process.mjs contact <out.png> <size> <background> <files...>
//       Shows icons small, side by side, for checking.
import sharp from 'sharp';
import { mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';

const [command, ...rest] = process.argv.slice(2);
const flags = {}, args = [];
for (let i = 0; i < rest.length; i++) {
  if (!rest[i].startsWith('--')) args.push(rest[i]);
  else flags[rest[i].slice(2)] = rest[i + 1] && !rest[i + 1].startsWith('--') ? rest[++i] : true;
}
const pair = (text) => text.split('x').map(Number);
const png = { compressionLevel: 9, effort: 10 };
const ensure = (file) => mkdirSync(dirname(file), { recursive: true });

export async function load(file) {
  // --region x,y,w,h: only this part of the raw picture
  const { data, info } = await (flags.region ? sharp(file).extract(Object.fromEntries(String(flags.region).split(',').map((n, i) => [['left', 'top', 'width', 'height'][i], +n]))) : sharp(file)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { d: data, w: info.width, h: info.height };
}
export const image = ({ d, w, h }) => sharp(d, { raw: { width: w, height: h, channels: 4 } });
export const blank = (w, h) => ({ d: Buffer.alloc(w * h * 4), w, h });

/** The flat colour is whatever most of the outer edge is painted in. */
function keyOf({ d, w, h }) {
  const seen = new Map();
  const add = (x, y) => { const i = (y * w + x) * 4, k = (d[i] >> 3) << 10 | (d[i + 1] >> 3) << 5 | d[i + 2] >> 3; const s = seen.get(k) ?? [0, 0, 0, 0]; s[0]++; for (let c = 0; c < 3; c++) s[c + 1] += d[i + c]; seen.set(k, s); };
  for (let x = 0; x < w; x += 2) { add(x, 2); add(x, h - 3); }
  for (let y = 0; y < h; y += 2) { add(2, y); add(w - 3, y); }
  const best = [...seen.values()].sort((a, b) => b[0] - a[0])[0];
  return best.slice(1).map((n) => n / best[0]);
}

/**
 * Cuts the flat colour out. Edge pixels are a mix of paint and key colour: the
 * nearest clean paint tells how much of each, so no coloured fringe is left.
 */
export function cutout(img, key = keyOf(img), { near = 70, far = 170, reach = 5 } = {}) {
  const { d, w, h } = img, n = w * h;
  const hue = Math.max(...key) - Math.min(...key) > 90;
  // How much of the key colour a pixel carries, 0..1: works on hue, so dark paint is safe.
  const low = key.map((v, c) => [v, c]).filter(([v]) => v < 128).map(([, c]) => c), high = [0, 1, 2].filter((c) => !low.includes(c));
  const amount = (i) => hue && low.length && high.length
    ? Math.max(0, Math.min(...high.map((c) => d[i + c])) - Math.max(...low.map((c) => d[i + c]))) / (Math.min(...high.map((c) => key[c])) - Math.max(...low.map((c) => key[c])))
    : Math.max(0, 1 - Math.hypot(d[i] - key[0], d[i + 1] - key[1], d[i + 2] - key[2]) / far);
  const strong = new Uint8Array(n); // clearly tinted by the key, wherever it is
  const kind = new Uint8Array(n); // 0 paint, 1 key, 2 mixed
  for (let p = 0; p < n; p++) { const a = amount(p * 4); kind[p] = a > 0.72 ? 1 : a > near / 255 ? 2 : 0; if (hue && a > 0.34) strong[p] = 1; }
  // Distance from the key area, and the nearest clean paint for the edge.
  const dist = new Uint8Array(n).fill(255);
  let ring = [];
  for (let p = 0; p < n; p++) if (kind[p] === 1) { dist[p] = 0; ring.push(p); }
  const around = (p) => { const x = p % w, out = []; if (x) out.push(p - 1); if (x < w - 1) out.push(p + 1); if (p >= w) out.push(p - w); if (p < n - w) out.push(p + w); return out; };
  for (let step = 1; step <= reach + 6 && ring.length; step++) {
    const next = [];
    for (const p of ring) for (const q of around(p)) if (dist[q] === 255) { dist[q] = step; next.push(q); }
    ring = next;
  }
  const out = Buffer.from(d);
  const source = new Int32Array(n).fill(-1);
  let front = [];
  for (let p = 0; p < n; p++) if (kind[p] === 0 && dist[p] >= 3) source[p] = p;
  for (let p = 0; p < n; p++) if (source[p] === p && dist[p] <= reach + 4) front.push(p);
  for (let p = 0; p < n; p++) if (strong[p] && kind[p] === 2 && source[p] < 0) for (const q of around(p)) if (kind[q] === 0 && source[q] < 0) { source[q] = q; front.push(q); }
  for (let step = 0; step < reach + 6 && front.length; step++) {
    const next = [];
    for (const p of front) for (const q of around(p)) if (source[q] < 0) { source[q] = source[p]; next.push(q); }
    front = next;
  }
  for (let p = 0; p < n; p++) {
    const i = p * 4;
    if (kind[p] === 1) { out.fill(0, i, i + 4); continue; }
    if (dist[p] > reach && kind[p] === 0) continue;
    if (dist[p] > reach + 5 && !strong[p]) continue; // a colour of its own inside the object
    if (kind[p] === 0 && dist[p] >= 3) continue;
    const s = source[p] >= 0 ? source[p] * 4 : i;
    let top = 0, bottom = 0;
    for (let c = 0; c < 3; c++) { const v = d[s + c] - key[c]; top += (d[i + c] - key[c]) * v; bottom += v * v; }
    const alpha = Math.max(0, Math.min(1, bottom ? top / bottom : 1));
    const sharpened = Math.max(0, Math.min(1, (alpha - 0.12) / 0.8));
    for (let c = 0; c < 3; c++) out[i + c] = kind[p] === 0 && alpha > 0.96 ? d[i + c] : d[s + c];
    out[i + 3] = Math.round(sharpened * 255);
  }
  if (flags.despill) for (let i = 0; i < out.length; i += 4) { // green or white art: any violet left over is the key shining through
    const m = Math.min(...high.map((c) => out[i + c])) - Math.max(...low.map((c) => out[i + c])); if (m > 0) for (const c of high) out[i + c] -= m;
  }
  return { d: out, w, h };
}

/** Connected painted areas, biggest first; dust is dropped. */
function pieces({ d, w, h }, smallest = 60) {
  const label = new Int32Array(w * h).fill(-1), found = [];
  for (let start = 0; start < w * h; start++) {
    if (label[start] >= 0 || d[start * 4 + 3] < 40) continue;
    const id = found.length, stack = [start], b = { id, x0: w, y0: h, x1: 0, y1: 0, area: 0 };
    label[start] = id;
    while (stack.length) {
      const p = stack.pop(), x = p % w, y = (p / w) | 0;
      b.area++; b.x0 = Math.min(b.x0, x); b.x1 = Math.max(b.x1, x); b.y0 = Math.min(b.y0, y); b.y1 = Math.max(b.y1, y);
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const X = x + dx, Y = y + dy; if (X < 0 || Y < 0 || X >= w || Y >= h) continue;
        const q = Y * w + X; if (label[q] < 0 && d[q * 4 + 3] >= 40) { label[q] = id; stack.push(q); }
      }
    }
    found.push(b);
  }
  return { label, found: found.filter((b) => b.area >= smallest) };
}

/** Sorts the pieces of a sheet into its cells and lifts each cell out alone. */
export function cells(img, columns, rows) {
  const { label, found } = pieces(img), { w, h } = img;
  const at = (b) => Math.min(rows - 1, Math.floor((b.y0 + b.y1) / 2 / h * rows)) * columns + Math.min(columns - 1, Math.floor((b.x0 + b.x1) / 2 / w * columns));
  return Array.from({ length: columns * rows }, (_, cell) => {
    const mine = found.filter((b) => at(b) === cell);
    if (!mine.length) return null;
    const x0 = Math.min(...mine.map((b) => b.x0)), y0 = Math.min(...mine.map((b) => b.y0)), x1 = Math.max(...mine.map((b) => b.x1)), y1 = Math.max(...mine.map((b) => b.y1));
    const own = new Set(mine.map((b) => b.id)), out = blank(x1 - x0 + 1, y1 - y0 + 1);
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
      const p = y * w + x, id = label[p];
      // Soft edge pixels have no label of their own; they follow their neighbour.
      if (own.has(id) || (id < 0 && img.d[p * 4 + 3])) img.d.copy(out.d, ((y - y0) * out.w + x - x0) * 4, p * 4, p * 4 + 4);
    }
    return Object.assign(out, { x0, y0, x1, y1, bottom: y1 - Math.floor(cell / columns) * h / rows });
  });
}

/** Grid lines that follow the painted pixels, which are never quite even. */
function lines(energy, count) {
  const size = energy.length, pitch = size / count, slack = Math.max(1, Math.round(pitch * 0.35));
  const mean = energy.reduce((a, b) => a + b, 0) / size;
  let previous = new Map([[0, 0]]); const back = [];
  for (let i = 1; i <= count; i++) {
    const next = new Map(), from = new Map(), want = i * pitch;
    for (let x = Math.max(1, Math.floor(want - pitch * 2)); x <= Math.min(size, Math.ceil(want + pitch * 2)); x++) {
      let best = -Infinity, chosen = -1;
      for (let step = Math.max(1, Math.floor(pitch) - slack); step <= Math.ceil(pitch) + slack; step++) {
        const s = previous.get(x - step); if (s === undefined) continue;
        const score = s - ((step - pitch) / pitch) ** 2 * mean * 1.5;
        if (score > best) { best = score; chosen = x - step; }
      }
      if (chosen < 0) continue;
      next.set(x, best + (x < size ? energy[x] : 0)); from.set(x, chosen);
    }
    back.push(from); previous = next;
  }
  let x = previous.has(size) ? size : [...previous.entries()].sort((a, b) => b[1] - a[1])[0][0];
  const out = [x];
  for (let i = count - 1; i >= 0; i--) { x = back[i].get(x); out.push(x); }
  return out.reverse();
}
export function snapped(img, columns, rows) {
  const { d, w, h } = img, across = new Float64Array(w), down = new Float64Array(h);
  for (let y = 1; y < h; y++) for (let x = 1; x < w; x++) {
    const i = (y * w + x) * 4;
    for (let c = 0; c < 4; c++) { across[x] += Math.min(60, Math.abs(d[i + c] - d[i - 4 + c])); down[y] += Math.min(60, Math.abs(d[i + c] - d[i - w * 4 + c])); }
  }
  const xs = lines(across, columns), ys = lines(down, rows), out = blank(columns, rows);
  for (let r = 0; r < rows; r++) for (let q = 0; q < columns; q++) {
    // The most typical real pixel near the middle of the cell, never an average.
    const x0 = xs[q], x1 = Math.max(x0 + 1, xs[q + 1]), y0 = ys[r], y1 = Math.max(y0 + 1, ys[r + 1]), some = [];
    const ix = x1 - x0 > 3 ? 1 : 0, iy = y1 - y0 > 3 ? 1 : 0;
    for (let y = y0 + iy; y < y1 - iy; y++) for (let x = x0 + ix; x < x1 - ix; x++) some.push((y * w + x) * 4);
    let best = some[0], least = Infinity;
    for (const a of some) { let sum = 0; for (const b of some) sum += Math.abs(d[a] - d[b]) + Math.abs(d[a + 1] - d[b + 1]) + Math.abs(d[a + 2] - d[b + 2]) + Math.abs(d[a + 3] - d[b + 3]); if (sum < least) { least = sum; best = a; } }
    d.copy(out.d, (r * columns + q) * 4, best, best + 4);
    if (out.d[(r * columns + q) * 4 + 3] < 128) out.d.fill(0, (r * columns + q) * 4, (r * columns + q) * 4 + 4); else out.d[(r * columns + q) * 4 + 3] = 255;
  }
  return out;
}

/** Mean colour of the brightest, least coloured parts becomes neutral. */
function neutral(img, strength) {
  const { d } = img, sums = [0, 0, 0]; let count = 0;
  for (let i = 0; i < d.length; i += 16) { const hi = Math.max(d[i], d[i + 1], d[i + 2]), lo = Math.min(d[i], d[i + 1], d[i + 2]); if (hi > 190 && hi - lo < 60) { for (let c = 0; c < 3; c++) sums[c] += d[i + c]; count++; } }
  if (count < 500) return img;
  const mean = sums.map((s) => s / count), grey = (mean[0] + mean[1] + mean[2]) / 3, gain = mean.map((m) => 1 + (grey / m - 1) * strength);
  for (let i = 0; i < d.length; i += 4) for (let c = 0; c < 3; c++) d[i + c] = Math.min(255, d[i + c] * gain[c]);
  console.log('whites were', mean.map(Math.round).join(' '), 'gain', gain.map((g) => g.toFixed(3)).join(' '));
  return img;
}

/** Size of one art pixel: the usual length of the steps along the outlines. */
function pitch(img) {
  const { d, w, h } = img, count = new Float64Array(33);
  // The outline as one position per row and per column; each step in it is one art pixel long.
  const walk = (n, m, on) => { for (const back of [false, true]) { let last = -1, run = 0, first = true; for (let i = 0; i < n; i++) {
    for (let from = 0; from < 1; from++) { let at = -1; for (let j = 0; j < m; j++) if (on(i, back ? m - 1 - j : j)) { at = j; break; }
      if (last >= 0 && at >= 0 && Math.abs(at - last) <= 1) run++; else { if (run > 1 && run < 33 && !first) count[run]++; first = at < 0; run = 1; last = at; } if (at < 0) last = -1; } } } };
  for (const cell of cells(img, flags.grid ? pair(flags.grid)[0] : 3, flags.grid ? pair(flags.grid)[1] : 3)) if (cell) {
    walk(cell.h, cell.w, (y, x) => cell.d[(y * cell.w + x) * 4 + 3] > 128); walk(cell.w, cell.h, (x, y) => cell.d[(y * cell.w + x) * 4 + 3] > 128);
  }
  let top = 3; for (let i = 3; i < 16; i++) if (count[i] > count[top]) top = i;
  let sum = 0, all = 0; for (let i = top - 1; i <= top + 1; i++) { sum += i * count[i]; all += count[i]; }
  console.log([...count].map((c, i) => c > count[top] / 8 ? `${i}:${c}` : '').filter(Boolean).join('  '));
  return sum / all;
}

const commands = {
  async pitch(files) { for (const f of files) { console.log(f); console.log(pitch(cutout(await load(f))).toFixed(2)); } },
  async icons([file, folder, roles, columns = 3]) {
    const names = roles.split(','), sheet = cutout(await load(file));
    const found = cells(sheet, +columns, Math.ceil(names.length / columns)), size = 256, room = 244;
    for (const [i, name] of names.entries()) {
      if (name === '-') continue;
      const one = found[i]; if (!one) throw new Error(`${name} is missing on ${file}`);
      let source = image(one), shape = one;
      if (flags.pixels) { shape = snapped(one, Math.round(one.w / flags.pixels), Math.round(one.h / flags.pixels)); source = image(shape); }
      const scale = room / Math.max(shape.w, shape.h);
      const w = Math.max(1, Math.round(shape.w * (flags.pixels ? Math.max(1, Math.floor(scale)) : scale))), h = Math.max(1, Math.round(shape.h * (flags.pixels ? Math.max(1, Math.floor(scale)) : scale)));
      const left = Math.round((size - w) / 2), top = Math.round((size - h) / 2), out = join(folder, `${name}.png`); ensure(out);
      const resized = await source.resize(w, h, { fit: 'fill', kernel: flags.pixels ? 'nearest' : 'lanczos3' }).png().toBuffer();
      await sharp({ create: { width: size, height: size, channels: 4, background: '#0000' } }).composite([{ input: resized, left, top }]).png({ ...png, palette: true, quality: 95, dither: flags.pixels ? 0 : 0.6 }).toFile(out);
    }
  },
  async sprites([file, out, grid]) {
    const [columns, rows] = pair(grid), sheet = cutout(await load(file));
    let frames = cells(sheet, columns, rows);
    if (flags.only) frames = String(flags.only).split(',').map((i) => frames[+i]);
    if (frames.some((f) => !f)) throw new Error('an empty cell in ' + file);
    const cellHeight = sheet.h / rows, ground = flags.free ? cellHeight : 0;
    if (flags.pixels) frames = frames.map((f) => ({ ...snapped(f, Math.max(1, Math.round(f.w / flags.pixels)), Math.max(1, Math.round(f.h / flags.pixels))), bottom: f.bottom / flags.pixels }));
    const weight = (f) => { let sum = 0, all = 0; for (let y = 0; y < f.h; y++) for (let x = 0; x < f.w; x++) { const a = f.d[(y * f.w + x) * 4 + 3]; sum += a * x; all += a; } return sum / all; };
    frames.forEach((f) => { f.middle = flags.pixels ? Math.round(weight(f)) : weight(f); });
    const side = Math.ceil(Math.max(...frames.map((f) => Math.max(f.middle, f.w - f.middle)))) + 2, lowest = Math.max(...frames.map((f) => f.bottom));
    const lift = (f) => ground ? Math.round(lowest - f.bottom) : 0;
    let w = side * 2, h = Math.max(...frames.map((f) => f.h + lift(f))) + 2;
    const cols = +(flags.cols ?? Math.min(columns, frames.length)), lines = Math.ceil(frames.length / cols), sheetOut = blank(w * cols, h * lines);
    frames.forEach((f, i) => { const X = (i % cols) * w + Math.round(side - f.middle), Y = Math.floor(i / cols) * h + (flags.top ? 1 : flags.middle ? Math.round((h - f.h) / 2) : h - 1 - f.h - lift(f)); for (let y = 0; y < f.h; y++) f.d.copy(sheetOut.d, ((Y + y) * sheetOut.w + X) * 4, y * f.w * 4, (y + 1) * f.w * 4); });
    let done = image(sheetOut);
    if (flags.height) { const scale = flags.height / h; w = Math.round(w * scale); h = Math.round(+flags.height); done = sharp(await done.png().toBuffer()).resize(w * cols, h * lines, { fit: 'fill' }); }
    ensure(out); await done.png({ ...png, palette: true, quality: flags.pixels ? 100 : 95, dither: flags.pixels ? 0 : 0.5 }).toFile(out);
    console.log(out, `cell ${w}x${h}, ${cols}x${lines}`);
  },
  async cut([file, out]) {
    let img = cutout(await load(file));
    if (!flags['keep-size']) img = cells(img, 1, 1)[0];
    if (flags.pixels) img = snapped(img, Math.round(img.w / flags.pixels), Math.round(img.h / flags.pixels));
    let done = image(img); if (flags.height || flags.width) done = sharp(await done.png().toBuffer()).resize({ height: +flags.height || undefined, width: +flags.width || undefined });
    ensure(out); const info = await done.png({ ...png, palette: true, quality: 95, dither: flags.pixels ? 0 : 0.6 }).toFile(out); console.log(out, `${info.width}x${info.height}`);
  },
  /** Lifts a part out of a finished picture: polygons as x,y,x,y... in its pixels. */
  async lift([file, out, ...shapes]) {
    const { width, height } = await sharp(file).metadata();
    const paths = shapes.map((p) => `<polygon points="${p}" fill="#fff"/>`).join('');
    const mask = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${paths}</svg>`)).png().toBuffer();
    let done = sharp(await sharp(file).ensureAlpha().composite([{ input: mask, blend: 'dest-in' }]).png().toBuffer());
    const box = flags.box ? String(flags.box).split(',').map(Number) : null; if (box) done = done.extract({ left: box[0], top: box[1], width: box[2], height: box[3] });
    ensure(out); const info = await done.png({ ...png, palette: true, quality: 95 }).toFile(out); console.log(out, `${info.width}x${info.height}`, Math.round(info.size / 1024) + ' KB');
  },
  async photo([file, out, size]) {
    let img = await load(file); if (flags.neutral) img = neutral(img, +flags.neutral);
    let done = image(img).removeAlpha(); if (size) { const [w, h] = pair(size); done = done.resize(w, h, { fit: 'cover', kernel: 'lanczos3' }); if (w > img.w) done = done.sharpen({ sigma: 0.7, m1: 0.4, m2: 1.2 }); }
    ensure(out); const info = await done.jpeg({ quality: +(flags.quality ?? 88), mozjpeg: true, chromaSubsampling: '4:4:4' }).toFile(out); console.log(out, `${info.width}x${info.height}`, Math.round(info.size / 1024) + ' KB');
  },
  async snap([file, out, grid]) {
    const [w, h] = pair(grid), img = await load(file);
    ensure(out); await image(snapped(img, w, h)).png({ ...png, palette: true, colours: +(flags.colors ?? 64), dither: 0 }).toFile(out); console.log(out, `${w}x${h}`);
  },
  async strip([file, out]) {
    const img = flags.opaque ? await load(file) : cutout(await load(file)), blend = +(flags.blend ?? 160), w = img.w - blend, strip = blank(w, img.h);
    for (let y = 0; y < img.h; y++) for (let x = 0; x < w; x++) {
      const a = (y * img.w + x) * 4, o = (y * w + x) * 4;
      if (x >= blend) { img.d.copy(strip.d, o, a, a + 4); continue; }
      const b = a + w * 4, t = x / blend, k = t * t * (3 - 2 * t), A = img.d[a + 3] * k, B = img.d[b + 3] * (1 - k), all = A + B;
      for (let c = 0; c < 3; c++) strip.d[o + c] = all ? (img.d[a + c] * A + img.d[b + c] * B) / all : 0;
      strip.d[o + 3] = all;
    }
    let done = image(strip); if (flags.height || flags.width) done = sharp(await done.png().toBuffer()).resize({ height: +flags.height || undefined, width: +flags.width || undefined });
    ensure(out); const info = await (flags.opaque ? done.removeAlpha().jpeg({ quality: 88, mozjpeg: true }) : done.png({ ...png, palette: true, quality: 95 })).toFile(out); console.log(out, `${info.width}x${info.height}`, Math.round(info.size / 1024) + ' KB');
  },
  async contact([out, size, background, ...files]) {
    const n = +size, gap = Math.round(n * 0.4) + 4, cols = Math.min(files.length, 14), step = n + gap;
    const layers = await Promise.all(files.map(async (f, i) => ({ input: await sharp(f).resize(n, n, { fit: 'contain', background: '#0000' }).png().toBuffer(), left: gap + (i % cols) * step, top: gap + Math.floor(i / cols) * step })));
    ensure(out); await sharp({ create: { width: gap + cols * step, height: gap + Math.ceil(files.length / cols) * step, channels: 4, background } }).composite(layers).png().toFile(out);
  },
};
// Other scripts import the helpers above; the commands only run from the command line.
if (import.meta.filename === process.argv[1]) {
  if (!commands[command]) { console.error('See the top of this file for the commands.'); process.exit(1); }
  await commands[command](args);
}
