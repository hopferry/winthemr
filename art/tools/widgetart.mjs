// Cuts the painted parts of the built-in widgets into content/images/widget/.
// Run from the repository root: node art/tools/widgetart.mjs [name...]
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import sharp from 'sharp';
import { blank, cells, cutout, image, load } from './process.mjs';

const RAW = 'art/raw/widgets', OUT = 'content/images/widget';
mkdirSync(OUT, { recursive: true });
const sheet = async (name) => cutout(await load(`${RAW}/${name}/out.png`));
/** The same for parts without any violet of their own: what is left of the key's tint goes. */
const plain = async (name) => {
  const s = await sheet(name);
  for (let i = 0; i < s.d.length; i += 4) { const m = Math.min(s.d[i], s.d[i + 2]) - s.d[i + 1]; if (m > 0) { s.d[i] -= m; s.d[i + 2] -= m; } }
  return s;
};
const buffer = (img) => image(img).png().toBuffer();
/** `width` in pixels: about twice the size it has on the desktop. */
async function save(name, input, width, more = {}) {
  let p = sharp(input); if (width) p = p.resize({ width });
  const info = await p.png({ compressionLevel: 9, effort: 10, palette: true, quality: 92, dither: 0.6, ...more }).toFile(`${OUT}/${name}.png`);
  console.log(name.padEnd(16), `${info.width}x${info.height}`, `${Math.round(info.size / 1024)} KB`);
}
/** Puts a part on a square, with `pivot` (in the raw picture) in the middle, so it can be turned. */
async function pivoted(name, part, pivot, half, width) {
  const input = await buffer(part);
  const base = sharp({ create: { width: half * 2, height: half * 2, channels: 4, background: '#0000' } });
  await save(name, await base.composite([{ input, left: Math.round(part.x0 - pivot[0] + half), top: Math.round(part.y0 - pivot[1] + half) }]).png().toBuffer(), width);
}
const crop = (img, l, t, w, h) => { const out = blank(w, h); for (let y = 0; y < h; y++) img.d.copy(out.d, y * w * 4, ((y + t) * img.w + l) * 4, ((y + t) * img.w + l + w) * 4); return out; };

