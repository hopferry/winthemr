// The built-in widgets: node content/tools/widgets.mjs
// One idea each, made of a painted object or of good type; see docs/ART.md.
// Ink on painted paper has its own colour; text on the wallpaper uses the palette.
import { readdirSync, rmSync } from 'node:fs';
import { DISPLAY, center, hand, image, media, month, note, open, right, save, sprite, text, when } from './kit.mjs';

const art = (name) => `builtin:image/widget/${name}`;
const AVERIA = 'Averia Serif Libre', FELL = 'IM FELL Double Pica', GOTISCH = 'Grenze Gotisch', ZILLA = 'Zilla Slab', PEN = 'Mynerve';
const INK = '#2B2C2E', RED = '#B23A2A', SOFT = { color: '#00000052', blur: 18, x: 0, y: 8 }, NEAR = { color: '#0000004D', blur: 5, x: 1, y: 3 };
const playing = when('{media.present}');

const LIST = [
  // ---- clocks and dates -------------------------------------------------
  ['thin-time', 'Thin Time', 'clock', 'The time in the lightest Windows type, with the day below.', [560, 196], [
    center([0, 0, 560, 146], '{time:HH:mm}', [DISPLAY, 132, 200], '$text', { spacing: -4 }), center([0, 148, 560, 36], '{date:dddd, d MMMM}', [DISPLAY, 24, 400])]],
  ['station-clock', 'Station Clock', 'clock', 'White enamel, black steel hands, a few honest chips.', [240, 240], [
    image([0, 0, 240, 240], art('dial'), 0, { shadow: SOFT }),
    hand([1, -1, 238, 238], art('hand-hour'), '{day.percent}', 0, 720, { shadow: NEAR }), hand([1, -1, 238, 238], art('hand-minute'), '{hour.percent}', 0, 360, { shadow: NEAR }),
    hand([1, -1, 238, 238], art('hand-second'), '{minute.percent}', 0, 360, { shadow: NEAR, visible: '{prop.seconds}' })], { props: { seconds: true } }],
  ['tall-time', 'Tall Time', 'clock', 'Tall, narrow figures that hold their place.', [470, 316], [
    text([0, 0, 470, 262], '{time:HH:mm}', ['Antonio', 214, 200]), text([6, 268, 464, 40], '{date:dddd d MMMM}', ['Antonio', 27, 300])]],
  ['almanac', 'Almanac', 'clock', 'The date as an old printer would have cut it.', [330, 250], [
    text([0, 0, 330, 60], '{date:dddd}', [GOTISCH, 48, 500]), text([0, 44, 200, 178], '{date:d}', [GOTISCH, 176, 600], '$accent', { spacing: -4 }), text([0, 206, 330, 40], '{date:MMMM yyyy}', [GOTISCH, 29, 400])]],
  ['day-poster', 'Day Poster', 'clock', 'The weekday, painted fat and happy.', [600, 190], [
    text([0, 0, 600, 126], '{date:dddd}', ['Shrikhand', 100, 400], '$accent2'), text([6, 126, 594, 52], '{date:d MMMM}, {time:H:mm}', ['Shrikhand', 34, 400])], { rotation: -4 }],
  ['day-block', 'Day Block', 'clock', 'A tear-off calendar that turns its own page at midnight.', [215, 236], [
    image([0, 0, 215, 236], art('day-block'), 0, { shadow: SOFT }), center([10, 64, 195, 26], '{date:dddd}', [ZILLA, 19, 500], INK),
    center([10, 82, 195, 106], '{date:d}', [ZILLA, 100, 700], RED), center([10, 182, 172, 28], '{date:MMMM}', [ZILLA, 19, 500], INK)]],
  ['moon-dial', 'Moon Dial', 'clock', 'An engraved plate; behind it the moon rises and sets once a month.', [260, 302], [
    hand([25, 21, 216, 216], art('moon-disc'), '{moon.phase}', 0, 180), image([0, 0, 260, 262], art('moon-plate'), 0, { shadow: { color: '#00000066', blur: 14, x: 0, y: 6 } }),
    center([0, 270, 260, 32], '{moon.name}', [FELL, 23, 400], '$text', { italic: true })]],

  // ---- weather ----------------------------------------------------------
  ['sky-picture', 'Sky Picture', 'weather', 'The same hill in every weather, painted small.', [420, 162], [
    image([0, 0, 150, 161], 'builtin:image/sky/{weather.kind|partly}', 0, { shadow: SOFT, fit: 'contain' }), text([176, 14, 244, 82], '{weather.temp:0}°', [AVERIA, 74, 300]),
    text([180, 96, 240, 52], '{weather.text|Weather}\n{weather.city|Your city}', [AVERIA, 19, 400], '$text', { valign: 'top' })], { props: { city: 'London' } }],
  ['weather-words', 'Weather in Words', 'weather', 'One plain sentence about the sky.', [470, 128], [
    text([0, 0, 470, 128], '{weather.temp:0}° and {weather.text:lower|calm} in {weather.city|your city}.', [AVERIA, 42, 300], '$text', { lineHeight: 1.24, valign: 'top' })], { props: { city: 'London' } }],
  ['five-days', 'Five Days', 'weather', 'The days ahead in quick brush strokes.', [470, 158], [1, 2, 3, 4, 5].flatMap((d, i) => [
    center([i * 96, 0, 86, 26], `{weather.day${d}.date:ddd}`, [AVERIA, 18, 400]), image([i * 96 + 15, 32, 56, 56], `builtin:image/ink/{weather.day${d}.kind|partly}`, 0, { tint: '$text', fit: 'contain' }),
    center([i * 96, 96, 86, 32], `{weather.day${d}.high:0}°`, [AVERIA, 26, 400]), center([i * 96, 128, 86, 24], `{weather.day${d}.low:0}°`, [AVERIA, 17, 300])]), { props: { city: 'London' } }],

  // ---- music: shown only while something is open ------------------------
  ['record-sleeve', 'Record Sleeve', 'media', 'The cover as a well-loved record sleeve. Click to pause, point at it for more.', [300, 392], playing([
    image([4, 0, 292, 292], '{media.art|builtin:image/widget/sleeve}', 1, { shadow: { color: '#00000070', blur: 26, x: 0, y: 12 }, onClick: media('playPause') }), image([4, 0, 292, 292], art('sleeve-wear'), 0),
    ...[['E892', 'previous', 34], ['{media.playing:E769/E768}', 'playPause', 116], ['E893', 'next', 206]].map(([glyph, command, x], i) => ({ x, y: 112 + (i === 1 ? 0 : 6), width: i === 1 ? 68 : 56, height: i === 1 ? 68 : 56, hoverOnly: true, onClick: media(command),
      shadow: { color: '#000000B3', blur: 14, x: 0, y: 1 }, content: { type: 'icon', glyph, color: '#FFFFFF' } })),
    text([4, 308, 292, 36], '{media.title}', [AVERIA, 26, 700]), text([4, 344, 292, 30], '{media.artist}', [AVERIA, 19, 300])])],
  ['mixtape', 'Mixtape', 'media', 'The song is written on the label, and the reels turn while it plays.', [380, 242], playing([
    image([0, 0, 380, 238], art('cassette'), 0, { shadow: SOFT, onClick: media('playPause') }),
    ...[110.2, 272].flatMap((x) => [['{media.playing}', { animation: { kind: 'spin', seconds: 5, amount: -1, when: 'always' } }], ['{!media.playing}', {}]].map(([visible, more]) => image([x - 24, 85, 48, 48], art('reel'), 0, { visible, fit: 'contain', ...more }))),
    text([32, 25, 316, 32], '{media.title}', [PEN, 25, 400], '#27303F'), text([32, 53, 316, 22], '{media.artist}', [PEN, 16, 400], '#27303F')])],
  ['song-line', 'Song Line', 'media', 'Only the title and who sings it.', [560, 88], playing([
    text([0, 0, 560, 52], '{media.title}', [AVERIA, 38, 300], '$text', { italic: true, onClick: media('playPause') }), text([0, 54, 560, 28], '{media.artist}', [AVERIA, 19, 400])])],

  // ---- paper ------------------------------------------------------------
  ['month-sheet', 'Month Sheet', 'productivity', 'A letterpress sheet on an oak rail; today is ringed in red pencil.', [320, 438], [
    image([0, 0, 320, 438], art('calendar'), 0, { shadow: SOFT }), right([136, 74, 164, 38], '{date:MMMM}', [ZILLA, 31, 300], '#22404F'), right([136, 108, 164, 24], '{date:yyyy}', [ZILLA, 18, 300], '#22404F'),
    month([20, 152, 280, 262], [ZILLA, 18, 400], INK, RED, art('pencil-ring'))]],
  ['pinned-letter', 'Pinned Letter', 'productivity', 'A sheet of laid paper for a few lines by hand.', [230, 293], [
    image([0, 0, 230, 293], art('letter'), 0, { shadow: SOFT }), note([26, 36, 184, 238], 'Click to write', [PEN, 19, 400], '#27303F')], { rotation: -1.5 }],
  ['index-card', 'Index Card', 'productivity', 'Typed lines on a ruled card.', [350, 210], [
    image([0, 0, 350, 210], art('index-card'), 0, { shadow: SOFT }), text([20, 8, 310, 28], '{prop.title}', ['Cutive Mono', 17, 400], INK),
    note([20, 38, 312, 152], 'Click to write', ['Cutive Mono', 14.5, 400], INK, { lineHeight: 1.293 })], { props: { title: 'To do' } }],
  ['luggage-tag', 'Luggage Tag', 'productivity', 'Counts the days to something good.', [150, 357], [
    image([0, 0, 150, 357], art('tag'), 0, { shadow: SOFT }), center([10, 164, 130, 76], '{until@prop.date:d}', [ZILLA, 68, 700], INK), center([10, 232, 130, 26], 'days until', [ZILLA, 17, 400], INK),
    center([10, 262, 130, 70], '{prop.what}', [PEN, 25, 400], RED, { valign: 'top' })], { props: { date: '07-01', what: 'summer' }, rotation: 3 }],
  ['framed-print', 'Framed Print', 'decor', 'Your picture behind a mount, in an old walnut frame.', [390, 302], [
    image([60, 59, 270, 180], 'builtin:image/widget/print'), image([0, 0, 390, 301], art('frame'), 0, { shadow: { color: '#00000066', blur: 22, x: 0, y: 10 } })]],

  // ---- the PC -----------------------------------------------------------
  ['matches', 'Matches', 'system', 'Ten matches; one burns down for every tenth of the battery.', [270, 190], when('{battery.present}')([
    image([5, 0, 260, 151], art('matches-burnt'), 0, { shadow: NEAR }), image([5, 0, 260, 151], art('matches'), 0, { reveal: { value: '{battery.percent}', side: 'left', steps: 10 } }),
    center([0, 158, 270, 30], '{battery.percent:0}%{battery.charging:, charging/}', [AVERIA, 20, 400])])],
  ['boiler-gauge', 'Boiler Gauge', 'system', 'How hard the processor works, under brass.', [210, 210], [
    image([0, 0, 210, 210], art('gauge'), 0, { shadow: SOFT }), center([60, 144, 90, 20], '{cpu.percent:0}%', ['B612', 14, 400], INK), hand([11, 11, 188, 188], art('needle'), '{cpu.percent}', -132, 132, { shadow: NEAR })]],
  ['quiet-status', 'Quiet Status', 'system', 'What the PC is doing, in a sentence.', [520, 60], [
    text([0, 0, 520, 60], 'Processor at {cpu.percent:0}%, memory at {ram.percent:0}%.\n{disk.free:size} free.', [AVERIA, 21, 400], '$text', { valign: 'top' })]],

  // ---- company ----------------------------------------------------------
  ['shelf', 'Wall Shelf', 'productivity', 'Your apps as small things on an ash board.', [470, 150], [
    image([0, 72, 470, 79], art('shelf'), 0, { shadow: SOFT }),
    ...[['Files', 'files', 'explorer.exe', 34, 74], ['Browser', 'browser', 'browser:', 118, 72], ['Mail', 'mail', 'mailto:', 202, 62], ['Music', 'music', 'shell:My Music', 280, 70], ['Settings', 'settings', 'ms-settings:', 366, 72]]
      .map(([, role, target, x, size]) => image([x, 82 - size, size, size], `builtin:iconpack/linen/${role}`, 0, { fit: 'contain', shadow: NEAR, onClick: open(target) }))]],
  ['house-cat', 'House Cat', 'fun', 'Strolls, sits, washes a paw, and sleeps at night.', [380, 92], [
    sprite([0, 0, 380, 92], art('cat'), [4, 3], { walk: [[0, 1, 2, 3], 5], idle: [[4, 4, 4, 5], 1.5], sit: [[6, 6, 6, 7, 7, 6, 8, 6, 8, 6, 8, 6], 0.9], sleep: [[10, 11], 0.6] })], { clickThrough: true }],
];

/** Makes room for shadows, which end at the edge of a widget. */
function roomy([width, height], layers) {
  let l = 0, t = 0, r = 0, b = 0;
  for (const { shadow: s, x, y, width: w, height: h } of layers) if (s) { l = Math.max(l, s.blur - s.x - x); t = Math.max(t, s.blur - s.y - y); r = Math.max(r, x + w + s.x + s.blur - width); b = Math.max(b, y + h + s.y + s.blur - height); }
  [l, t, r, b] = [l, t, r, b].map(Math.ceil);
  return { width: width + l + r, height: height + t + b, layers: layers.map((one) => ({ ...one, x: one.x + l, y: one.y + t })) };
}

for (const file of readdirSync(new URL('../widgets/', import.meta.url))) rmSync(new URL(`../widgets/${file}`, import.meta.url));
for (const [id, name, category, description, size, layers, more] of LIST) save('widgets', id, { id, name, category, description, widget: { id, name, ...more, ...roomy(size, layers) } });
console.log(`${LIST.length} widgets`);
