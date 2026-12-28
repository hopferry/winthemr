// Seven of the built-in themes: node content/tools/worlds.mjs
// Each is one world by one hand; see docs/ART.md. The pictures come from art/tools/worldart.mjs.
import { readFileSync } from 'node:fs';
import { DISPLAY, MONO, center, save, shape, solid, system, text } from './kit.mjs';

const GOTISCH = 'Grenze Gotisch', AVERIA = 'Averia Serif Libre';
const picture = (world, name = 'wallpaper') => `builtin:image/${world}/${name}`;
/** One of the built-in widgets, in a place. */
const preset = (id, more, font) => { const file = readFileSync(new URL(`../widgets/${id}.json`, import.meta.url), 'utf8'); return { ...JSON.parse(font ? file.replaceAll(`"${AVERIA}"`, `"${font}"`) : file).widget, ...more }; };
const at = (anchor, x, y) => ({ anchor, x, y });
const terminal = (background, foreground, cursor, selection, ansi, more = {}) => ({ background, foreground, cursor, selection, ansi: ansi.split(' ').map((c) => `#${c}`), font: MONO, ...more });
/** Dark or light Windows with matching accents. */
const windows = (dark, more = {}) => ({ accent: '$accent', darkApps: dark, darkSystem: dark, transparency: true, ...more });
/** The normal Windows taskbar, only tinted. */
const tinted = (color, more = {}) => ({ styled: true, mode: 'full', background: solid(color), text: '$text', indicator: 'line', indicatorColor: '$accent', ...more });

const scene = (world, more) => [{ source: { type: 'scene', background: picture(world), ...more } }];
/** An actor: `box` is [x of its middle, y of its feet, width, height]. */
const actor = (id, [x, y, width, height], look, more = {}) => ({ id, x, y, width, height, look, ...more });
const still = (world, name) => ({ type: 'picture', asset: picture(world, name) });
const sheet = (world, name, columns, rows, moves) => ({ type: 'sprite', asset: picture(world, name), columns, rows, animations: Object.fromEntries(Object.entries(moves).map(([k, [frames, fps, more]]) => [k, { frames, fps, ...more }])) });
const loop = (kind, amount, seconds) => ({ type: 'loop', kind, amount, seconds });
const step = (what, after = 0) => ({ after, do: what });

// ---- Paper Garden: a few leaves of the bed stand free and move -----------
const LEAVES = [
  ['fern', 1108, 1150, 351, 484, 2.2, 7.5], ['broad', 905, 1150, 316, 422, 1.4, 9], ['curl', 742, 1130, 203, 392, 2.4, 6.2], ['sprig', 1330, 1130, 278, 372, 2, 8.3],
  ['blades', 560, 1190, 334, 345, 1.8, 6.8], ['poppy', 668, 1165, 264, 486, 1.6, 10]];
const garden = scene('paper-garden', { parallax: 7,
  zones: [{ id: 'air', points: [[720, 240], [1500, 160], [1820, 420], [1700, 760], [900, 700]] }],
  actors: [
    ...LEAVES.map(([name, x, y, w, h, amount, seconds, flip], i) => actor(`${name}-${i + 1}`, [x, y, w, h], still('paper-garden', name), { z: name === 'poppy' ? 5 : 10 + i, depth: 0.4 + (i % 3) * 0.3, tags: ['leaf'], moves: [loop('sway', amount, seconds)], hover: { scale: 1 }, ...(flip && { flip }) })),
    actor('moth', [1180, 420, 110, 110], sheet('paper-garden', 'moth', 3, 2, { idle: [[4, 4, 4, 4, 5], 1.2], walk: [[0, 1, 2, 1], 11], sleep: [[4], 1] }), { z: 40, zone: 'air', moves: [{ type: 'flee', target: 'pointer', speed: 260, distance: 120 }, { type: 'wander', zone: 'air', speed: 95, rest: 9 }] }),
  ],
  rules: [{ name: 'Leaves give way', when: [{ type: 'hoverStart', actor: 'leaf' }], run: [step({ type: 'tween', actor: 'leaf', property: 'rotation', to: 5, seconds: 0.35, ease: 'smooth' }), step({ type: 'tween', actor: 'leaf', property: 'rotation', to: 0, seconds: 1.6, ease: 'spring' }, 0.4)] }],
});

