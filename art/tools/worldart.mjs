// Cuts and places the painted parts of the built-in worlds into content/images/<world>/.
// Run from the repository root: node art/tools/worldart.mjs [world...]
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import sharp from 'sharp';
import { cells, cutout, image, load } from './process.mjs';
import { shade } from './shade.mjs';

const RAW = 'art/raw', OUT = 'content/images';
const report = (name, i) => console.log(name.padEnd(28), `${i.width}x${i.height}`, `${Math.round(i.size / 1024)} KB`);
/** A finished picture as a wallpaper; `trim` takes painted paper edges off, `icons` is the shade under desktop icons. */
async function wallpaper(world, { from = 'key', name = 'wallpaper', trim = 0, quality = 88, soften = 0, patches = [], icons = null } = {}) {
  mkdirSync(`${OUT}/${world}`, { recursive: true });
  const input = sharp(`${RAW}/${world}/${from}/out.png`), { width: w, height: h } = await input.metadata(), side = Math.round(trim * 16 / 9);
  const full = await input.extract({ left: side, top: trim, width: w - side * 2, height: h - trim * 2 }).resize(1920, 1080, { fit: 'cover', kernel: 'lanczos3' }).sharpen({ sigma: 0.7 }).blur(soften || false).png().toBuffer();
  // Clean paper from elsewhere over a mark that would sit under text: [x, y, width, height, from x, from y].
  const over = await Promise.all(patches.map(async ([left, top, width, height, x, y]) => {
    const soft = Buffer.from(`<svg width="${width}" height="${height}"><defs><filter id="f"><feGaussianBlur stdDeviation="5"/></filter></defs><rect x="10" y="10" width="${width - 20}" height="${height - 20}" fill="#fff" filter="url(#f)"/></svg>`);
    return { left, top, input: await sharp(full).extract({ left: x, top: y, width, height }).ensureAlpha().composite([{ input: soft, blend: 'dest-in' }]).png().toBuffer() };
  }));
  const done = await sharp(full).composite(over).png().toBuffer();
  report(`${world}/${name}`, await sharp(icons ? await shade(done, { ...icons, quality: 100 }) : done)
    .jpeg({ quality, mozjpeg: true, chromaSubsampling: '4:4:4' }).toFile(`${OUT}/${world}/${name}.jpg`));
}
const buffer = (img) => image(img).png().toBuffer();
/** For art without violet: takes the last tint of a magenta key off. */
function clean(img, green = false) {
  if (green) for (let i = 0; i < img.d.length; i += 4) img.d[i] = Math.min(img.d[i], img.d[i + 1]);
  for (let i = 0; i < img.d.length; i += 4) { const m = Math.min(img.d[i], img.d[i + 2]) - img.d[i + 1]; if (m > 0) { img.d[i] -= m; img.d[i + 2] -= m; } }
  return img;
}
async function part(world, name, input, resize) {
  report(`${world}/${name}`, await sharp(input).resize(resize).png({ palette: true, quality: 92, dither: 0.6, compressionLevel: 9, effort: 10 }).toFile(`${OUT}/${world}/${name}.png`));
}
/** A sheet of single pieces; `names` go row by row. */
async function pieces(world, from, columns, rows, names, scale, wash = (img) => img) {
  const all = cells(wash(cutout(await load(`${RAW}/${world}/${from}/out.png`))), columns, rows);
  for (const [i, name] of names.entries()) if (name) await part(world, name, await buffer(all[i]), { width: Math.round(all[i].w * scale) });
}

