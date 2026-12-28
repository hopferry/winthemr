// Seven of the built-in themes: node content/tools/worlds.mjs
// Each is one world by one hand; see docs/ART.md. The pictures come from art/tools/worldart.mjs.
import { DISPLAY, MONO, center, save, solid, system } from './kit.mjs';

const picture = (world, name = 'wallpaper') => `builtin:image/${world}/${name}`;
const at = (anchor, x, y) => ({ anchor, x, y });
const terminal = (background, foreground, cursor, selection, ansi, more = {}) => ({ background, foreground, cursor, selection, ansi: ansi.split(' ').map((c) => `#${c}`), font: MONO, ...more });
/** Dark or light Windows with matching accents. */
const windows = (dark, more = {}) => ({ accent: '$accent', darkApps: dark, darkSystem: dark, transparency: true, ...more });
/** The normal Windows taskbar, only tinted. */
const tinted = (color, more = {}) => ({ styled: true, mode: 'full', background: solid(color), text: '$text', indicator: 'line', indicatorColor: '$accent', ...more });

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

  // Stone, close up. Dark, matt and silent.
  { meta: ['basalt', 'Basalt', 'Dark stone with one vein of quartz.', 'dark calm clean still'],
    palette: { accent: '#C9973F', accent2: '#8D979E', bg: '#24272A', surface: '#2E3235', text: '#ECEDED', muted: '#A9AFB2' },
    wallpapers: [{ source: { type: 'image', asset: picture('basalt') } }], widgets: [],
    taskbar: tinted('#1D2022EB'), mouse: { cursors: { builtin: 'nimbus', fill: '#26292B', outline: '#E8E9E8' } }, windows: windows(true), sounds: { pack: 'wood' },
    terminal: terminal('#202325', '#E4E5E4', '#C9973F', '#454B50', '2E3235 D4776B 8FB07C D6AE5E 7FA3C4 B794B8 82B5B2 C9CDCE 747C81 E8968B A9CB95 EBC879 9ABFE0 D0AFD1 9CD0CC F5F5F4') },
];

for (const { meta: [id, name, description, tags], ...theme } of WORLDS) {
  const { lockScreen = { image: theme.wallpapers[0].source.asset }, icons, ...rest } = theme;
  save('themes', id, { format: 1, meta: { id, name, author: 'WinThemr', description, version: '1.0.0', tags: tags.split(' '), preview: `builtin:preview/theme/${id}` }, ...rest, icons: { pack: { builtin: `builtin:iconpack/${id}` }, ...icons }, lockScreen, hotkeys: [{ keys: 'Ctrl+Alt+W', action: system('studio') }] });
}
console.log(`${WORLDS.length} worlds`);
