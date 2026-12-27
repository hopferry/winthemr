// A contact sheet of the built-in widgets: node widgets.mjs out.png [id,id]
import { readAll, shoot } from './chrome.mjs';
import { desktopScript } from './desktop.mjs';

const [out, ids] = process.argv.slice(2);
const presets = readAll('widgets').filter((w) => !ids || ids.split(',').includes(w.id));
// Fills rows from left to right, like text.
const WIDTH = 1920, GAP = 36;
let x = GAP, y = GAP, row = 0;
const widgets = presets.map(({ widget }) => {
  if (x + widget.width + GAP > WIDTH) { x = GAP; y += row + GAP; row = 0; }
  const placed = { ...widget, anchor: 'topLeft', x, y };
  x += widget.width + GAP; row = Math.max(row, widget.height);
  return placed;
});
const height = y + row + GAP;
const theme = { widgets, wallpapers: [{ source: { type: 'shader', asset: 'builtin:shader/aurora', colors: ['#0A1230', '#35F2A1', '#8A5CFF', '#E8F0FF'] } }] };
shoot(`<!doctype html><meta charset="utf-8"><style>body{margin:0}canvas{display:block}</style><body><script>${await desktopScript()}
paint(${JSON.stringify({ theme, width: WIDTH, height, scale: 1, show: { taskbar: false, dock: false } })}).then((c)=>document.body.append(c));</script>`, out, WIDTH, height);
