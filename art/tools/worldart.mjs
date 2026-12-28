// Cuts and places the painted parts of the built-in worlds into content/images/<world>/.
// Run from the repository root: node art/tools/worldart.mjs [world...]
import { mkdirSync } from 'node:fs';
import sharp from 'sharp';
import { cells, cutout, image, load } from './process.mjs';

const RAW = 'art/raw', OUT = 'content/images';
const report = (name, i) => console.log(name.padEnd(28), `${i.width}x${i.height}`, `${Math.round(i.size / 1024)} KB`);
/** A finished picture as a wallpaper; `trim` takes painted paper edges off. */
async function wallpaper(world, { from = 'key', name = 'wallpaper', trim = 0, quality = 88 } = {}) {
  mkdirSync(`${OUT}/${world}`, { recursive: true });
  const input = sharp(`${RAW}/${world}/${from}/out.png`), { width: w, height: h } = await input.metadata(), side = Math.round(trim * 16 / 9);
  report(`${world}/${name}`, await input.extract({ left: side, top: trim, width: w - side * 2, height: h - trim * 2 }).resize(1920, 1080, { fit: 'cover', kernel: 'lanczos3' }).sharpen({ sigma: 0.7 })
    .jpeg({ quality, mozjpeg: true, chromaSubsampling: '4:4:4' }).toFile(`${OUT}/${world}/${name}.jpg`));
}
const buffer = (img) => image(img).png().toBuffer();
async function part(world, name, input, resize) {
  report(`${world}/${name}`, await sharp(input).resize(resize).png({ palette: true, quality: 92, dither: 0.6, compressionLevel: 9, effort: 10 }).toFile(`${OUT}/${world}/${name}.png`));
}
/** A sheet of single pieces; `names` go row by row. */
async function pieces(world, from, columns, rows, names, scale) {
  const all = cells(cutout(await load(`${RAW}/${world}/${from}/out.png`)), columns, rows);
  for (const [i, name] of names.entries()) if (name) await part(world, name, await buffer(all[i]), { width: Math.round(all[i].w * scale) });
}

const jobs = {
  linen: () => wallpaper('linen'),
  basalt: () => wallpaper('basalt', { quality: 82 }),
};
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(jobs)) await jobs[name]();