/** A soft shadow to the lower right, as if the piece lay a little above the page. */
async function raised(img, scale, { x = 7, y = 11, blur = 8, strength = 0.42, ink = '#04140a' } = {}) {
  const w = Math.round(img.w * scale), h = Math.round(img.h * scale), pad = 30;
  const top = await sharp(await buffer(img)).resize(w, h).png().toBuffer();
  const alpha = await sharp(top).extractChannel('alpha').linear(strength, 0).toBuffer();
  const flat = await sharp({ create: { width: w, height: h, channels: 3, background: ink } }).joinChannel(alpha).png().toBuffer();
  const empty = { create: { width: w + pad * 2, height: h + pad, channels: 4, background: '#0000' } };
  const shadow = await sharp(await sharp(empty).composite([{ input: flat, left: pad + x, top: pad / 2 + y }]).png().toBuffer()).blur(blur).png().toBuffer();
  return sharp(empty).composite([{ input: shadow }, { input: top, left: pad, top: pad }]).png().toBuffer();
}

/** The middle of the lowest painted rows: the tip of an insect's body. */
function bodyMiddle(c) {
  let sum = 0, n = 0;
  for (let y = c.h - 14; y < c.h - 4; y++) for (let x = 0; x < c.w; x++) if (c.d[(y * c.w + x) * 4 + 3] > 128) { sum += x; n++; }
  return sum / n;
}

const jobs = {
  async 'paper-garden'() {
    await wallpaper('paper-garden');
    const all = cells(clean(cutout(await load(`${RAW}/paper-garden/leaves/out.png`))), 3, 2);
    for (const [i, name] of ['fern', 'broad', 'poppy', 'curl', 'sprig', 'blades'].entries()) await part('paper-garden', name, await raised(clean(all[i], !['poppy', 'sprig'].includes(name)), [0.92, 0.8, 0.92, 0.75, 0.72, 0.72][i]));
  },
  /** Moths need square cells, with the body in the middle. */
  async moth() {
    const all = cells(cutout(await load(`${RAW}/paper-garden/moth/out.png`)), 3, 2), side = 460, out = [];
    for (const [i, c] of all.entries()) {
      // The head is on the middle line of each drawing; antennae turned aside must not shift it.
      const body = bodyMiddle(c);
      out.push({ input: await buffer(c), left: (i % 3) * side + Math.round(side / 2 - body), top: Math.floor(i / 3) * side + 60 });
    }
    const flat = await sharp({ create: { width: side * 3, height: side * 2, channels: 4, background: '#0000' } }).composite(out).png().toBuffer();
    await part('paper-garden', 'moth', flat, { width: 660 });
  },
  async 'linocut-woods'() {
    await wallpaper('linocut-woods', { quality: 84, icons: { strength: 0.66, reach: 0.27, ink: [37, 50, 74], grain: 0.35, soft: true }, // like ink that was rolled out thinner and thinner
       patches: [[490, 28, 170, 78, 560, 190], [378, 78, 190, 46, 470, 250], [336, 284, 180, 100, 600, 400], [470, 314, 190, 60, 640, 220]] });
    const cut = (name, ...how) => execFileSync('node', ['art/tools/process.mjs', 'sprites', `${RAW}/linocut-woods/animals/out.png`, `${OUT}/linocut-woods/${name}.png`, ...how]);
    cut('fox', '4x2', '--region', '0,0,1448,690', '--height', '236', '--despill'); cut('crow', '4x1', '--region', '0,690,1448,396', '--free', '--height', '200', '--despill');
  },
  async 'star-atlas'() {
    await wallpaper('star-atlas', { trim: 20, patches: [[0, 1030, 60, 44, 560, 990]] });
    await pieces('star-atlas', 'figures', 2, 2, ['hare', 'carp', null, 'owl'], 0.86, clean);
  },
  async 'riso-club'() {
    await wallpaper('riso-club', { from: 'paper', quality: 80, soften: 0.6 });
    await pieces('riso-club', 'band', 2, 2, ['bear', 'stork', 'rabbit', 'dog'], 1.05);
  },
  linen: () => wallpaper('linen', { icons: { strength: 0.54, reach: 0.3, ink: [38, 46, 54], soft: true } }),
  basalt: () => wallpaper('basalt', { quality: 82 }),
};
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(jobs)) await jobs[name]();