const jobs = {
  // The boss is not quite in the middle of the plate, so the picture is cut around it.
  async dial() { const s = await plain('dial'), half = 610; await save('dial', await buffer(crop(s, 626 - half, 617 - half + 9, half * 2, half * 2)), 640); },
  async gauge() { const s = await plain('gauge'), half = 600; await save('gauge', await buffer(crop(s, 619 - half, 630 - half, half * 2, half * 2)), 560); },
  async hands() {
    const needle = cells(await plain('hands'), 4, 1)[3];
    await pivoted('needle', needle, [1268, 754], 640, 480);
    // Scaled against the dial: the minute hand just touches the minute ring. The holes are closed, a boss sits on them.
    const [hour, minute, second] = cells(await plain('hands2'), 3, 1);
    await pivoted('hand-hour', hour, [388, 851], 1005, 700); await pivoted('hand-minute', minute, [771, 851], 1005, 700); await pivoted('hand-second', second, [1128, 851], 1005, 700);
  },
  async papers() {
    const [day, tag, letter, card] = cells(await sheet('papers'), 2, 2);
    await save('day-block', await buffer(day)); await save('tag', await buffer(tag)); await save('letter', await buffer(letter)); await save('index-card', await buffer(card));
  },
  async calendar() { await save('calendar', await buffer(cells(await sheet('calendar'), 1, 1)[0]), 640); },
  async parts() {
    const [ring, fresh, burnt, reel, , clip] = cells(await sheet('parts'), 3, 2);
    await save('pencil-ring', await buffer(ring), 160); await save('reel', await buffer(reel), 200); await save('clip', await buffer(clip), 200);
    // Ten matches in a row, once fresh and once burnt, each a little different.
    const step = 74, w = step * 10, h = 430, lean = [0, 1.6, -1.2, 0.7, -2, 1.1, 0, -1.5, 2.1, -0.6], sink = [6, 0, 12, 4, 9, 2, 14, 5, 0, 8];
    for (const [name, one] of [['matches', fresh], ['matches-burnt', burnt]]) {
      const layers = await Promise.all(lean.map(async (a, i) => {
        const input = await sharp(await buffer(one)).flop(i % 3 === 1).rotate(a, { background: '#0000' }).png().toBuffer(), m = await sharp(input).metadata();
        return { input, left: Math.round(step * (i + 0.5) - m.width / 2), top: h - m.height - 14 + Math.round(sink[i] / 2) };
      }));
      await save(name, await sharp({ create: { width: w, height: h, channels: 4, background: '#0000' } }).composite(layers).png().toBuffer(), 740);
    }
  },
  /** Grey card becomes a layer that only adds wear: light where it is rubbed, dark in the creases. */
  async sleeve() {
    const s = await load(`${RAW}/sleeve/out.png`), out = blank(s.w, s.h), lum = (p) => (s.d[p * 4] + s.d[p * 4 + 1] + s.d[p * 4 + 2]) / 3;
    let sum = 0; for (let p = 0; p < s.w * s.h; p += 7) sum += lum(p);
    const middle = sum / Math.ceil(s.w * s.h / 7);
    for (let p = 0; p < s.w * s.h; p++) {
      const v = lum(p) - middle, a = v > 0 ? Math.min(1, Math.max(0, v - 4) / 70) : Math.min(0.5, Math.max(0, -v - 5) / 90);
      const c = v > 0 ? 244 : 24; out.d[p * 4] = c; out.d[p * 4 + 1] = c; out.d[p * 4 + 2] = c; out.d[p * 4 + 3] = Math.round(a * 255);
    }
    await save('sleeve-wear', await buffer(out), 640);
    // Songs without a cover get a painted one.
    await sharp('art/raw/star-atlas/key/out.png').extract({ left: 860, top: 24, width: 740, height: 740 }).resize(560).jpeg({ quality: 86, mozjpeg: true }).toFile(`${OUT}/sleeve.jpg`);
  },
  async cassette() { await save('cassette', await buffer(cells(await sheet('cassette'), 1, 1)[0]), 760); },
  async frame() { await save('frame', await buffer(cells(await sheet('frame'), 1, 1)[0]), 760); },
  async shelf() { await save('shelf', await buffer(cells(await plain('shelf'), 1, 1)[0]), 1000); },
  async skies() {
    const names = ['clear', 'night', 'partly', 'cloudy', 'fog', 'rain', 'snow', 'storm'], all = cells(await sheet('skies'), 4, 2);
    mkdirSync('content/images/sky', { recursive: true });
    for (const [i, name] of names.entries()) await sharp(await buffer(all[i])).resize(300, 322, { fit: 'fill' }).png({ palette: true, quality: 90, effort: 10 }).toFile(`content/images/sky/${name}.png`);
  },
  /** Black ink on white becomes ink with transparency, so a widget can tint it. */
  async symbols() {
    const names = ['clear', 'night', 'partly', 'cloudy', 'fog', 'rain', 'snow', 'storm'], s = await load(`${RAW}/symbols/out.png`);
    mkdirSync('content/images/ink', { recursive: true });
    for (let p = 0; p < s.w * s.h; p++) { const v = (s.d[p * 4] + s.d[p * 4 + 1] + s.d[p * 4 + 2]) / 3; s.d.fill(0, p * 4, p * 4 + 3); s.d[p * 4 + 3] = Math.max(0, Math.min(255, Math.round((238 - v) * 1.18))); }
    const all = cells(s, 4, 2), side = Math.max(...all.flatMap((c) => [c.w, c.h]));
    for (const [i, name] of names.entries()) {
      const c = all[i], base = sharp({ create: { width: side, height: side, channels: 4, background: '#0000' } });
      const square = await base.composite([{ input: await buffer(c), left: Math.round((side - c.w) / 2), top: Math.round((side - c.h) / 2) }]).png().toBuffer();
      await sharp(square).resize(160).png({ palette: true, colours: 64, effort: 10 }).toFile(`content/images/ink/${name}.png`);
    }
  },
  /** Frames come from `process.mjs sprites`; here every cell is made square, with the paws at the bottom. */
  async cat() {
    execFileSync('node', ['art/tools/process.mjs', 'sprites', `${RAW}/cat/out.png`, `${RAW}/cat/cut.png`, '4x3', '--height', '176']);
    const { width, height } = await sharp(`${RAW}/cat/cut.png`).metadata(), cw = width / 4, ch = height / 3, side = Math.max(cw, ch);
    const layers = [];
    for (let i = 0; i < 12; i++) layers.push({ input: await sharp(`${RAW}/cat/cut.png`).extract({ left: (i % 4) * cw, top: Math.floor(i / 4) * ch, width: cw, height: ch }).png().toBuffer(), left: (i % 4) * side + Math.round((side - cw) / 2), top: Math.floor(i / 4) * side + side - ch });
    await save('cat', await sharp({ create: { width: side * 4, height: side * 3, channels: 4, background: '#0000' } }).composite(layers).png().toBuffer());
  },
  async moon() {
    const plate = await sheet('moonplate'); await save('moon-plate', await buffer(cells(plate, 1, 1)[0]), 560);
    // The painted moons are a little large for the humps that have to hide them:
    // stars from a quarter turn away fill their places, then smaller moons go in.
    const disc = await buffer(cells(await sheet('moondisc'), 1, 1)[0]), size = 1232, hole = 200, moon = 360;
    const flat = await sharp(disc).resize(size, size, { fit: 'fill' }).png().toBuffer(), turned = await sharp(flat).rotate(90).png().toBuffer();
    const round = (r, soft) => Buffer.from(`<svg width="${r * 2}" height="${r * 2}"><defs><radialGradient id="g"><stop offset="${soft}" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient></defs><circle cx="${r}" cy="${r}" r="${r}" fill="url(#g)"/></svg>`);
    const patch = (x) => sharp(turned).extract({ left: x - hole, top: 610 - hole, width: hole * 2, height: hole * 2 }).composite([{ input: round(hole, 0.93), blend: 'dest-in' }]).png().toBuffer();
    const orbit = Math.round(270 / 500 * size / 2), r = Math.round(120 / 500 * size / 2);
    const small = await sharp(await sharp(flat).extract({ left: 237 - moon / 2, top: 610 - moon / 2, width: moon, height: moon }).composite([{ input: round(moon / 2, 0.985), blend: 'dest-in' }]).png().toBuffer()).resize(r * 2).png().toBuffer();
    const at = (x) => ({ input: small, left: x - r, top: size / 2 - r });
    await save('moon-disc', await sharp(flat).composite([{ input: await patch(237), left: 237 - hole, top: 610 - hole }, { input: await patch(996), left: 996 - hole, top: 610 - hole }, at(size / 2 - orbit), at(size / 2 + orbit)]).png().toBuffer(), 470);
  },
};
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(jobs)) await jobs[name]();
