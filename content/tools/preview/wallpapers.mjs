// A contact sheet of wallpapers: node wallpapers.mjs out.png [id,id] [columns]
import { readAll, shoot } from './chrome.mjs';
import { desktopScript } from './desktop.mjs';

const [out, ids = 'all', columns = 4] = process.argv.slice(2);
const list = readAll('wallpapers').filter((w) => ids === 'all' || ids.split(',').includes(w.id));
const width = Math.round(1920 / columns), height = (width * 9) / 16;
shoot(`<!doctype html><meta charset="utf-8"><style>body{margin:0;width:1920px;display:flex;flex-wrap:wrap}div{position:relative}canvas{display:block}
span{position:absolute;left:0;bottom:0;font:12px sans-serif;background:#000a;color:#fff;padding:1px 5px}</style><body><script>${await desktopScript()}
(async()=>{for(const w of ${JSON.stringify(list)}){const d=document.createElement('div');d.append(await paint({theme:{wallpapers:[{source:w.wallpaper}]},width:1920,height:1080,scale:${1 / columns},show:{taskbar:false,dock:false}}));d.append(Object.assign(document.createElement('span'),{textContent:w.id}));document.body.append(d)}})();</script>`,
out, 1920, Math.ceil(list.length / columns) * height);
