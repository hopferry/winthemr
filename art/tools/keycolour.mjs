// Finds pictures that still show the flat magenta they were painted on, or a
// magenta stand-in of a preview: node art/tools/keycolour.mjs  (from the root)
import { globSync } from 'node:fs';
import sharp from 'sharp';

const MOST = 0.01; // of what can be seen
let bad = 0, looked = 0;
for (const file of globSync('content/{images,iconpacks}/**/*.{jpg,png}').sort()) {
  const d = await sharp(file).ensureAlpha().raw().toBuffer(); let seen = 0, key = 0;
  for (let p = 0; p < d.length; p += 4) if (d[p + 3] > 60) { seen++; if (d[p] > 215 && d[p + 2] > 215 && d[p + 1] < 90) key++; }
  looked++; if (key > Math.max(40, seen * MOST)) { bad++; console.log(`${file}: ${(key / seen * 100).toFixed(1)}% is magenta`); }
}
console.log(`${looked} pictures, ${bad} with magenta`);
process.exit(bad || !looked ? 1 : 0);
