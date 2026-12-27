// The dock, taskbar and Start layouts, each on the colours of another theme:
// node docks.mjs out.png
import { readAll, shoot } from './chrome.mjs';
import { desktopScript } from './desktop.mjs';

const themes = readAll('themes');
const jobs = readAll('docks').flatMap(({ taskbar, start, dock }, i) => {
  const { palette } = themes[i % themes.length];
  const theme = { palette, wallpapers: [{ source: { type: 'gradient', stops: ['$bg', '$accent'], angle: 135 } }], ...(taskbar && { taskbar }), ...(start && { start }), ...(dock && { dock }) };
  return [false, true].map((open) => ({ theme, width: 1366, height: 768, scale: 480 / 1366, show: { start: open } }));
});
shoot(`<!doctype html><meta charset="utf-8"><style>body{margin:0;width:1920px;display:flex;flex-wrap:wrap}canvas{display:block}</style><body><script>${await desktopScript()}
(async()=>{for(const job of ${JSON.stringify(jobs)})document.body.append(await paint(job))})();</script>`, process.argv[2], 1920, Math.ceil(jobs.length / 4) * 270);
