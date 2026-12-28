// Six built-in worlds with a life of their own: node content/tools/living.mjs
// See docs/ART.md and docs/SCENES.md. The pictures come from art/build.sh and art/tools/livingart.mjs.
import { existsSync } from 'node:fs';
import { MONO, center, save, shape, solid, system, text } from './kit.mjs';

const picture = (world, name) => `builtin:image/${world}/${name}`;
const terminal = (background, foreground, cursor, selection, ansi) => ({ background, foreground, cursor, selection, ansi: ansi.split(' ').map((c) => `#${c}`), font: MONO });
/** The normal Windows taskbar, only tinted. */
const tinted = (color) => ({ styled: true, mode: 'full', background: solid(color), text: '$text', indicator: 'line', indicatorColor: '$accent' });

// ---- words of a scene ----------------------------------------------------
/** `box` is [x of its middle, y of its feet, width, height]. */
const actor = (id, [x, y, width, height], look, more = {}) => ({ id, x, y, width, height, look, ...more });
const still = (world, name) => ({ type: 'picture', asset: picture(world, name) });
/** `moves` is { walk: [[cells], fps, more] }. */
const sheet = (world, name, columns, rows, moves) => ({ type: 'sprite', asset: picture(world, name), columns, rows, animations: Object.fromEntries(Object.entries(moves).map(([k, [frames, fps, more]]) => [k, { frames, fps, ...more }])) });
const loop = (kind, amount, seconds) => ({ type: 'loop', kind, amount, seconds });
const once = { repeat: false, then: 'idle' };
const step = (what, after = 0) => ({ after, do: what });
const zone = (id, ...points) => ({ id, points });
const clicked = (id) => ({ type: 'click', actor: id }), touched = (id) => ({ type: 'hoverStart', actor: id }), every = (seconds, vary) => ({ type: 'every', seconds, vary }), event = (name) => ({ type: 'system', event: name });
const entered = (id, where) => ({ type: 'enters', actor: id, zone: where }), meets = (id, other) => ({ type: 'meets', actor: id, other });
const rule = (name, when, run, more = {}) => ({ name, when: [when].flat(), run, ...more });
const between = (from, to) => ({ type: 'between', from, to }), is = (value, to) => ({ type: 'value', value, is: '=', to });

const missing = new Set();
/** Sounds of the library, by the ids in content/tools/sounds/recipe.json. One that is not there yet is left out, and named at the end. */
const sound = (names, volume = 0.5, after = 0, vary = 0.06) => {
  const there = names.split(' ').filter((n) => existsSync(new URL(`../sounds/${n}.ogg`, import.meta.url)) || !missing.add(n));
  return step(there.length ? { type: 'sound', sounds: there.map((n) => `builtin:sound/${n}`), volume, vary } : { type: 'nothing' }, after);
};
const go = (id, x, y, seconds, after = 0, ease = 'linear') => step({ type: 'moveTo', actor: id, x, y, seconds, ease }, after);
const tween = (id, property, to, seconds, after = 0, ease = 'smooth') => step({ type: 'tween', actor: id, property, to, seconds, ease }, after);
const fade = (id, to, seconds, after = 0) => tween(id, 'opacity', to, seconds, after);
const play = (id, animation, after = 0) => step({ type: 'animate', actor: id, animation }, after);
const burst = (id, style, after = 0, colors) => step({ type: 'burst', actor: id, style, ...(colors && { colors }) }, after);
const set = (name, to, after = 0) => step({ type: 'set', name, to }, after);
const show = (id, after = 0) => step({ type: 'show', actor: id }, after), hide = (id, after = 0) => step({ type: 'hide', actor: id }, after);

/** Day and night by the clock: slowly at the hour itself, at once after a start. */
const daylight = (dusk, dawn, toNight, toDay, seconds = 60) => {
  const wake = [event('themeStart'), event('unlock'), event('wake'), every(60, 0)], night = between(dusk, dawn), day = { type: 'not', not: night };
  return [
    rule('Dusk', { type: 'at', time: dusk }, [set('night', 1), ...toNight(seconds)]), rule('Dawn', { type: 'at', time: dawn }, [set('night', 0), ...toDay(seconds)]),
    rule('It is night already', wake, [set('night', 1), ...toNight(1.2)], { onlyIf: [night, is('state.night', 0)] }), rule('It is day already', wake, [set('night', 0), ...toDay(1.2)], { onlyIf: [day, is('state.night', 1)] }),
  ];
};

