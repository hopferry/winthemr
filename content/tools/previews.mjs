// Paints gallery pictures and lock screens as small JPEGs (needs Chrome).
// node content/tools/previews.mjs stills|wallpapers|themes [output folder] [id,id]
// `themes` needs the fonts of Windows 11, so CI makes those; see theme.yml.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { CONTENT, evaluate, readAll } from './preview/chrome.mjs';
import { desktopScript } from './preview/desktop.mjs';

const [what, out = join(CONTENT, 'images'), only] = process.argv.slice(2);
const bare = { taskbar: false, dock: false, widgets: false };
const themes = readAll('themes').filter((t) => !only || only.split(',').includes(t.meta.id));
const jobs = {
  // The wallpaper of each theme as a picture, for the lock screen.
  stills: () => themes.filter((t) => t.lockScreen.image?.endsWith('-still')).map((t) => [`${t.meta.id}-still.jpg`, { theme: t, width: 1920, height: 1080, scale: 1, show: bare }, 0.78]),
  wallpapers: () => readAll('wallpapers').filter((w) => !only || only.split(',').includes(w.id)).map((w) => [`preview/wallpaper/${w.id}.jpg`, { theme: { wallpapers: [{ source: w.wallpaper }] }, width: 1920, height: 1080, scale: 0.25, show: bare }, 0.8]),
  themes: () => themes.map((t) => [`preview/theme/${t.meta.id}.jpg`, { theme: t, width: 1920, height: 1080, scale: 0.5 }, 0.84]),
}[what]();

// A few at a time keeps memory low.
for (let i = 0; i < jobs.length; i += 3) {
  const batch = jobs.slice(i, i + 3);
  const urls = evaluate(`${await desktopScript(JSON.stringify(batch))}; const urls=[]; for (const [, job, quality] of ${JSON.stringify(batch)}) urls.push((await paint(job)).toDataURL('image/jpeg', quality)); return urls;`);
  urls.forEach((url, k) => {
    const file = join(out, batch[k][0]);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, Buffer.from(url.split(',')[1], 'base64'));
  });
}
