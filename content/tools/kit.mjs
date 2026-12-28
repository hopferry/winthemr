// Short ways to write widgets, shared by the widget and theme generators.
// Everything returns plain data in the shape of crates/theme/src/model.rs.
import { writeFileSync } from 'node:fs';

export const DISPLAY = 'Segoe UI Variable Display', TEXT = 'Segoe UI Variable Text', DIN = 'Bahnschrift', MONO = 'Cascadia Mono', SERIF = 'Georgia';

export const solid = (color) => ({ type: 'solid', color });
export const linear = (angle, ...stops) => ({ type: 'linear', stops, angle });
export const radial = (...stops) => ({ type: 'radial', stops });
export const glass = (tint = '$surface', blur = 28) => ({ type: 'glass', blur, tint });
export const fill = (f) => (f === null ? { type: 'none' } : typeof f === 'string' ? solid(f) : f);

const place = ([x, y, width, height], content, more = {}) => ({ x, y, width, height, ...more, content });
/** `box` is [x, y, width, height]. `more` sets layer fields such as opacity. */
export const shape = (box, f, radius = 0, more = {}) => {
  const { stroke, kind = 'rect', ...rest } = more;
  return place(box, { type: 'shape', shape: kind, fill: fill(f), radius, ...(stroke && { stroke: { color: stroke[0], width: stroke[1] } }) }, rest);
};
export const disc = (box, f, more = {}) => shape(box, f, 0, { kind: 'ellipse', ...more });
export const pill = (box, f, more = {}) => shape(box, f, 0, { kind: 'pill', ...more });
export const card = (w, h, radius = 24, f = glass(), more = {}) => shape([0, 0, w, h], f, radius, more);
/** `font` is [family, size, weight]. */
export const text = (box, value, [font, size, weight = 400], color = '$text', more = {}) => {
  const { align = 'left', valign = 'middle', spacing = 0, glow = 0, italic = false, lineHeight, tabular, ...rest } = more;
  return place(box, { type: 'text', text: value, style: { font, size, weight, italic, fill: fill(color), align, valign, letterSpacing: spacing, glow, ...(lineHeight && { lineHeight }), ...(tabular && { tabular }) } }, rest);
};
export const center = (box, value, font, color, more = {}) => text(box, value, font, color, { align: 'center', ...more });
export const right = (box, value, font, color, more = {}) => text(box, value, font, color, { align: 'right', ...more });
export const icon = (box, glyph, color = '$text', more = {}) => place(box, { type: 'icon', glyph, color }, more);
export const image = (box, asset, radius = 0, more = {}) => { const { tint, fit = 'cover', ...rest } = more; return place(box, { type: 'image', asset, fit, radius, ...(tint && { tint }) }, rest); };
export const gauge = (box, value, style, f = '$accent', thickness = 8, track, more = {}) =>
  place(box, { type: 'gauge', value, style, fill: fill(f), thickness, ...(track && { track }) }, more);
export const graph = (box, value, style = 'area', f = '$accent', samples = 60) => place(box, { type: 'graph', value, style, fill: fill(f), samples });
export const analog = (box, face, hands = '$text', seconds = '$accent', ticks = true) => place(box, { type: 'analogClock', face: fill(face), hands, seconds, ticks });
export const music = (box, style, bars, f = '$accent') => place(box, { type: 'visualizer', style, bars, fill: fill(f) });
export const month = (box, [font, size, weight = 400], color = '$text', today = '$accent', mark) =>
  place(box, { type: 'calendar', style: { font, size, weight, fill: fill(color), align: 'center' }, today, ...(mark && { mark }) });
export const note = (box, placeholder, [font, size, weight = 400], color = '$text', more = {}) => place(box, { type: 'note', placeholder, style: { font, size, weight, fill: fill(color), valign: 'top', ...more } }, { id: 'note' });
/** A picture turned by a live value: clock hands, needles, the moon. */
export const hand = (box, asset, value, from, to, more = {}) => image(box, asset, 0, { fit: 'contain', turn: { value, from, to }, ...more });
/** `moves` is { walk: [[cells], fps], ... }. */
export const sprite = (box, asset, [columns, rows], moves, speed = 1) => place(box, { type: 'sprite', asset, columns, rows, speed, animations: Object.fromEntries(Object.entries(moves).map(([k, [frames, fps]]) => [k, { frames, fps }])) });
/** Shows layers only while a binding is true. */
export const when = (visible) => (layers) => layers.map((l) => ({ ...l, visible: l.visible ?? visible }));
export const pet = (box, kind, speed = 1) => place(box, { type: 'pet', kind, speed });
export const launcher = (box, items, iconSize, columns = 0) => place(box, { type: 'launcher', items, iconSize, columns });

export const media = (command) => ({ type: 'media', command });
export const open = (target) => ({ type: 'open', target });
export const system = (command) => ({ type: 'system', command });
export const moving = (kind, seconds, amount = 0, when = 'always') => ({ animation: { kind, seconds, amount, when } });

/** Apps every Windows 11 PC has. The icon is one of content/icons. */
const APPS = {
  files: ['Files', 'explorer.exe', 'files'], browser: ['Browser', 'browser:', 'browser'], mail: ['Mail', 'mailto:', 'mail'], calendar: ['Calendar', 'outlookcal:', 'calendar'],
  notes: ['Notepad', 'notepad.exe', 'notes'], photos: ['Photos', 'ms-photos:', 'photos'], music: ['Music', 'shell:My Music', 'music'], video: ['Videos', 'shell:My Video', 'video'],
  terminal: ['Terminal', 'wt.exe', 'terminal'], settings: ['Settings', 'ms-settings:', 'settings'], calculator: ['Calculator', 'calculator:', 'calculator'], clock: ['Clock', 'ms-clock:', 'clock'],
  weather: ['Weather', 'bingweather:', 'weather'], downloads: ['Downloads', 'shell:Downloads', 'downloads'], documents: ['Documents', 'shell:Personal', 'documents'], paint: ['Paint', 'mspaint.exe', 'paint'],
  camera: ['Camera', 'microsoft.windows.camera:', 'camera'], store: ['Store', 'ms-windows-store:', 'store'], trash: ['Recycle Bin', 'shell:RecycleBinFolder', 'trash'],
};
/** `look` is '', '-light' or '-dark'. */
export const apps = (names, look = '') => names.split(' ').map((n) => ({ name: APPS[n][0], icon: `builtin:icon/${APPS[n][2]}${look}`, action: open(APPS[n][1]) }));

export const widget = (id, name, size, layers, more = {}) => ({ id, name, width: size[0], height: size[1], ...more, layers });

const ROUND = (_, v) => (typeof v === 'number' ? Math.round(v * 1000) / 1000 : v);
/** Two levels of indentation at most, so files stay readable and small. */
export const save = (folder, id, data) => {
  const lines = JSON.stringify(data, ROUND, 1).split('\n');
  let out = '';
  for (const line of lines) {
    const depth = /^ */.exec(line)[0].length;
    const closes = /^[\]}]/.test(line.trim());
    if (depth > 3 || (depth === 3 && closes)) out += (/[,]$/.test(out) ? ' ' : '') + line.trim(); else out += `\n${' '.repeat(depth)}${line.trim()}`;
  }
  writeFileSync(new URL(`../${folder}/${id}.json`, import.meta.url), `${out.trim()}\n`);
};