// ---- Pocket Harbour: one stage unit is one art pixel ----------------------
const PH = 'pocket-harbour', PILE = 204;
/** Things to carry: [name, x, y, width, height]. Two cells: standing, in the hand. */
const CARGO = [['lemons', 262, PILE, 42, 38], ['bucket', 332, 240, 36, 38], ['pot', 150, 238, 48, 34], ['crate', 206, 236, 50, 34]];
const cell = (name) => sheet(PH, name, 2, 1, { idle: [[0], 1], held: [[1], 1] });
const carried = { zone: 'reach', gravity: true, throw: true, bounce: 0.18, remember: true };
const flies = (id, away, back, [x, y]) => rule(`The ${id} flies up`, [touched(id), clicked(id), meets(id, 'cat')], [
  sound('animals/gull-1 animals/gull-2 animals/gull-3', 0.25), play(id, 'fly'), go(id, ...away, 3.4), go(id, ...back, 0, 24), go(id, x, y, 4.2, 32, 'smooth'), play(id, 'settle', 36)], { cooldown: 40 });
const harbour = {
  width: 480, height: 270, pixelated: true, background: picture(PH, 'day'), state: { night: 0, fish: 0 },
  zones: [
    zone('quay', [112, 236], [432, 236], [432, 246], [112, 246]),
    zone('water', [122, 205], [206, 205], [206, 222], [122, 222]),
    // Where things may be put: the quay, the water behind it on the left, and the top of the pile of crates.
    zone('reach', [104, 228], [122, 228], [122, 206], [206, 206], [206, 228], [234, 228], [234, PILE - 1], [320, PILE - 1], [320, PILE + 2], [235, PILE + 2], [235, 237], [326, 237], [326, 232], [356, 232], [356, 236], [436, 236], [436, 246], [104, 246]),
  ],
  light: [['05:40', '#FFB07000'], ['06:40', '#FFB0702A'], ['08:00', '#FFD9A000'], ['17:30', '#FFB06000'], ['19:00', '#FF8A3C30'], ['19:50', '#E0607030'], ['20:30', '#30206000']].map(([at, color]) => ({ at, color })),
  actors: [
    actor('water-by-day', [240, 222, 480, 70], sheet(PH, 'water-day', 1, 4, { idle: [[0, 1, 2, 3], 1.6] }), { z: 0, locked: true }),
    actor('night', [240, 270, 480, 270], still(PH, 'night'), { z: 1, opacity: 0, locked: true }),
    actor('water-by-night', [240, 222, 480, 70], sheet(PH, 'water-night', 1, 4, { idle: [[0, 1, 2, 3], 1.6] }), { z: 2, opacity: 0, locked: true }),
    actor('lighthouse', [148.5, 127, 5, 3], { type: 'layers', layers: [shape([0, 0, 5, 3], '#FFF0B0')] }, { z: 501, opacity: 0, locked: true }),
    actor('sailboat', [196, 184, 74, 73], sheet(PH, 'dinghy', 2, 1, { idle: [[0], 1], furled: [[1], 1] }), { z: 10, tags: ['boat'], moves: [{ type: 'path', points: [[92, 186], [206, 183]], speed: 2.6, repeat: 'loop' }, loop('sway', 1.2, 7)] }),
    actor('trawler', [150, 202, 100, 68], sheet(PH, 'trawler', 2, 1, { idle: [[0], 1], lit: [[1], 1] }), { z: 12, tags: ['boat'], moves: [loop('float', 1, 5.5)], hover: { scale: 1 } }),
    actor('rowboat', [354, 218, 64, 33], still(PH, 'rowboat'), { z: 16, tags: ['boat'], moves: [loop('float', 1, 4.3)], hover: { scale: 1 } }),
    actor('pile-left', [258, 232, 50, 34], cell('crate'), { z: 150, locked: true }),
    actor('pile-right', [299, 232, 50, 34], cell('crate'), { z: 151, flip: true, locked: true }),
    ...CARGO.map(([name, x, y, w, h]) => actor(name, [x, y, w, h], cell(name), { tags: ['cargo'], grab: carried, hover: { scale: 1 } })),
    actor('fish', [296, 244, 52, 24], cell('fish'), { opacity: 0, tags: ['cargo'], grab: { ...carried, remember: false }, hover: { scale: 1 } }),
    actor('cat', [178, 244, 58, 65], sheet(PH, 'cat', 4, 3, { idle: [[4, 4, 4, 5, 4, 4, 4, 4, 5, 4, 6, 4, 6, 4], 1.4], walk: [[0, 1, 2, 3], 6], held: [[8], 1], land: [[9, 9], 5, { repeat: false }], happy: [[7, 7, 5, 5, 5], 2.5, { repeat: false }], sleep: [[10, 11], 0.6] }),
      { moves: [{ type: 'wander', zone: 'quay', speed: 20, rest: 14 }], grab: { zone: 'quay', gravity: true, bounce: 0 }, hover: { scale: 1 } }),
    ...[['gull', 372, 242, true], ['lookout', 398, 209, false]].map(([id, x, y, walks]) => actor(id, [x, y, 60, 42], sheet(PH, 'gull', 4, 3, { idle: [[4, 4, 4, 4, 3, 4, 4, 5, 5, 4, 4, 7, 4], 1.3], walk: [[0, 1, 2, 3], 7], sleep: [[5], 1], call: [[6, 6, 4], 2, once], fly: [[8, 9, 10, 9], 8], settle: [[11, 11, 4], 5, once] }),
      { tags: ['bird'], ...(walks ? { moves: [{ type: 'wander', zone: 'quay', speed: 13, rest: 9 }] } : { z: 233, flip: true }) })),
    actor('passer-by', [-60, 60, 60, 42], sheet(PH, 'gull', 4, 3, { idle: [[8, 9, 10, 9, 8, 9, 10, 9, 9, 9, 9, 9, 9, 9, 9, 9], 7] }), { z: 30 }),
    actor('veil', [240, 270, 480, 270], still(PH, 'veil'), { z: 500, opacity: 0, locked: true }),
  ],
  rules: [
    ...daylight('19:50', '06:10',
      (s) => [fade('night', 1, s), fade('water-by-night', 1, s), fade('veil', 1, s), hide('water-by-day', s), play('trawler', 'lit', s / 2), go('cat', 424, 243, 9)],
      (s) => [show('water-by-day'), fade('night', 0, s), fade('water-by-night', 0, s), fade('veil', 0, s), play('trawler', '', s / 2)]),
    rule('The lighthouse turns', every(6, 0), [fade('lighthouse', 1, 0.5), fade('lighthouse', 0, 0.9, 0.7)], { onlyIf: [is('state.night', 1)] }),
    rule('Stroke the cat', clicked('cat'), [burst('cat', 'hearts'), sound('animals/cat-1 animals/cat-2 animals/cat-3', 0.4)]),
    rule('Up you go', { type: 'grabbed', actor: 'cat' }, [sound('animals/kitten-1', 0.3)], { cooldown: 5 }),
    flies('gull', [-60, 96], [-60, 70], [372, 242]), flies('lookout', [250, -60], [540, 40], [398, 209]),
    rule('A gull calls', every(210, 300), [play('lookout', 'call'), sound('animals/gull-4 animals/gull-1', 0.15)], { onlyIf: [between('07:00', '20:00')] }),
    rule('A gull passes', every(100, 160), [go('passer-by', 550, 30, 15), go('passer-by', -60, 60, 0, 16)], { onlyIf: [between('06:30', '21:00')] }),
    rule('The fishing boat toots', clicked('trawler'), [sound('brass/bell', 0.4), tween('trawler', 'rotation', -2, 0.3), tween('trawler', 'rotation', 0, 1.4, 0.3, 'spring')]),
    rule('Out fishing', every(1500, 1800), [go('trawler', -70, 206, 32, 0, 'smooth'), go('trawler', 150, 202, 34, 150, 'smooth')]),
    rule('The rowing boat rocks', clicked('rowboat'), [sound('water/click-1 water/click-2', 0.5), tween('rowboat', 'rotation', 4, 0.35), tween('rowboat', 'rotation', 0, 1.8, 0.35, 'spring')]),
    ...CARGO.map(([name, x, y]) => rule(`Splash: ${name}`, entered(name, 'water'), [sound('water/drop', 0.6), burst(name, 'splash', 0, ['#FFFFFF', '#8FE0F0', '#19A7C4']), fade(name, 0, 0.5, 0.15), go(name, x, y, 0, 5), fade(name, 1, 0.4, 5.1), burst(name, 'splash', 5.2, ['#FFFFFF', '#8FE0F0']), sound('wood/drop', 0.35, 5.2)])),
    rule('The fish swims off', entered('fish', 'water'), [sound('water/drop', 0.6), burst('fish', 'splash', 0, ['#FFFFFF', '#8FE0F0', '#19A7C4']), set('fish', 0, 0.2), fade('fish', 0, 0.2, 0.2), go('fish', 296, 244, 0, 2)]),
    rule('Things are put down', { type: 'landed', actor: 'cargo' }, [sound('wood/drop', 0.3)]),
    rule('A fish from the bucket', clicked('bucket'), [set('fish', 1), fade('fish', 1, 0.25), burst('bucket', 'splash', 0, ['#FFFFFF', '#8FE0F0']), sound('water/click-3', 0.5)], { onlyIf: [is('state.fish', 0)] }),
    rule('The cat gets the fish', meets('fish', 'cat'), [set('fish', 0, 0.3), fade('fish', 0, 0.2, 0.2), go('fish', 296, 244, 0, 2), play('cat', 'happy', 0.3), burst('cat', 'hearts', 0.4), sound('animals/cat-4', 0.4, 0.4)], { onlyIf: [is('state.fish', 1)] }),
  ],
};

