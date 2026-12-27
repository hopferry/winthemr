// Paints the still pictures: node content/tools/images.mjs  (needs Chrome)
// `vinyl` is the cover shown when a song has none; `dunes` is a photo-sized
// wallpaper. Both are drawn here, from shapes and one of our own shaders.
import { writeFileSync } from 'node:fs';
import { evaluate } from './preview/chrome.mjs';
import { desktopScript } from './preview/desktop.mjs';

const pictures = evaluate(`${await desktopScript()};
const canvas = (w, h) => Object.assign(document.createElement('canvas'), { width: w, height: h });
const disc = (c, r, fill) => { c.beginPath(); c.arc(256, 256, r, 0, 7); c.fillStyle = fill; c.fill(); };
const vinyl = canvas(512, 512), c = vinyl.getContext('2d');
disc(c, 256, '#121319');
for (let r = 108; r < 250; r += 2.6) { c.beginPath(); c.arc(256, 256, r, 0, 7); c.strokeStyle = 'rgba(255,255,255,' + (0.035 + 0.05 * Math.abs(Math.sin(r * 1.7))) + ')'; c.lineWidth = 1; c.stroke(); }
for (const r of [146, 198]) { c.beginPath(); c.arc(256, 256, r, 0, 7); c.strokeStyle = '#0a0b0f'; c.lineWidth = 4; c.stroke(); }
const shine = c.createConicGradient(0.5, 256, 256);
[[0, 0], [0.07, 0.2], [0.14, 0], [0.5, 0], [0.57, 0.2], [0.64, 0], [1, 0]].forEach(([at, a]) => shine.addColorStop(at, 'rgba(255,255,255,' + a + ')'));
disc(c, 252, shine);
const label = c.createLinearGradient(160, 160, 352, 352); label.addColorStop(0, '#ff8a5c'); label.addColorStop(1, '#e0447c'); disc(c, 96, label);
c.fillStyle = 'rgba(255,255,255,.85)'; for (let i = 0; i < 7; i++) { const h = [18, 34, 52, 40, 58, 30, 16][i]; c.beginPath(); c.roundRect(208 + i * 14.5, 214 - h / 2, 8, h, 4); c.fill(); }
disc(c, 10, '#121319');
const small = canvas(320, 320); small.getContext('2d').imageSmoothingQuality = 'high'; small.getContext('2d').drawImage(vinyl, 0, 0, 320, 320);
const sand = { type: 'shader', asset: 'builtin:shader/dunes', colors: ['#7E3524', '#E79A62', '#EFB98E', '#FFF1DA'], params: { haze: 0.55, ripples: 0.8 } };
const dunes = await paint({ theme: { wallpapers: [{ source: sand }] }, width: 2560, height: 1440, scale: 1, show: { taskbar: false, dock: false } });
return { vinyl: small.toDataURL('image/png'), dunes: dunes.toDataURL('image/jpeg', 0.8) };`);
for (const [name, url] of Object.entries(pictures)) {
  const [head, data] = url.split(',');
  writeFileSync(new URL(`../images/${name}.${head.includes('png') ? 'png' : 'jpg'}`, import.meta.url), Buffer.from(data, 'base64'));
}