// ---- Linocut Woods: a fox that comes and goes, and a crow -----------------
const woods = scene('linocut-woods', {
  actors: [
    actor('fox', [900, 962, 300, 222], sheet('linocut-woods', 'fox', 4, 2, { walk: [[0, 1, 2, 3], 7], idle: [[5, 5, 5, 5, 5, 4, 4, 6, 6, 4], 0.45], sleep: [[7], 1] }), { z: 20, hover: { scale: 1 } }),
    actor('crow', [-220, 420, 210, 190], sheet('linocut-woods', 'crow', 4, 1, { walk: [[0, 1, 2, 3], 6], idle: [[0, 1, 2, 3], 6] }), { z: 30 }),
  ],
  rules: [
    { name: 'The fox goes, and comes back', when: [{ type: 'every', seconds: 170, vary: 90 }, { type: 'click', actor: 'fox' }], cooldown: 110,
      run: [step({ type: 'moveTo', actor: 'fox', x: 2150, y: 985, seconds: 11, ease: 'linear' }), step({ type: 'moveTo', actor: 'fox', x: -260, y: 975, seconds: 0 }, 70), step({ type: 'moveTo', actor: 'fox', x: 900, y: 962, seconds: 11, ease: 'linear' }, 72)] },
    { name: 'A crow crosses', when: [{ type: 'every', seconds: 65, vary: 80 }],
      run: [step({ type: 'moveTo', actor: 'crow', x: 2160, y: 250, seconds: 15, ease: 'linear' }), step({ type: 'moveTo', actor: 'crow', x: -220, y: 420, seconds: 0 }, 16)] },
  ],
});

// ---- Star Atlas: the chart answers when it is touched ---------------------
const HERON = { a: [1404, 49], b: [1466, 110], c: [1404, 171], d: [1325, 243], e: [1512, 300], f: [1566, 424], g: [1703, 390], h: [1775, 503], i: [1788, 644], j: [1339, 566], k: [1556, 709], l: [1526, 874] };
const joined = (stars, pairs, [left, top], ink, gap = 24) => pairs.split(' ').map(([p, q]) => {
  const [x, y] = stars[p], [u, v] = stars[q], long = Math.hypot(u - x, v - y) - gap * 2;
  return shape([(x + u) / 2 - left - long / 2, (y + v) / 2 - top - 1.75, long, 3.5], ink, 1.75, { rotation: +(Math.atan2(v - y, u - x) * 180 / Math.PI).toFixed(2) });
});
const fade = (actorId, to, seconds, after = 0) => step({ type: 'tween', actor: actorId, property: 'opacity', to, seconds, ease: 'smooth' }, after);
/** Figure, its place, its size, and the printed star that calls it. */
const FIGURES = [['hare', 850, 470, 478, 286, 723, 293], ['carp', 800, 960, 392, 270, 762, 846], ['owl', 1010, 800, 440, 318, 1054, 615]];
const atlas = scene('star-atlas', {
  actors: [
    ...FIGURES.flatMap(([name, x, y, w, h, sx, sy]) => [actor(name, [x, y, w, h], still('star-atlas', name), { z: 5, opacity: 0 }), actor(`star-of-the-${name}`, [sx, sy + 32, 64, 64], { type: 'area' }, { z: 20, hover: { scale: 1 } })]),
    actor('lines', [1560, 900, 520, 880], { type: 'layers', layers: joined(HERON, 'ab bc cd de eg gh hi ef fk kl fj', [1300, 20], '#FFF1CC') }, { z: 6, opacity: 0 }),
    actor('heron', [1560, 620, 470, 400], { type: 'area' }, { z: 10, hover: { scale: 1 } }),
  ],
  rules: [
    { name: 'The heron joins its stars', when: [{ type: 'hoverStart', actor: 'heron' }, { type: 'every', seconds: 80, vary: 60 }], cooldown: 9, run: [fade('lines', 0.9, 1.4), fade('lines', 0, 3, 8)] },
    ...FIGURES.map(([name], i) => ({ name: `The ${name} appears`, when: [{ type: 'hoverStart', actor: `star-of-the-${name}` }, { type: 'every', seconds: 130 + i * 55, vary: 120 }], cooldown: 15, run: [fade(name, 0.85, 2.2), fade(name, 0, 4, 11)] })),
  ],
});

