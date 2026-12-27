// A contact sheet of wallpapers: node wallpapers.mjs out.png [id,id] [columns] [width] [time]
import { readAll, shoot } from './chrome.mjs';
import { BROWSER, images, shaderData } from './wallpaper-page.mjs';

const [out, ids, columns = 4, width = 480, time = 12] = process.argv.slice(2);
const list = readAll('wallpapers').filter((w) => !ids || ids === 'all' || ids.split(',').includes(w.id));
const height = Math.round((width * 9) / 16), rows = Math.ceil(list.length / columns);
// Presets are drawn with the default palette unless they bring their own colours.
const palette = { accent: '#7C5CFF', accent2: '#22D3EE', bg: '#0E0F1A', surface: '#1B1D2ECC', text: '#F4F5FF', muted: '#9AA0BF' };
shoot(`<!doctype html><meta charset="utf-8"><style>body{margin:0;display:grid;grid-template-columns:repeat(${columns},${width}px)}
div{position:relative}canvas{display:block}span{position:absolute;left:0;bottom:0;font:12px sans-serif;background:#000a;color:#fff;padding:1px 5px}</style><body><script>
const shaders=${JSON.stringify(shaderData())}, images=${JSON.stringify(images())};${BROWSER}
(async()=>{for(const w of ${JSON.stringify(list)}){const d=document.createElement('div');d.innerHTML='<canvas width=${width} height=${height}></canvas><span></span>';d.lastChild.textContent=w.id;document.body.append(d);await drawWallpaper(d.firstChild,w.wallpaper,${JSON.stringify(palette)},${time})}})();
</script>`, out, columns * width, rows * height);
