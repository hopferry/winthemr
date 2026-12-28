// Frames of a theme in motion on one sheet, to see what a scene does.
// node film.mjs out.png <id> 1,5,20 [x,y of the pointer] [1920x1080]
import { readAll, shoot } from './chrome.mjs';
import { desktopScript } from './desktop.mjs';

const [out, id, seconds = '1,4,8,12', pointer, size = '1920x1080'] = process.argv.slice(2);
const [width, height] = size.split('x').map(Number), times = seconds.split(',').map(Number);
const theme = readAll('themes').find((t) => t.meta.id === id), mouse = pointer && Object.fromEntries(pointer.split(',').map((n, i) => ['xy'[i], +n]));
const cell = 960, scale = cell / width;
shoot(`<!doctype html><meta charset="utf-8"><style>body{margin:0;width:1920px;display:flex;flex-wrap:wrap}canvas{display:block}</style><body><script>${await desktopScript(JSON.stringify(theme))}
film(${JSON.stringify({ theme, width, height, scale, mouse })},${JSON.stringify(times)}).then((all)=>document.body.append(...all));</script>`,
out, 1920, Math.ceil(times.length / 2) * Math.round(height * scale));
