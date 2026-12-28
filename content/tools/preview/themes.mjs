// Paints built-in themes with the studio's renderer.
// node themes.mjs out.png [all|id,id|1/2] [1920x1080] [columns] [start]
import { readAll, shoot } from './chrome.mjs';
import { desktopScript } from './desktop.mjs';

const [out, ids = 'all', size = '1920x1080', columns = 2, start] = process.argv.slice(2);
const [width, height] = size.split('x').map(Number);
const part = /^(\d+)\/(\d+)$/.exec(ids); // 1/2 is the first half
const themes = readAll('themes').filter((t, i, all) => (part ? Math.floor((i * part[2]) / all.length) === part[1] - 1 : ids === 'all' || ids.split(',').includes(t.meta.id)));
const cell = Math.round(1920 / columns), scale = cell / width;
shoot(`<!doctype html><meta charset="utf-8"><style>body{margin:0;width:1920px;display:flex;flex-wrap:wrap}canvas{display:block}</style><body><script>${await desktopScript(JSON.stringify(themes))}
(async()=>{for(const theme of ${JSON.stringify(themes)})document.body.append(await paint({theme,width:${width},height:${height},scale:${scale},show:{start:${!!start}}}))})();</script>`,
out, 1920, Math.ceil(themes.length / columns) * Math.round(height * scale));