// ---- Riso Club: four musicians, each on a beat of its own -----------------
const BAND = [['stork', 850, 1004, 510, 534, 2, 2.6, 3], ['rabbit', 1165, 1012, 478, 548, 3, 1.9, 4], ['bear', 1690, 1006, 500, 592, 1.6, 3.1, 2], ['dog', 1425, 1016, 452, 540, 3.2, 2.2, 5]];
const club = scene('riso-club', { actors: BAND.map(([name, x, y, w, h, amount, seconds, z]) => actor(name, [x, y, w, h], still('riso-club', name), { z, tags: ['band'], hover: { scale: 1.02 }, moves: [loop('sway', amount, seconds), { type: 'dance', amount: 34 }] })),
  rules: [{ name: 'Encore', when: [{ type: 'click', actor: 'band' }], cooldown: 0.4, run: [step({ type: 'burst', actor: 'band', style: 'notes', colors: ['#FFE800', '#FF48A0', '#FFFFFF'] })] }] });

const WORLDS = [
  // Aurora over a dark lake. The sky moves, the clock is thin, and that is all.
  { meta: ['northern-lights', 'Northern Lights', 'A moving sky and thin type. Nothing else.', 'dark calm clean moving'],
    palette: { accent: '#58D6A6', accent2: '#7E86E8', bg: '#0A1230', surface: '#101A3E', text: '#F2F6FF', muted: '#B3BEDF' },
    wallpapers: [{ source: { type: 'shader', asset: 'builtin:shader/aurora', colors: ['#0A1230', '#35F2A1', '#8A5CFF', '#E8F0FF'] } }],
    widgets: [{ id: 'clock', name: 'Thin Time', width: 560, height: 196, ...at('top', 0, 72), clickThrough: true,
      layers: [center([0, 0, 560, 146], '{time:HH:mm}', [DISPLAY, 132, 200], '$text', { spacing: -4 }), center([0, 148, 560, 36], '{date:dddd, d MMMM}', [DISPLAY, 24, 400])] }],
    taskbar: {}, mouse: { cursors: { builtin: 'nimbus', fill: '#F2F6FF', outline: '#1B2550' } }, windows: windows(true), sounds: { pack: 'glass' }, lockScreen: { image: 'builtin:image/northern-lights-still' },
    terminal: terminal('#0A1230', '#E6ECFF', '#58D6A6', '#2B3A6E', '1A2348 F07A8C 58D6A6 F0CE86 6FA0F0 A79BF0 63D3DA C9D3F2 5C6A9C FF9AAA 85EBC2 FFE0A6 96BCFF C4BBFF 90EAF0 FFFFFF') },

  // A quiet room in the morning. No widgets on purpose.
  { meta: ['linen', 'Linen', 'A stoneware jug, one branch and daylight on linen.', 'light calm clean still'],
    palette: { accent: '#5E7C93', accent2: '#B57F7C', bg: '#C9CCCF', surface: '#E9EBEC', text: '#26303A', muted: '#55606A' },
    wallpapers: [{ source: { type: 'image', asset: picture('linen') } }], widgets: [],
    taskbar: tinted('#E4E7E9F2'), mouse: { cursors: { builtin: 'nimbus', fill: '#FFFFFF', outline: '#46586A' } }, windows: windows(false), sounds: { pack: 'soft' },
    terminal: terminal('#ECEEEF', '#26303A', '#5E7C93', '#CBD5DD', '26303A A8433F 47704F 86651E 3F6A8F 80527E 34716F 5F6970 55606A B24742 487551 836118 416F98 85557F 357674 26303A') },

  // Real cut paper, layered and lit from the window.
  { meta: ['paper-garden', 'Paper Garden', 'Foxglove, fern and a moth, all cut from paper.', 'dark craft nature moving'],
    performance: { maxFps: 18 }, // slow enough for paper, and half the work
    palette: { accent: '#F0766A', accent2: '#9DB56B', bg: '#123420', surface: '#1B432A', text: '#F6EFDC', muted: '#B9C8AC' },
    wallpapers: garden,
    widgets: [{ id: 'clock', name: 'Clock', width: 520, height: 190, ...at('topLeft', 150, 76), clickThrough: true,
      layers: [text([0, 0, 520, 128], '{time:H:mm}', [AVERIA, 124, 300]), text([6, 134, 514, 44], '{date:dddd, d MMMM}', [AVERIA, 29, 400])] }],
    taskbar: tinted('#0F2C1BEB'), mouse: { cursors: { builtin: 'paper', fill: '#F6EFDC', outline: '#1D3B27' } }, windows: windows(true), sounds: { pack: 'wood' },
    terminal: terminal('#102C1B', '#F2ECDA', '#F0766A', '#2F5B3D', '1B432A F0867B 9FC27B E6C97E 8DB7CF DB9DB6 86C7AE D9DCC6 6F9079 FF9F95 B9D997 F5DC9C AAD0E5 EDB8CC A6DEC9 FFFBF0') },

  // Two inks on white paper.
  { meta: ['linocut-woods', 'Linocut Woods', 'A winter wood in two inks. Wait for the fox.', 'light craft nature moving'],
    palette: { accent: '#B9471B', accent2: '#2B3B52', bg: '#F1EFEB', surface: '#FFFFFF', text: '#25324A', muted: '#566076' },
    wallpapers: woods,
    widgets: [{ id: 'almanac', name: 'Almanac', width: 420, height: 250, ...at('topLeft', 360, 44), clickThrough: true,
      layers: [text([0, 0, 420, 60], '{date:dddd}', [GOTISCH, 48, 500]), text([0, 44, 300, 178], '{date:d}', [GOTISCH, 176, 600], '$accent', { spacing: -4 }), text([0, 206, 420, 40], '{date:MMMM}, {time:H:mm}', [GOTISCH, 29, 400])] }],
    taskbar: tinted('#F4F2EEF2'), mouse: { cursors: { builtin: 'nib', fill: '#FFFFFF', outline: '#25324A' } }, windows: windows(false), sounds: { pack: 'wood' },
    terminal: terminal('#F5F3EF', '#25324A', '#B9471B', '#D5D9E0', '25324A A83A22 3F6B4F 80601C 2F5D8C 7B4A72 2D6A70 5C6476 566076 B9471B 47744F 806220 3D6A9A 85557C 34727A 25324A') },

  // An old engraved chart. The moon dial is the only instrument on it.
  { meta: ['star-atlas', 'Star Atlas', 'An engraved sky. Touch a star and see who lives there.', 'dark antique magic moving'],
    palette: { accent: '#D9B36C', accent2: '#B8604F', bg: '#0D2040', surface: '#152C52', text: '#F1E6CB', muted: '#B9BCC2' },
    wallpapers: atlas, widgets: [preset('moon-dial', at('bottomLeft', 130, -96))],
    taskbar: tinted('#0B1B36F0'), mouse: { cursors: { builtin: 'nib', fill: '#F1E6CB', outline: '#0D2040' } }, windows: windows(true), sounds: { pack: 'glass' },
    terminal: terminal('#0D2040', '#EFE5CC', '#D9B36C', '#2A4674', '152C52 DE8474 93B58A D9B36C 87ABD6 BF9CC9 84BDBE D8D3C2 7587A6 EFA092 AECBA5 EBCB8C A9C5E8 D6B8DD A4D5D5 FBF5E6') },

  // Three inks and a brass band.
  { meta: ['riso-club', 'Riso Club', 'A happy little band, printed in three loud inks.', 'light music bold moving'],
    performance: { maxFps: 12 }, // like stop motion, and a third of the work
    palette: { accent: '#FFE800', accent2: '#FF7DBB', bg: '#0F3FE0', surface: '#FFF6EC', text: '#FFFFFF', muted: '#D6DFFF' },
    wallpapers: club,
    widgets: [{ id: 'poster', name: 'Day Poster', width: 620, height: 190, ...at('topLeft', 140, 70), rotation: -4, clickThrough: true,
      layers: [text([0, 0, 620, 126], '{date:dddd}', ['Shrikhand', 100, 400], '$accent'), text([6, 126, 614, 52], '{date:d MMMM}, {time:H:mm}', ['Shrikhand', 34, 400])] }, preset('record-sleeve', { ...at('bottomLeft', 118, -76), scale: 0.8 }, 'Shrikhand')],
    taskbar: tinted('#0A2FB3F0'), mouse: { cursors: { builtin: 'facet', fill: '#FFE800', outline: '#0A1E78' } }, windows: windows(true, { accent: '#D61F79' }), sounds: { pack: 'retro' },
    terminal: terminal('#0A1E78', '#FFF6EC', '#FFE800', '#2A46C8', '142B94 FF82BE 8FE388 FFE800 8FB2FF FF9BD0 7FE3F0 E6EBFF 7C90E0 FFA5D2 B2F0AC FFF06B B0C9FF FFBDE0 A9EFF7 FFFFFF') },

  // Stone, close up. Dark, matt and silent.
  { meta: ['basalt', 'Basalt', 'Dark stone with one vein of quartz.', 'dark calm clean still'],
    palette: { accent: '#C9973F', accent2: '#8D979E', bg: '#24272A', surface: '#2E3235', text: '#ECEDED', muted: '#A9AFB2' },
    wallpapers: [{ source: { type: 'image', asset: picture('basalt') } }], widgets: [],
    taskbar: tinted('#1D2022EB'), mouse: { cursors: { builtin: 'nimbus', fill: '#26292B', outline: '#E8E9E8' } }, windows: windows(true), sounds: { pack: 'wood' },
    terminal: terminal('#202325', '#E4E5E4', '#C9973F', '#454B50', '2E3235 D4776B 8FB07C D6AE5E 7FA3C4 B794B8 82B5B2 C9CDCE 747C81 E8968B A9CB95 EBC879 9ABFE0 D0AFD1 9CD0CC F5F5F4') },
];

for (const { meta: [id, name, description, tags], ...theme } of WORLDS) {
  const { lockScreen = { image: picture(id) }, icons, ...rest } = theme;
  save('themes', id, { format: 1, meta: { id, name, author: 'WinThemr', description, version: '1.0.0', tags: tags.split(' '), preview: `builtin:preview/theme/${id}` }, ...rest, icons: { pack: { builtin: `builtin:iconpack/${id}` }, ...icons }, lockScreen, hotkeys: [{ keys: 'Ctrl+Alt+W', action: system('studio') }] });
  // The painted ones can also be picked as a wallpaper alone.
  if (theme.wallpapers[0].source.type !== 'shader') save('wallpapers', id, { id, name, description, tags: tags.split(' '), wallpaper: theme.wallpapers[0].source });
}
console.log(`${WORLDS.length} worlds`);