const JERSEY = 'Jersey 15';
/** Pixel type with a hard shadow, as in old games. */
const raised = (box, value, font, more) => [text(box, value, font, '#FFFFFF', { shadow: { color: '#16417F', blur: 0, x: 4, y: 4 }, ...more })];

const WORLDS = [
  { meta: [PH, 'Pocket Harbour', 'A sunny quay with a cat, gulls and crates. Everything can be picked up.', 'light pixel cute interactive'],
    palette: { accent: '#F2A33A', accent2: '#4FB6E8', bg: '#1D4E94', surface: '#2A62AE', text: '#FFFFFF', muted: '#CFE2F7' }, scene: harbour,
    widgets: [{ id: 'clock', name: 'Clock', width: 420, height: 170, anchor: 'topLeft', x: 372, y: 64, clickThrough: true, layers: [...raised([0, 0, 412, 116], '{time:H:mm}', [JERSEY, 136, 400]), ...raised([4, 114, 408, 44], '{date:dddd d MMMM}', [JERSEY, 40, 400])] }],
    taskbar: tinted('#143F7EF2'), mouse: { cursors: { builtin: 'pixel', fill: '#FFFFFF', outline: '#143F7E' } }, windows: { accent: '#C96A12', darkApps: false, darkSystem: true, transparency: true }, sounds: { pack: 'toy' }, lockScreen: 'day',
    terminal: terminal('#10294F', '#EAF3FF', '#F2A33A', '#2A5796', '1B3B6B FF8F7A 7FD68A F5C860 7DBBFF D7A6F0 6FD8DE D6E4F5 6E8FBE FFAA99 9FE5A8 FFDA85 A3CFFF E6C3F8 9BE8EC FFFFFF') },
];

for (const { meta: [id, name, description, tags], scene, lockScreen, ...rest } of WORLDS) {
  const source = { type: 'scene', ...scene };
  save('themes', id, { format: 1, meta: { id, name, author: 'WinThemr', description, version: '1.0.0', tags: tags.split(' '), preview: `builtin:preview/theme/${id}` }, palette: rest.palette, wallpapers: [{ source }], ...rest, icons: { pack: { builtin: `builtin:iconpack/${id}` } }, lockScreen: { image: picture(id, lockScreen) }, hotkeys: [{ keys: 'Ctrl+Alt+W', action: system('studio') }] });
  save('wallpapers', id, { id, name, description, tags: tags.split(' '), wallpaper: source });
}
console.log(`${WORLDS.length} worlds`, missing.size ? `Sounds not there yet: ${[...missing].join(' ')}` : '');
