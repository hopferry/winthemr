// The built-in themes: node content/tools/themes.mjs
// Each one has its own layout, type and materials; none is a recolour.
import { DISPLAY, TEXT, DIN, MONO, SERIF, analog, apps, card, center, disc, gauge, glass, graph, icon, image, launcher, linear, media, month, moving, music, note, pet, pill, radial, right, save, shape, solid, system, text, widget } from './kit.mjs';
import { readFileSync } from 'node:fs';

const wallpaper = (id) => [{ source: JSON.parse(readFileSync(new URL(`../wallpapers/${id}.json`, import.meta.url), 'utf8')).wallpaper }];
const at = (anchor, x, y) => ({ anchor, x, y });
const through = { clickThrough: true };
const EMOJI = ['Segoe UI Emoji', 40];
const terminal = (background, foreground, cursor, selection, ansi, more = {}) => ({ background, foreground, cursor, selection, ansi: ansi.split(' ').map((c) => `#${c}`), font: MONO, ...more });
/** Dark or light Windows with matching accents. */
const windows = (dark, more = {}) => ({ accent: '$accent', darkApps: dark, darkSystem: dark, transparency: true, ...more });

const THEMES = [
  // Glass over a moving sky. Light type, wide margins, everything floats.
  { meta: ['northern-lights', 'Northern Lights', 'Thin type and clear glass under a moving sky.', 'dark calm glass'],
    palette: { accent: '#3DF0A6', accent2: '#9B7BFF', bg: '#0A1230', surface: '#101A3EB3', text: '#F2F6FF', muted: '#B3BEDF' },
    wallpapers: wallpaper('aurora'),
    widgets: [
      widget('clock', 'Clock', [560, 196], [center([0, 0, 560, 146], '{time:HH:mm}', [DISPLAY, 132, 200], '$text', { spacing: -4 }), center([0, 148, 560, 36], '{date:dddd, d MMMM}', [DISPLAY, 24, 400])], { ...at('top', 0, 72), ...through }),
      widget('music', 'Now Playing', [340, 92], [card(340, 92, 26), image([14, 14, 64, 64], '{media.art|builtin:image/vinyl}', 16), text([94, 16, 170, 26], '{media.title|Nothing playing}', [DISPLAY, 17, 600]), text([94, 42, 170, 20], '{media.artist|Play something nice}', [TEXT, 13], '$muted'),
        gauge([94, 70, 170, 4], '{media.percent}', 'bar', linear(90, '$accent', '$accent2')), icon([288, 34, 26, 26], '{media.playing:E769/E768|E768}', '$text', { onClick: media('playPause') })], at('bottomLeft', 32, -92)),
      widget('weather', 'Weather', [280, 92], [card(280, 92, 26), text([24, 14, 96, 64], '{weather.temp:0|--}°', [DISPLAY, 48, 300]), text([126, 18, 100, 26], '{weather.text|Weather}', [TEXT, 15, 600]), text([126, 44, 100, 22], '{weather.city|Your city}', [TEXT, 13], '$muted'), center([220, 20, 48, 52], '{weather.icon|⛅}', ['Segoe UI Emoji', 30])], at('bottomRight', -32, -92)),
      widget('rings', 'System', [232, 92], [card(232, 92, 26), ...['cpu', 'ram', 'battery'].flatMap((s, i) => [gauge([18 + i * 68, 12, 60, 60], `{${s}.percent}`, 'ring', ['$accent', '$accent2', '$text'][i], 5), center([18 + i * 68, 32, 60, 20], ['CPU', 'RAM', 'BAT'][i], [TEXT, 12, 600])])], at('bottom', 0, -92)),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'floating', background: glass('#0F1838A6', 34), border: { color: '#FFFFFF24', width: 1 }, radius: 18, margin: 10, height: 50, itemSpacing: 2, indicator: 'glow', indicatorColor: '$accent', text: '$text' },
    start: { mode: 'styled', background: glass('#0F1838CC', 40), border: { color: '#FFFFFF24', width: 1 }, radius: 24, text: '$text' },
    mouse: { cursors: { builtin: 'nimbus' }, trail: { style: 'comet', colors: ['$accent', '$accent2'], length: 0.35, size: 5 }, click: { style: 'ripple', colors: ['$accent'], size: 52 } },
    windows: windows(true, { corners: 'round', backdrop: 'mica', borderColor: '#2B3A6E' }), sounds: { pack: 'glass' },
    terminal: terminal('#0A1230', '#E6ECFF', '#3DF0A6', '#2B3A6E', '1A2348 FF6B8B 3DF0A6 FFD479 6FA8FF B79BFF 58E1E8 C9D3F2 5C6A9C FF8FA8 7CF7C4 FFE2A3 96C1FF CDB9FF 8CF0F4 FFFFFF', { opacity: 88 }) },

  // Daylight, paper and serif. A dock down the left side instead of a taskbar.
  { meta: ['paper-hills', 'Paper Hills', 'Cut paper, warm light and a dock you can reach with one thumb.', 'light craft calm'],
    palette: { accent: '#C4592B', accent2: '#2F5D50', bg: '#F7EFDF', surface: '#FFFAF0', text: '#26352D', muted: '#5E6A5F' },
    wallpapers: wallpaper('cutout'),
    widgets: [
      widget('poster', 'Date', [520, 172], [text([0, 0, 520, 104], '{date:dddd}', [SERIF, 82, 400], '$text', { italic: true }), shape([4, 114, 72, 4], '$accent', 2), text([4, 126, 516, 38], '{date:d MMMM}, {time:HH:mm}', [SERIF, 26])], { ...at('topLeft', 136, 64), ...through }),
      widget('page', 'Calendar page', [172, 200], [shape([5, 6, 172, 200], '#00000026', 6, { rotation: 1 }), shape([0, 0, 172, 200], '$surface', 6), shape([0, 0, 172, 46], '$accent', 6), shape([0, 24, 172, 22], '$accent'), center([0, 6, 172, 34], '{date:MMMM}', [SERIF, 19, 700], '#FFFFFF'),
        center([0, 50, 172, 102], '{date:d}', [SERIF, 84, 400]), center([0, 156, 172, 28], 'week {date:w}', [SERIF, 16], '$muted', { italic: true })], { ...at('bottomRight', -64, -64), rotation: 2.5 }),
      widget('slip', 'Daily line', [360, 116], [shape([4, 5, 360, 116], '#00000026', 4), shape([0, 0, 360, 116], '$surface', 4), shape([0, 0, 8, 116], '$accent2', 0), text([32, 10, 304, 96], '{quote}', [SERIF, 21], '$text', { italic: true })], { ...at('bottomLeft', 136, -72), rotation: -1.2 }),
      widget('almanac', 'Weather slip', [240, 116], [shape([4, 5, 240, 116], '#00000026', 4), shape([0, 0, 240, 116], '$surface', 4), text([24, 16, 120, 60], '{weather.temp:0|--}°', [SERIF, 48]), center([146, 18, 72, 56], '{weather.icon|⛅}', EMOJI), text([24, 78, 196, 24], '{weather.text|Look outside}', [SERIF, 16], '$muted', { italic: true })], { ...at('bottomRight', -300, -72), rotation: 1 }),
    ],
    taskbar: { autoHide: true },
    start: { mode: 'replacement', layout: 'grid', background: solid('$surface'), border: { color: '#26352D22', width: 1 }, radius: 10, text: '$text', columns: 5, animation: 'slide' },
    dock: { enabled: true, edge: 'left', items: apps('files browser mail notes photos music calculator settings', '-dark'), iconSize: 44, magnify: 1.25, spacing: 12, padding: 12, margin: 20, radius: 12, background: solid('$surface'), border: { color: '#26352D1F', width: 1 }, indicator: 'dot', replaceTaskbar: true },
    mouse: { cursors: { builtin: 'leaf' }, click: { style: 'burst', colors: ['$accent', '$accent2', '#F2A65A'], size: 54 } },
    windows: windows(false, { corners: 'roundSmall', titleBarColor: '#F3E9D4', titleTextColor: '$text' }), sounds: { pack: 'wood' },
    terminal: terminal('#FBF4E6', '#26352D', '#C4592B', '#E6D9BD', '26352D B03A2E 2F6B4F 9A6A12 2C5F8A 8A3F6B 2A7472 6B6552 5E6A5F C4592B 3D8463 B07E1E 3B78AB A3557F 38908C 26352D') },

  // The night road. Neon tubes, wide type, islands on the taskbar.
  { meta: ['night-drive', 'Night Drive', 'Neon tubes, a striped sun and the volume turned up.', 'dark neon retro music'],
    palette: { accent: '#FF4FAE', accent2: '#35E9FF', bg: '#12062E', surface: '#1A0A3DD9', text: '#FFF2FB', muted: '#CDB2E6', sun: '#FFE14D' },
    wallpapers: wallpaper('nightdrive'),
    widgets: [
      widget('clock', 'Clock', [430, 170], [text([0, 0, 430, 124], '{time:HH:mm}', [DIN, 128, 700], linear(180, '$sun', '$accent'), { italic: true, spacing: -2, glow: 18 }), text([8, 126, 420, 34], '{date:dddd d MMM}', [DIN, 24, 400], '$accent2', { spacing: 3, glow: 10 })], { ...at('topLeft', 56, 44), ...through }),
      widget('tape', 'Tape deck', [330, 128], [card(330, 128, 14, solid('$surface'), { stroke: ['$accent2', 1.5] }), text([20, 14, 200, 22], 'NOW ON AIR', [DIN, 14, 600], '$accent2', { spacing: 3 }), text([20, 38, 290, 32], '{media.title|Radio silence}', [DIN, 24, 600]), text([20, 68, 200, 22], '{media.artist|Pick a tape}', [DIN, 15], '$muted'),
        gauge([20, 102, 200, 8], '{media.percent}', 'segments', linear(90, '$accent', '$sun'), 6), icon([234, 86, 20, 20], 'E892', '$text', { onClick: media('previous') }), icon([264, 84, 24, 24], '{media.playing:E769/E768|E768}', '$sun', { onClick: media('playPause') }), icon([296, 86, 20, 20], 'E893', '$text', { onClick: media('next') })], at('topRight', -56, 56)),
      widget('equaliser', 'Equaliser', [760, 120], [music([0, 0, 760, 120], 'bars', 48, linear(0, '$accent', '$sun'))], { ...at('bottom', 0, -92), ...through }),
      widget('dash', 'Dashboard', [230, 136], [gauge([0, 0, 110, 110], '{cpu.percent}', 'arc', linear(90, '$accent2', '$accent'), 9), center([0, 32, 110, 42], '{cpu.percent:0|--}', [DIN, 34, 700]), center([0, 98, 110, 24], 'CPU', [DIN, 15, 600], '$accent2', { spacing: 2 }),
        gauge([120, 0, 110, 110], '{ram.percent}', 'arc', linear(90, '$accent2', '$accent'), 9), center([120, 32, 110, 42], '{ram.percent:0|--}', [DIN, 34, 700]), center([120, 98, 110, 24], 'RAM', [DIN, 15, 600], '$accent2', { spacing: 2 })], at('left', 56, 20)),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'islands', background: solid('#160833E6'), border: { color: '$accent', width: 1.5 }, radius: 12, margin: 10, height: 50, indicator: 'glow', indicatorColor: '$accent2', text: '$text' },
    start: { mode: 'styled', background: solid('#160833F2'), border: { color: '$accent', width: 1.5 }, radius: 14, text: '$text' },
    mouse: { cursors: { builtin: 'neon', fill: '$accent2' }, trail: { style: 'line', colors: ['$accent', '$accent2'], length: 0.3, size: 4 }, click: { style: 'ring', colors: ['$accent2', '$accent'], size: 60 } },
    windows: windows(true, { borderColor: '$accent', corners: 'round' }), sounds: { pack: 'retro' },
    terminal: terminal('#12062E', '#FFE9F8', '#FFE14D', '#4A1C73', '2A1354 FF4F7B 4DFFB8 FFE14D 5C8DFF FF4FAE 35E9FF EBD8FF 6B4A99 FF7F9E 86FFD0 FFEE8F 8FB0FF FF86C8 82F2FF FFFFFF', { opacity: 85 }) },

  // Text only. One font, one hue, hard corners, left aligned like a prompt.
  { meta: ['phosphor', 'Phosphor', 'One font, one colour and no rounded corners.', 'dark retro code minimal'],
    palette: { accent: '#39E67A', accent2: '#B6FFCB', bg: '#030805', surface: '#050D08E6', text: '#B6FFCB', muted: '#5FC584' },
    wallpapers: wallpaper('phosphor'),
    widgets: [
      widget('session', 'Session', [460, 292], [card(460, 292, 0, solid('$surface'), { stroke: ['#39E67A66', 1] }), shape([0, 0, 460, 30], '$accent'), text([14, 0, 300, 30], '{user}@{pc}', [MONO, 15, 700], '$bg'), right([300, 0, 146, 30], '{time:HH:mm:ss}', [MONO, 15, 700], '$bg'),
        text([18, 44, 424, 234], '> date\n{date:yyyy-MM-dd}  week {date:ww}\n> uptime\n{uptime:d\' days \'hh:mm:ss}\n> free\n{ram.free:size} of {ram.total:size}\n> df\n{disk.free:size} free\n> ping\n{net.online:link is up/no link|no link}_', [MONO, 16], '$text', { valign: 'top' })], at('topLeft', 40, 40)),
      widget('load', 'Load', [300, 214], [card(300, 214, 0, solid('$surface'), { stroke: ['#39E67A66', 1] }), ...[['CPU', 'cpu'], ['MEM', 'ram'], ['GPU', 'gpu'], ['DSK', 'disk']].flatMap(([label, s], i) => [text([18, 18 + i * 46, 60, 28], label, [MONO, 16, 700]), gauge([70, 24 + i * 46, 152, 16], `{${s}.percent}`, 'segments', '$accent', 6, '#39E67A2E'), right([224, 18 + i * 46, 58, 28], `{${s}.percent:00|--}%`, [MONO, 16])])], at('topRight', -40, 40)),
      widget('log', 'Player', [460, 96], [card(460, 96, 0, solid('$surface'), { stroke: ['#39E67A66', 1] }), text([18, 12, 424, 72], '> play\n{media.title:cut34|nothing queued}\n{media.artist:cut24| } {media.position:m:ss| }', [MONO, 16], '$text', { valign: 'top' })], at('bottomLeft', 40, -88)),
      widget('trace', 'Trace', [300, 150], [card(300, 150, 0, solid('$surface'), { stroke: ['#39E67A66', 1] }), graph([14, 14, 272, 96], '{cpu.percent}', 'bars', '$accent', 34), text([14, 116, 272, 24], 'cpu / last 34 s', [MONO, 14], '$muted')], at('bottomRight', -40, -88)),
    ],
    taskbar: { styled: true, alignment: 'left', mode: 'full', background: solid('#030805F2'), border: { color: '#39E67A66', width: 1 }, height: 40, iconSize: 20, indicator: 'line', indicatorColor: '$accent', text: '$text', clockFormat: 'HH:mm:ss', showSearch: false, showWidgetsButton: false, showTaskView: false },
    start: { mode: 'replacement', layout: 'list', background: solid('#030805F5'), border: { color: '$accent', width: 1 }, radius: 0, width: 420, height: 620, iconSize: 24, text: '$text', animation: 'none', showRecent: false },
    mouse: { cursors: { builtin: 'marksman', fill: '$accent', outline: '$bg' }, click: { style: 'ring', colors: ['$accent'], size: 34 } },
    windows: windows(true, { corners: 'square', borderColor: '$accent', titleBarColor: '#050D08', titleTextColor: '$text', transparency: false }), sounds: { pack: 'retro' },
    terminal: terminal('#030805', '#B6FFCB', '#39E67A', '#134A28', '0B1A10 F2685A 39E67A D6E85A 4FC3A1 9BE070 6FF0C0 B6FFCB 3E7A52 FF8F80 7CFFA8 EDFA8E 82E6C6 C2F59B A2FFDC E9FFF0', { opacity: 92 }) },

  // A poster. Solid tiles on a strict grid; the wallpaper is made of the same.
  { meta: ['form-and-colour', 'Form & Colour', 'Circles, squares, triangles and a very firm grid.', 'light bold geometric'],
    palette: { accent: '#D13A26', accent2: '#1F4FA3', bg: '#F2EBDD', surface: '#F2EBDD', text: '#16161A', muted: '#55524A', yellow: '#F0B429' },
    wallpapers: [{ source: { type: 'shader', asset: 'builtin:shader/shapes', params: { quiet: 0.5, tiles: 6 }, colors: ['#F2EBDD', '#D8402B', '#1F4FA3', '#F0B429'] } }],
    widgets: [
      widget('sheet', 'Poster', [360, 540], [shape([0, 0, 360, 540], '$surface'), shape([0, 0, 360, 180], '$accent'), disc([180, 0, 180, 180], '$yellow'), text([24, 24, 150, 132], '{date:d}', [DIN, 120, 700], '#FFFFFF', { spacing: -4 }),
        text([24, 196, 312, 104], '{time:HH:mm}', [DIN, 104, 700], '$text', { spacing: -3 }), shape([24, 308, 312, 6], '$text'), text([24, 326, 312, 40], '{date:dddd}', [DIN, 32, 700]), text([24, 362, 312, 34], '{date:MMMM yyyy}', [DIN, 24, 400]),
        shape([0, 420, 120, 120], '$accent2'), disc([20, 440, 80, 80], '$surface'), center([20, 440, 80, 80], '{weather.temp:0|--}°', [DIN, 28, 700]), shape([120, 420, 240, 120], '$text'),
        text([140, 436, 200, 30], '{media.title|No music}', [DIN, 20, 600], '$surface'), text([140, 464, 200, 24], '{media.artist|Press play}', [DIN, 15], '#D9D2C2'), icon([140, 500, 20, 20], 'E892', '$surface', { onClick: media('previous') }), icon([176, 500, 20, 20], '{media.playing:E769/E768|E768}', '$yellow', { onClick: media('playPause') }), icon([212, 500, 20, 20], 'E893', '$surface', { onClick: media('next') })], at('left', 72, -24)),
      widget('meters', 'Meters', [180, 180], [shape([0, 0, 180, 180], '$yellow'), ...[['Processor', 'cpu'], ['Memory', 'ram'], ['Drive', 'disk']].flatMap(([label, s], i) => [text([16, 12 + i * 54, 100, 24], label, [DIN, 16, 700]), right([110, 12 + i * 54, 54, 24], `{${s}.percent:0|--}`, [DIN, 16, 700]), shape([16, 40 + i * 54, 148, 10], '#16161A26'), gauge([16, 40 + i * 54, 148, 10], `{${s}.percent}`, 'segments', '$text', 4, '#16161A33')])], at('bottomRight', -72, -112)),
      widget('dial', 'Dial', [180, 180], [shape([0, 0, 180, 180], '$accent2'), analog([14, 14, 152, 152], '$surface', '$text', '$accent', false)], at('bottomRight', -72, -292)),
    ],
    taskbar: { styled: true, alignment: 'left', mode: 'full', background: solid('$text'), height: 48, indicator: 'line', indicatorColor: '$yellow', text: '#F2EBDD', showWidgetsButton: false },
    start: { mode: 'replacement', layout: 'tiles', background: solid('$surface'), border: { color: '$text', width: 4 }, radius: 0, width: 640, height: 660, columns: 5, text: '$text', animation: 'slide', pinned: apps('files browser mail photos music calculator notes settings', '-dark') },
    mouse: { cursors: { builtin: 'facet', fill: '#FFFFFF', outline: '$text' }, click: { style: 'burst', colors: ['$accent', '$accent2', '$yellow'], size: 60 } },
    windows: windows(false, { corners: 'square', transparency: false, borderColor: '$text' }), sounds: { pack: 'wood' },
    terminal: terminal('#F2EBDD', '#16161A', '#D13A26', '#F0D9A0', '16161A C2321F 2E7D4F A87400 1F4FA3 8A2F6B 1E7A80 6B665A 55524A D8402B 3B9663 C08A10 3B6CC4 A84586 2C959C 16161A') },

  // Under water. Centre stage dial, round shapes, a dock instead of a taskbar.
  { meta: ['abyss', 'Abyss', 'Round, slow and lit from above.', 'dark calm nature'],
    palette: { accent: '#5FE3F5', accent2: '#3F9BFF', bg: '#04283F', surface: '#06304ABF', text: '#EFFCFF', muted: '#A5D3E0' },
    wallpapers: wallpaper('abyss'),
    widgets: [
      widget('porthole', 'Porthole', [300, 300], [disc([0, 0, 300, 300], glass('#06304A8C', 18), { stroke: ['#FFFFFF40', 2] }), gauge([16, 16, 268, 268], '{day.percent}', 'ring', linear(135, '$accent', '$accent2'), 6, '#FFFFFF22'), ...Array.from({ length: 12 }, (_, i) => disc([146 + 116 * Math.sin((i * Math.PI) / 6), 146 - 116 * Math.cos((i * Math.PI) / 6), 8 - (i % 3 ? 4 : 0), 8 - (i % 3 ? 4 : 0)], '$text', { opacity: 0.7 })),
        center([40, 96, 220, 76], '{time:HH:mm}', [DISPLAY, 66, 300]), center([40, 172, 220, 28], '{date:ddd d MMM}', [TEXT, 18, 500], '$muted')], at('center', 0, -60)),
      ...[['depth', 'Processor', 'cpu', 'E950', -270], ['pressure', 'Memory', 'ram', 'EEA0', 270]].map(([id, label, s, glyph, x]) => widget(id, label, [132, 132], [disc([0, 0, 132, 132], glass('#06304A8C', 18), { stroke: ['#FFFFFF33', 1.5] }), gauge([10, 10, 112, 112], `{${s}.percent}`, 'arc', linear(90, '$accent2', '$accent'), 6, '#FFFFFF22'), icon([56, 28, 20, 20], glyph, '$accent'), center([16, 48, 100, 38], `{${s}.percent:0|--}`, [DISPLAY, 30, 500]), center([16, 88, 100, 20], label, [TEXT, 12, 500], '$muted')], at('center', x, -60))),
      widget('tide', 'Weather', [200, 72], [text([0, 0, 90, 72], '{weather.temp:0|--}°', [DISPLAY, 50, 300]), text([96, 10, 104, 26], '{weather.text|Weather}', [TEXT, 15, 600]), text([96, 36, 104, 22], '{weather.city|Your city}', [TEXT, 13])], { ...at('topLeft', 40, 28), ...through }),
      widget('current', 'Song', [420, 60], [center([0, 0, 420, 30], '{media.title|Listen to the sea}', [TEXT, 18, 600]), center([0, 30, 420, 24], '{media.artist| }', [TEXT, 14], '$muted')], { ...at('bottom', 0, -116), ...through }),
    ],
    taskbar: { autoHide: true },
    start: { mode: 'replacement', layout: 'launchpad', background: glass('#04283FB8', 48), radius: 0, columns: 7, iconSize: 48, text: '$text', animation: 'zoom' },
    dock: { enabled: true, items: apps('files browser mail photos music video notes settings'), iconSize: 50, magnify: 1.6, spacing: 10, padding: 10, margin: 14, radius: 35, background: glass('#06304A8C', 26), border: { color: '#FFFFFF33', width: 1 }, indicator: 'dot', replaceTaskbar: true },
    mouse: { cursors: { builtin: 'frost' }, trail: { style: 'bubbles', colors: ['#FFFFFF', '$accent'], length: 0.9, size: 7 }, click: { style: 'ripple', colors: ['$accent'], size: 64 } },
    windows: windows(true, { corners: 'round', backdrop: 'acrylic' }), sounds: { pack: 'glass' },
    terminal: terminal('#041E30', '#E4F8FF', '#5FE3F5', '#12506F', '0B3047 FF7D87 63E6B4 F6D77A 4FA8FF B9A0FF 5FE3F5 C6E6F0 4A7D94 FFA0A8 92F2CD FFE7A6 86C4FF D3C3FF 9AF1FC FFFFFF', { opacity: 86 }) },

  // One picture, one block of type. The quiet, warm one.
  { meta: ['dunes', 'Dunes', 'A picture, a page of type and a lot of empty space.', 'light warm minimal'],
    palette: { accent: '#A5432A', accent2: '#D98246', bg: '#F1C9A4', surface: '#FFF3E1E6', text: '#4A1F14', muted: '#7A3F2B' },
    wallpapers: [{ source: { type: 'image', asset: 'builtin:image/dunes', parallax: 0.25 } }],
    widgets: [
      widget('title', 'Clock', [560, 230], [right([0, 0, 560, 150], '{time:H:mm}', [SERIF, 136, 400], '$text', { spacing: -4 }), right([0, 150, 556, 34], '{date:dddd, d MMMM}', [SERIF, 24], '$text', { italic: true }), right([0, 188, 556, 28], '{weather.temp:0|--}° and {weather.text:lower|calm}', [SERIF, 18], '$muted', { italic: true })], { ...at('topRight', -84, 48), ...through }),
      widget('song', 'Song', [300, 60], [pill([0, 0, 300, 60], solid('$surface')), image([8, 8, 44, 44], '{media.art|builtin:image/vinyl}', 22), text([64, 8, 176, 24], '{media.title|Only the wind}', [SERIF, 15, 700]), text([64, 31, 176, 20], '{media.artist|is playing}', [SERIF, 13], '$muted', { italic: true }), icon([256, 20, 20, 20], '{media.playing:E769/E768|E768}', '$accent', { onClick: media('playPause') })], at('bottomRight', -84, -104)),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'islands', background: solid('$surface'), radius: 24, margin: 14, height: 48, indicator: 'dot', indicatorColor: '$accent', text: '$text', showSearch: false, showTaskView: false, showWidgetsButton: false },
    start: { mode: 'styled', background: solid('#FFF3E1F5'), radius: 28, text: '$text' },
    mouse: { cursors: { builtin: 'paper', fill: '#FFFDF6', outline: '$text' }, click: { style: 'ripple', colors: ['$accent'], size: 44 } },
    windows: windows(false, { corners: 'round', titleBarColor: '#F8DFC3', titleTextColor: '$text' }), sounds: { pack: 'soft' },
    terminal: terminal('#FFF3E1', '#4A1F14', '#A5432A', '#F1CFA8', '4A1F14 A5291F 55702A A66A08 32608A 8C3B66 2F726E 7A5A45 7A3F2B C04A2F 6C8A3A C27F1C 4478A8 A8517F 3F8C87 4A1F14') },

  // A small game. Status bars, hard pixels, two creatures.
  { meta: ['pixel-parlor', 'Pixel Parlor', 'Level 1. You have mail and three lives.', 'fun retro pixel'],
    palette: { accent: '#FF4D6D', accent2: '#FFD23F', bg: '#7D77C9', surface: '#232046', text: '#FFFFFF', muted: '#C9C4F2', leaf: '#5FD98A', sky: '#6FC3FF' },
    wallpapers: wallpaper('pixelhills'),
    widgets: [
      ...((panel) => [
        widget('hero', 'Player card', [388, 172], [...panel(388, 172), shape([24, 24, 88, 88], '#FFD23F'), shape([24, 24, 88, 88], null, 0, { stroke: ['#FFFFFF', 4] }), pet([32, 30, 72, 76], 'fox', 0.8), center([24, 118, 88, 28], 'LV {day.ofYear}', [MONO, 16, 700], '$accent2'),
          ...[['HP', 'battery.percent', '$accent'], ['MP', 'ram.percent', '$sky'], ['XP', 'day.percent', '$leaf']].flatMap(([label, source, ink], i) => [text([132, 26 + i * 30, 32, 24], label, [MONO, 16, 700], ink), gauge([168, 30 + i * 30, 192, 16], `{${source}|100}`, 'segments', ink, 9, '#FFFFFF26')]), text([132, 118, 232, 28], '{user}', [MONO, 18, 700])], at('topLeft', 40, 40)),
        widget('score', 'Clock', [300, 132], [...panel(300, 132), center([16, 20, 268, 60], '{time:HH:mm}', [MONO, 54, 700], '$accent2'), center([16, 82, 268, 28], '{date:ddd d MMM}', [MONO, 18, 700])], at('topRight', -40, 40)),
        widget('quest', 'Quest log', [388, 104], [...panel(388, 104), text([24, 18, 340, 26], '> {greeting}!', [MONO, 17, 700], '$accent2'), text([24, 46, 340, 40], '{quote}', [MONO, 14], '$text', { valign: 'top' })], at('topLeft', 40, 236)),
      ])((w, h) => [shape([8, 8, w, h], '#00000040'), shape([0, 0, w, h], '$surface'), shape([4, 4, w - 8, h - 8], null, 0, { stroke: ['#FFFFFF', 4] }), ...[[0, 0], [w - 4, 0], [0, h - 4], [w - 4, h - 4]].map(([x, y]) => shape([x, y, 4, 4], '#8E88D8'))]),
      widget('buddy', 'Slime', [110, 92], [pet([0, 0, 110, 92], 'slime')], at('bottomLeft', 180, -72)),
      widget('duck', 'Duck', [120, 110], [pet([0, 0, 120, 110], 'duck')], at('bottomRight', -220, -72)),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'full', background: solid('$surface'), border: { color: '#FFFFFF', width: 3 }, height: 54, indicator: 'line', indicatorColor: '$accent2', text: '$text' },
    start: { mode: 'replacement', layout: 'tiles', background: solid('$surface'), border: { color: '#FFFFFF', width: 4 }, radius: 0, width: 600, height: 600, columns: 4, text: '$text', animation: 'none', pinned: apps('files browser photos music paint notes calculator settings') },
    mouse: { cursors: { builtin: 'pixel' }, size: 48, trail: { style: 'dots', colors: ['$accent2', '$accent'], length: 0.4, size: 6 }, click: { style: 'confetti', colors: ['$accent', '$accent2', '$leaf', '$sky'], size: 80 } },
    windows: windows(true, { corners: 'square', accent: '#C2304E' }), sounds: { pack: 'retro' },
    terminal: terminal('#232046', '#FFFFFF', '#FFD23F', '#4B469B', '16142E FF4D6D 5FD98A FFD23F 6FA8FF E07BFF 6FE3E8 D8D4F5 6A64B0 FF7F96 8DEBAE FFE17F 98C2FF EDA6FF 9CF0F3 FFFFFF') },

  // Almost nothing. The desktop as a blank page.
  { meta: ['quiet', 'Quiet', 'One line of text. Everything else waits until you ask.', 'dark minimal focus'],
    palette: { accent: '#E8E4DA', accent2: '#8D9099', bg: '#17181C', surface: '#22242AE6', text: '#ECEAE4', muted: '#A2A4AC' },
    wallpapers: wallpaper('graphite'),
    widgets: [
      widget('line', 'Line', [420, 72], [center([0, 0, 420, 40], '{time:H:mm}', [DISPLAY, 30, 300], '$text', { spacing: 4 }), center([0, 42, 420, 26], '{date:dddd d MMMM}', [TEXT, 14], '$muted', { spacing: 1 })], { ...at('center', 0, 0), ...through }),
      widget('year', 'Year', [260, 24], [gauge([0, 11, 260, 2], '{year.percent}', 'bar', '$accent2', 2)], { ...at('bottom', 0, -56), ...through }),
    ],
    taskbar: { styled: true, mode: 'hidden' },
    start: { mode: 'replacement', layout: 'spotlight', background: solid('#22242AF5'), border: { color: '#FFFFFF14', width: 1 }, radius: 16, width: 620, height: 420, iconSize: 28, text: '$text', animation: 'fade', showUser: false, showRecent: false, showPower: false },
    dock: { enabled: true, items: apps('files browser mail notes terminal settings', '-light'), iconSize: 34, magnify: 1, spacing: 18, padding: 12, margin: 16, radius: 16, background: solid('#22242AE6'), autoHide: true, labels: false, indicator: 'none', replaceTaskbar: true },
    mouse: { cursors: { builtin: 'orbit' } }, icons: { showDesktopIcons: false },
    windows: windows(true, { accent: '#6E727D', corners: 'roundSmall', inactiveOpacity: 92 }), sounds: { pack: 'silent' },
    terminal: terminal('#17181C', '#ECEAE4', '#ECEAE4', '#3A3D46', '22242A D98C8C A3BE9A D9C08C 8FA8C8 B59CC4 93BDBD D4D2CC 6A6D77 E8A8A8 BCD4B4 EBD5A8 AEC4E0 CDB8DB B0D4D4 FFFFFF') },

  // Pastel and plump. Big radii, dark plum text, hearts.
  { meta: ['bubblegum', 'Bubblegum', 'Plump clouds, soft corners and a cat with no job.', 'light fun pastel'],
    palette: { accent: '#C2307F', accent2: '#7A4FD0', bg: '#E7C6EE', surface: '#FFFFFFE0', text: '#4A2358', muted: '#7B5089', pink: '#FF8FC4', mint: '#8FE3CF' },
    wallpapers: wallpaper('daydream-peach'),
    widgets: [
      widget('clock', 'Clock', [330, 190], [card(330, 190, 44, solid('$surface')), pill([24, 22, 124, 32], '$accent'), center([24, 22, 124, 32], '{date:dddd}', [DISPLAY, 15, 700], '#FFFFFF'), text([28, 58, 290, 92], '{time:HH:mm}', [DISPLAY, 82, 800], linear(90, '$accent', '$accent2'), { spacing: -2 }), text([30, 146, 270, 28], '{date:d MMMM}', [DISPLAY, 19, 600])], at('topLeft', 48, 48)),
      widget('cat', 'Cat', [150, 110], [pet([0, 0, 150, 110], 'cat', 0.8)], at('topLeft', 412, 128)),
      widget('song', 'Song', [250, 300], [card(250, 300, 44, solid('$surface')), image([45, 24, 160, 160], '{media.art|builtin:image/vinyl}', 80, moving('spin', 14)), center([20, 194, 210, 28], '{media.title|Shh}', [DISPLAY, 18, 700]), center([20, 220, 210, 20], '{media.artist|the cat is asleep}', [TEXT, 13], '$muted'),
        icon([64, 254, 22, 22], 'E892', '$accent2', { onClick: media('previous') }), disc([105, 246, 40, 40], '$accent'), icon([116, 257, 18, 18], '{media.playing:E769/E768|E768}', '#FFFFFF', { onClick: media('playPause') }), icon([164, 254, 22, 22], 'E893', '$accent2', { onClick: media('next') })], at('topRight', -48, 48)),
      widget('sky', 'Weather', [250, 104], [card(250, 104, 44, solid('$surface')), center([18, 20, 72, 64], '{weather.icon|⛅}', ['Segoe UI Emoji', 42]), text([96, 18, 130, 42], '{weather.temp:0|--}°', [DISPLAY, 34, 800]), text([98, 58, 130, 24], '{weather.text|Fluffy}', [TEXT, 14, 600], '$muted')], at('topRight', -48, 372)),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'floating', background: solid('#FFFFFFE0'), radius: 28, margin: 12, height: 56, iconSize: 28, indicator: 'dot', indicatorColor: '$accent', text: '$text' },
    start: { mode: 'replacement', layout: 'grid', background: solid('#FFFFFFF2'), radius: 44, width: 620, height: 640, columns: 5, iconSize: 48, text: '$text', animation: 'zoom', pinned: apps('files browser photos music notes calendar paint camera store settings') },
    mouse: { cursors: { builtin: 'bubble' }, size: 48, trail: { style: 'hearts', colors: ['$pink', '$accent', '#FFFFFF'], length: 0.8, size: 9 }, click: { style: 'burst', colors: ['$pink', '$mint', '$accent2'], size: 64 } },
    windows: windows(false, { corners: 'round', titleBarColor: '#FBE4F2', titleTextColor: '$text' }), sounds: { pack: 'soft' },
    terminal: terminal('#FFF7FC', '#4A2358', '#C2307F', '#F6D3EA', '4A2358 C2264F 1F7F62 A3660A 4058C9 A02F9A 187A8C 80608C 7B5089 DB3F6B 2E9A78 BF7E1C 5B72E3 BF4DB8 2795A9 4A2358') },

  // Gold hairlines on dark ink. A desk for reading and writing.
  { meta: ['midnight-library', 'Midnight Library', 'Dark ink, gold lines and somewhere to write.', 'dark elegant writing'],
    palette: { accent: '#E3B867', accent2: '#7FC4B8', bg: '#0C1A27', surface: '#0B1722E6', text: '#F3EAD8', muted: '#BBAF98' },
    wallpapers: wallpaper('marble'),
    widgets: [
      ...((frame) => [
        widget('almanac', 'Almanac', [320, 392], [...frame(320, 392), center([24, 26, 272, 40], '{date:MMMM}', [SERIF, 30], '$accent', { italic: true }), shape([130, 72, 60, 1], '$accent'), month([30, 88, 260, 230], [SERIF, 15]), center([24, 332, 272, 32], '{moon.icon}  {moon.name}', [SERIF, 16], '$muted', { italic: true })], at('left', 64, -24)),
        widget('notebook', 'Notebook', [380, 260], [...frame(380, 260), text([32, 26, 316, 34], 'Notes', [SERIF, 24], '$accent', { italic: true }), shape([32, 66, 316, 1], '#E3B86755'), note([32, 80, 316, 150], 'A sentence is a good start…', [SERIF, 17])], at('right', -64, 42)),
      ])((w, h) => [shape([0, 0, w, h], '$surface', 2), shape([8, 8, w - 16, h - 16], null, 0, { stroke: ['#E3B86780', 1] })]),
      widget('hour', 'Hour', [380, 112], [right([0, 0, 380, 80], '{time:H:mm}', [SERIF, 76]), right([0, 80, 378, 28], '{date:dddd}, the {date:d}', [SERIF, 18], '$accent', { italic: true })], { ...at('right', -64, -164), ...through }),
    ],
    taskbar: { styled: true, alignment: 'left', mode: 'full', background: solid('#0B1722F2'), border: { color: '#E3B86766', width: 1 }, height: 46, indicator: 'line', indicatorColor: '$accent', text: '$text', showWidgetsButton: false, clockFormat: 'H:mm' },
    start: { mode: 'replacement', layout: 'list', background: solid('#0B1722F7'), border: { color: '#E3B86799', width: 1 }, radius: 4, width: 440, height: 660, iconSize: 30, text: '$text', animation: 'fade', pinned: apps('documents notes files browser mail calendar photos music settings', '-light') },
    mouse: { cursors: { builtin: 'nib' }, click: { style: 'spark', colors: ['$accent'], size: 46 } },
    windows: windows(true, { accent: '#9A7430', corners: 'roundSmall', borderColor: '#5E4A25' }), sounds: { pack: 'wood' },
    terminal: terminal('#0B1722', '#F3EAD8', '#E3B867', '#2D4152', '142634 D97A66 8FBF8A E3B867 79A9D1 B796C9 7FC4B8 DDD2BC 6D7C86 EE9A88 AFD9A9 F2D08F 9CC5E6 D0B3E0 A3DDD3 FFF8E8') },

  // Flight deck. Thin lines, small caps, readings in every corner.
  { meta: ['mission-control', 'Mission Control', 'All systems nominal. Snacks on deck two.', 'dark space data'],
    palette: { accent: '#FF8A5C', accent2: '#7FA8FF', bg: '#080A16', surface: '#0B1022CC', text: '#EDF1FF', muted: '#A6B0D3' },
    wallpapers: wallpaper('nebula'),
    widgets: [
      ...((panel) => [
        widget('systems', 'Systems', [300, 300], [...panel(300, 300, 'SYSTEMS'), gauge([60, 44, 180, 180], '{cpu.percent}', 'ring', '$accent', 8, '#FFFFFF1F'), gauge([78, 62, 144, 144], '{ram.percent}', 'ring', '$accent2', 8, '#FFFFFF1F'), gauge([96, 80, 108, 108], '{gpu.percent}', 'ring', '$text', 8, '#FFFFFF1F'),
          center([106, 116, 88, 38], '{cpu.percent:0|--}', [DIN, 32, 600]), ...[['CPU', '$accent'], ['MEM', '$accent2'], ['GPU', '$text']].flatMap(([label, ink], i) => [disc([44 + i * 78, 254, 8, 8], ink), text([58 + i * 78, 246, 50, 24], label, [DIN, 14, 600], '$muted', { spacing: 1 })])], at('topLeft', 40, 40)),
        widget('mission', 'Mission clock', [300, 166], [...panel(300, 166, 'MISSION TIME'), text([20, 38, 260, 62], '{time:HH:mm:ss}', [DIN, 54, 300]), text([20, 100, 260, 24], 'DAY {day.ofYear:000}   UTC {time@0:HH:mm}', [DIN, 16, 600], '$muted', { spacing: 1 }), gauge([20, 134, 260, 8], '{day.percent}', 'segments', '$accent', 6, '#FFFFFF1F')], at('topRight', -100, 40)),
        widget('launch', 'Countdown', [300, 126], [...panel(300, 126, 'NEXT LAUNCH'), text([20, 36, 260, 44], 'T- {until@prop.date:d\'d\' hh:mm}', [DIN, 32, 300], '$accent'), text([20, 82, 260, 26], '{prop.name}', [DIN, 16, 600], '$muted')], { ...at('topRight', -100, 222), props: { name: 'New Year', date: '01-01' } }),
        widget('telemetry', 'Telemetry', [300, 150], [...panel(300, 150, 'TELEMETRY'), graph([20, 40, 260, 60], '{cpu.percent}', 'line', '$accent2', 60), text([20, 110, 130, 24], '↓ {net.down:rate|--}', [DIN, 15]), right([150, 110, 130, 24], '↑ {net.up:rate|--}', [DIN, 15])], at('bottomLeft', 40, -48)),
        widget('comms', 'Comms', [300, 100], [...panel(300, 100, 'COMMS'), text([20, 36, 220, 26], '{media.title|No signal}', [DIN, 19, 600]), text([20, 62, 220, 22], '{media.artist|Channel open}', [DIN, 14], '$muted'), icon([250, 44, 24, 24], '{media.playing:E769/E768|E768}', '$accent', { onClick: media('playPause') })], at('bottomRight', -100, -48)),
      ])((w, h, title) => [shape([0, 0, w, h], '$surface', 4), ...[[0, 0, 28, 2], [0, 0, 2, 28], [w - 28, h - 2, 28, 2], [w - 2, h - 28, 2, 28]].map((b) => shape(b, '$accent')), text([20, 12, w - 40, 20], title, [DIN, 13, 600], '$muted', { spacing: 3 })]),
    ],
    taskbar: { autoHide: true },
    start: { mode: 'replacement', layout: 'radial', background: glass('#0B1022D9', 30), border: { color: '#FF8A5C80', width: 1 }, width: 560, height: 560, iconSize: 44, text: '$text', animation: 'zoom', pinned: apps('files browser mail music photos terminal calculator settings', '-light') },
    dock: { enabled: true, edge: 'right', items: apps('files browser mail music photos terminal settings', '-light'), iconSize: 32, magnify: 1.3, spacing: 16, padding: 12, margin: 20, radius: 6, background: solid('$surface'), border: { color: '#7FA8FF55', width: 1 }, indicator: 'line', replaceTaskbar: true },
    mouse: { cursors: { builtin: 'rocket' }, size: 48, trail: { style: 'sparkle', colors: ['$accent', '#FFD9A0'], length: 0.5, size: 5 }, click: { style: 'spark', colors: ['$accent', '#FFFFFF'], size: 56 } },
    windows: windows(true, { accent: '#C4552C', corners: 'roundSmall', borderColor: '#2B3560' }), sounds: { pack: 'retro' },
    terminal: terminal('#080A16', '#EDF1FF', '#FF8A5C', '#2B3560', '171C33 FF6B6B 7BE0A3 FFC97A 7FA8FF C79BFF 74DCE8 CDD5EE 5D6890 FF9292 A3F0C2 FFDDA6 A8C4FF DDBEFF A3EDF5 FFFFFF', { opacity: 88 }) },

  // A flat with a view. Records, rain and a cat on the sill.
  { meta: ['late-shift', 'Late Shift', 'Rain on the window, a record on, nowhere to be.', 'dark cosy music'],
    palette: { accent: '#FFC76B', accent2: '#FF8FA3', bg: '#1C1840', surface: '#1B1738E6', text: '#FFF3E2', muted: '#C6B8DC' },
    wallpapers: wallpaper('skyline'),
    widgets: [
      widget('record', 'Record player', [420, 220], [card(420, 220, 28, solid('$surface')), image([20, 20, 180, 180], 'builtin:image/vinyl', 90, moving('spin', 6)), shape([176, 28, 6, 96], '#EADFD0', 3, { rotation: 24, shadow: { color: '#00000088', blur: 6, y: 3 } }), disc([188, 18, 26, 26], '#EADFD0'), text([224, 60, 176, 30], '{media.title|Side A}', [DISPLAY, 20, 700]), text([224, 90, 176, 24], '{media.artist|Drop the needle}', [TEXT, 14], '$muted'), gauge([224, 126, 172, 5], '{media.percent}', 'bar', '$accent'),
        icon([232, 154, 24, 24], 'E892', '$text', { onClick: media('previous') }), icon([294, 150, 32, 32], '{media.playing:E769/E768|E768}', '$accent', { onClick: media('playPause') }), icon([364, 154, 24, 24], 'E893', '$text', { onClick: media('next') })], at('bottomLeft', 56, -104)),
      widget('cat', 'Cat', [140, 110], [pet([0, 0, 140, 110], 'cat', 0.6)], at('bottomLeft', 496, -78)),
      widget('time', 'Clock', [380, 144], [text([0, 0, 380, 96], '{time:h:mm}', [DISPLAY, 88, 700]), text([4, 98, 376, 30], '{greeting}, {user}', [DISPLAY, 21, 400], '$accent')], { ...at('topLeft', 60, 48), ...through }),
      widget('note', 'Note', [220, 200], [shape([0, 0, 220, 200], linear(170, '#FFE6A8', '#FFD27A'), 4, { shadow: { color: '#00000055', blur: 18, y: 8 } }), note([18, 20, 184, 160], 'Water the plants', ['Segoe Print', 17], '#4A3413')], { ...at('bottomRight', -72, -112), rotation: -2 }),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'floating', background: solid('#1B1738E6'), radius: 16, margin: 10, height: 50, indicator: 'dot', indicatorColor: '$accent', text: '$text' },
    start: { mode: 'styled', background: solid('#1B1738F5'), radius: 22, text: '$text' },
    mouse: { cursors: { builtin: 'paws' }, size: 40, click: { style: 'ripple', colors: ['$accent'], size: 44 } },
    windows: windows(true, { accent: '#A8662A', corners: 'round', borderColor: '#4A3A74' }), sounds: { pack: 'soft' },
    terminal: terminal('#1B1738', '#FFF3E2', '#FFC76B', '#453C78', '2B2552 FF8080 95D9A0 FFC76B 8FA8FF E39BD8 8FD3E8 E6DAF0 7A6DA8 FFA3A3 B5EBBE FFDC9E B0C2FF F0BBE8 B3E4F2 FFFFFF') },

  // Particles that follow the pointer, and a wand to lead them with.
  { meta: ['garden-after-dark', 'Garden After Dark', 'Fireflies follow the pointer. The moon keeps time.', 'dark calm magic'],
    palette: { accent: '#FFD97A', accent2: '#9BE08A', bg: '#0E2420', surface: '#12302ACC', text: '#F4F8E8', muted: '#AECBB6' },
    wallpapers: wallpaper('fireflies'),
    widgets: [
      widget('moon', 'Moon', [320, 330], [disc([60, 0, 200, 200], radial('#FFE9A833', '#FFE9A800')), center([60, 0, 200, 200], '{moon.icon}', ['Segoe UI Emoji', 116], '$text', moving('float', 9, 5)), center([0, 204, 320, 64], '{time:HH:mm}', [SERIF, 56]), center([0, 268, 320, 28], '{date:dddd d MMMM}', [SERIF, 18], '$text', { italic: true }), center([0, 298, 320, 24], '{moon.name}', [SERIF, 15], '$accent', { italic: true })], { ...at('center', 0, -64), ...through }),
      widget('beds', 'Garden beds', [300, 118], [card(300, 118, 20, glass()), ...[1, 2, 3, 4].flatMap((d, i) => [center([12 + i * 69, 12, 69, 22], `{weather.day${d}.date:ddd|--}`, [SERIF, 14], '$muted', { italic: true }), center([12 + i * 69, 34, 69, 42], `{weather.day${d}.icon|⛅}`, ['Segoe UI Emoji', 26]), center([12 + i * 69, 78, 69, 26], `{weather.day${d}.high:0|--}°`, [SERIF, 17])])], at('bottomLeft', 56, -120)),
      widget('tray', 'Tray', [300, 118], [card(300, 118, 20, glass()), launcher([14, 12, 272, 94], apps('files browser mail photos notes music calendar settings', '-light'), 34, 4)], at('bottomRight', -56, -120)),
    ],
    taskbar: { styled: true, alignment: 'center', mode: 'floating', background: glass('#12302AB3', 26), border: { color: '#FFD97A33', width: 1 }, radius: 25, margin: 14, height: 50, indicator: 'glow', indicatorColor: '$accent', text: '$text', showSearch: false },
    start: { mode: 'replacement', layout: 'grid', background: glass('#12302AE0', 36), border: { color: '#FFD97A33', width: 1 }, radius: 28, width: 600, height: 620, columns: 5, text: '$text', animation: 'fade' },
    mouse: { cursors: { builtin: 'wand' }, size: 40, trail: { style: 'sparkle', colors: ['$accent', '$accent2'], length: 0.7, size: 6 }, click: { style: 'spark', colors: ['$accent', '$accent2'], size: 58 } },
    windows: windows(true, { accent: '#3F7F5B', corners: 'round' }), sounds: { pack: 'glass' },
    terminal: terminal('#0E2420', '#F4F8E8', '#FFD97A', '#24544A', '18362F F08A78 9BE08A FFD97A 7FB8E0 D0A3E0 86D9C4 D5E3D2 5F8576 FFAA9A BCF0AE FFE7A8 A6D0F0 E4C2F0 ACEBDB FFFFFF') },
];

for (const { meta: [id, name, description, tags], ...rest } of THEMES) {
  save('themes', id, {
    format: 1,
    meta: { id, name, author: 'WinThemr', description, version: '1.0.0', tags: tags.split(' '), preview: `builtin:preview/theme/${id}` },
    ...rest, lockScreen: { image: `builtin:image/${id === 'dunes' ? 'dunes' : `${id}-still`}` },
    hotkeys: [{ keys: 'Ctrl+Alt+W', action: system('studio') }],
  });
}
console.log(`${THEMES.length} themes`);
