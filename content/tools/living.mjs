// Six built-in worlds with a life of their own: node content/tools/living.mjs
// See docs/ART.md and docs/SCENES.md. The pictures come from art/build.sh and art/tools/livingart.mjs.
import { existsSync } from 'node:fs';
import { MONO, analog, apps, center, disc, image, linear, media, open, save, shape, solid, system, text } from './kit.mjs';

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

const missing = new Set(), there = (path) => existsSync(new URL(`../sounds/${path}`, import.meta.url));
const pack = (name, until) => ({ pack: there(`${name}.json`) || !missing.add(`pack ${name}`) ? name : until });
/** Sounds of the library, by the ids in content/tools/sounds/recipe.json. One that is not there yet is left out, and named at the end. */
const sound = (names, volume = 0.5, after = 0, vary = 0.06) => {
  const ready = names.split(' ').filter((n) => there(`${n}.ogg`) || !missing.add(n));
  return step(ready.length ? { type: 'sound', sounds: ready.map((n) => `builtin:sound/${n}`), volume, vary } : { type: 'nothing' }, after);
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

// ---- Tide Pool: seen from above, so nothing falls; it is only lifted -------
const TP = 'tide-pool';
const beach = (name, w, h) => [w, h, sheet(TP, name, 2, 1, { idle: [[0], 1], held: [[1], 1] })];
/** [name, x, y, look], to be moved about on the sand. */
const FINDS = [['scallop', 330, 900, ...beach('scallop', 154, 142)], ['whelk', 640, 470, ...beach('whelk', 106, 142)], ['glass', 545, 860, ...beach('glass', 128, 117)]];
const crabs = { idle: [[4, 4, 4, 4, 5, 4, 4, 4, 5, 5], 1.6], walk: [[0, 1, 2, 3], 9], held: [[8, 9], 4], land: [[9, 6], 4, { repeat: false }], happy: [[6, 7, 6, 7, 6], 5, { repeat: false }], sleep: [[11], 1], threaten: [[6, 7, 6, 7, 4], 5, once], dig: [[10, ...Array(16).fill(11), 10], 1, once] };
const swims = (cells) => ({ idle: [cells, 1.6], walk: [cells, 7] });
/** Two rings take turns, so that a new one never cuts the last one short. */
const ring = (id, when) => ['a', 'b'].map((n, i) => rule(`Ring on the water, ${id} ${n}`, when, [step({ type: 'spawn', actor: `${id}-${n}`, atPointer: id === 'touch', limit: 1 }), step({ type: 'remove', actor: `${id}-${n}` }, 1.3), set(id, 1 - i, 0.05)], { onlyIf: [is(`state.${id}`, i)], cooldown: 1.6 }));
const anemone = (id, closed) => [rule(`The ${id} closes`, [touched(id), clicked(id)], [play(id, 'close'), sound('water/bubbles', 0.2), play(id, 'open', closed)], { cooldown: closed })];
const HAND = 'Mynerve', furrow = { shadow: { color: '#FFFFFFD0', blur: 1, x: 1.5, y: 2.5 } };
const tide = {
  background: picture(TP, 'beach'), state: { touch: 0, drop: 0 },
  zones: [
    zone('sand', [270, 440], [650, 440], [760, 590], [730, 660], [640, 750], [570, 830], [420, 880], [270, 900]),
    zone('beach', [250, 300], [620, 300], [740, 500], [800, 600], [730, 690], [640, 790], [560, 880], [420, 930], [250, 960]),
    zone('pool', [990, 420], [1120, 320], [1330, 260], [1480, 260], [1590, 380], [1690, 440], [1560, 500], [1470, 590], [1280, 640], [1140, 610], [1010, 520]),
  ],
  light: [['05:30', '#0E1F4A6E'], ['07:00', '#FFB98022'], ['08:30', '#FFFFFF00'], ['17:00', '#FFD9A000'], ['19:00', '#FF9A5A30'], ['20:15', '#3A3A7A60'], ['21:30', '#0E1F4A6E']].map(([at, color]) => ({ at, color })),
  actors: [
    // One film at three steps a second. Layers that drift by themselves would have a third of the screen painted anew for every frame.
    actor('light', [1310, 720, 1060, 600], sheet(TP, 'light', 4, 6, { idle: [Array.from({ length: 24 }, (_, n) => n), 3] }), { z: 1, locked: true }),
    // Written with a finger: dark in the furrow, light on the far edge. Part of the scene, so that it grows dark with the sand and crabs walk over it.
    actor('writing', [430, 268, 340, 170], { type: 'layers', layers: [text([0, 0, 340, 112], '{time:H:mm}', [HAND, 100, 400], '#8C7C6A', furrow), text([6, 112, 334, 50], '{date:ddd d MMM}', [HAND, 38, 400], '#85755F', furrow)] }, { z: 2, rotation: -6, locked: true }),
    actor('water', [1310, 640, 580, 400], { type: 'area' }, { z: 0, hover: { scale: 1 }, tags: ['wet'] }), actor('small-water', [900, 850, 210, 140], { type: 'area' }, { z: 0, hover: { scale: 1 }, tags: ['wet'] }),
    ...['touch', 'drop'].flatMap((id) => ['a', 'b'].map((n) => actor(`${id}-${n}`, [1300, 480, 240, 190], sheet(TP, 'ring', 14, 1, { widen: [Array.from({ length: 14 }, (_, n) => n), 11, { repeat: false }] }), { z: 900, count: 0, ...(id === 'drop' && { zone: 'pool' }) }))),
    actor('starfish', [1105, 660, 159, 148], still(TP, 'starfish'), { z: 5, rotation: 14, hover: { scale: 1 } }), actor('urchin', [1255, 285, 131, 119], still(TP, 'urchin'), { z: 5 }),
    actor('red-anemone', [1470, 660, 180, 172], sheet(TP, 'anemone', 3, 1, { idle: [[0], 1], close: [[1, 2], 7, { repeat: false }], open: [[2, 1, 0], 1.5, once] }), { z: 6, moves: [loop('sway', 2.5, 6)], hover: { scale: 1 } }),
    actor('small-anemone', [958, 838, 130, 124], sheet(TP, 'anemone', 3, 1, { idle: [[0], 1], close: [[1, 2], 7, { repeat: false }], open: [[2, 1, 0], 1.5, once] }), { z: 6, flip: true, moves: [loop('sway', 3, 7)], hover: { scale: 1 } }),
    actor('green-anemone', [1590, 365, 169, 156], still(TP, 'anemone-green'), { z: 6, moves: [loop('sway', 2, 8)], hover: { scale: 1 } }),
    ...[['goby', [1230, 520, 225, 120], 46, 7], ['blenny', [1460, 420, 222, 127], 60, 11], ['small-goby', [1370, 590, 160, 85], 52, 5]].map(([id, box, speed, rest]) => actor(id, box, sheet(TP, id === 'blenny' ? 'blenny' : 'goby', 4, 1, swims([0, 1, 2, 3])), { z: 10, tags: ['fish'], zone: 'pool', moves: [{ type: 'flee', target: 'pointer', speed: 330, distance: 130 }, { type: 'wander', zone: 'pool', speed, rest }] })),
    ...FINDS.map(([name, x, y, w, h, look]) => actor(name, [x, y, w, h], look, { tags: ['find'], hover: { scale: 1 }, grab: { zone: 'beach', gravity: false, throw: false, remember: true } })),
    actor('hermit', [420, 640, 190, 147], sheet(TP, 'hermit', 6, 1, { idle: [[0, 0, 0, 2, 0, 0, 0, 0, 2, 2], 1.2], walk: [[0, 1, 2, 3], 5], hide: [[4], 1], held: [[5], 1] }), { moves: [{ type: 'wander', zone: 'sand', speed: 17, rest: 13 }], hover: { scale: 1 }, grab: { zone: 'beach', throw: false } }),
    actor('crab', [590, 690, 224, 170], sheet(TP, 'crab', 4, 3, crabs), { tags: ['crabs'], moves: [{ type: 'wander', zone: 'sand', speed: 62, rest: 12 }], hover: { scale: 1 }, grab: { zone: 'beach', throw: true } }),
    actor('young-crab', [350, 780, 152, 116], sheet(TP, 'crab', 4, 3, crabs), { tags: ['crabs'], moves: [{ type: 'wander', zone: 'sand', speed: 74, rest: 8 }], hover: { scale: 1 }, grab: { zone: 'beach', throw: true } }),
  ],
  rules: [
    ...ring('touch', clicked('wet')), ...ring('drop', every(11, 16)),
    rule('Water under the hand', clicked('wet'), [sound('water/click-1 water/click-2 water/click-3', 0.4)]),
    ...anemone('red-anemone', 7), ...anemone('small-anemone', 6),
    rule('The green anemone draws in', [touched('green-anemone'), clicked('green-anemone')], [tween('green-anemone', 'width', 112, 0.35), tween('green-anemone', 'height', 104, 0.35), tween('green-anemone', 'width', 169, 2.6, 6), tween('green-anemone', 'height', 156, 2.6, 6)], { cooldown: 9 }),
    rule('The hermit crab hides', [touched('hermit'), clicked('hermit'), meets('hermit', 'crabs')], [play('hermit', 'hide'), play('hermit', '', 5)], { cooldown: 5.5 }),
    rule('Claws up', clicked('crabs'), [sound('animals/crab-1 animals/crab-2', 0.35)], { cooldown: 1 }),
    rule('A nip', { type: 'grabbed', actor: 'crabs' }, [sound('animals/crab-1 animals/crab-2 animals/crab-3', 0.4, 0.5), burst('crabs', 'stars', 0.6, ['#FFFFFF', '#FFD9A0'])]),
    rule('Two crabs meet', meets('crab', 'young-crab'), [play('crab', 'threaten'), play('young-crab', 'threaten', 0.3)], { cooldown: 15 }),
    rule('The crab digs in', every(240, 300), [play('crab', 'dig')]), rule('The young crab digs in', every(330, 400), [play('young-crab', 'dig')]),
    rule('A crab flicks sand', { type: 'landed', actor: 'crabs' }, [burst('crabs', 'dust', 0, ['#D9CBB6', '#EFE6D6'])]),
    rule('Finds are put down', { type: 'landed', actor: 'find' }, [sound('wood/click-1', 0.2)]),
    rule('The starfish turns', [clicked('starfish'), every(500, 500)], [tween('starfish', 'rotation', -22, 9), tween('starfish', 'rotation', 14, 14, 60)], { cooldown: 80 }),
  ],
};

// ---- Toy Shelf: wood, tin and felt; everything stands on the table --------
const TS = 'toy-shelf', SPOT = 1010;
/** Two cells: standing with its shadow, and in the hand. */
const toy = (name) => sheet(TS, name, 2, 1, { idle: [[0], 1], held: [[1], 1] });
const lifted = (bounce, more) => ({ grab: { zone: 'table', gravity: true, throw: true, bounce, remember: true, ...more }, hover: { scale: 1 } });
const spin = Array.from({ length: 14 }, () => [1, 2, 3, 4, 5, 6, 7, 8]).flat();
const shelf = {
  background: picture(TS, 'shelf'), state: { stacked: 1, block: 1 },
  zones: [zone('table', [320, 888], [1870, 888], [1880, 946], [300, 946]), zone('block-spot', [SPOT - 90, 800], [SPOT + 90, 800], [SPOT + 90, 950], [SPOT - 90, 950])],
  light: [['06:00', '#1C234A80'], ['07:30', '#FFC08A18'], ['09:00', '#FFFFFF00'], ['16:30', '#FFD9A000'], ['18:30', '#FF9A5030'], ['20:00', '#3A2E5A60'], ['21:30', '#1C234A80']].map(([at, color]) => ({ at, color })),
  actors: [
    actor('jack', [570, 902, 280, 245], sheet(TS, 'jack', 4, 1, { idle: [[0], 1], crank: [[0, 1, 0, 1, 0, 0, 1, 0, 0], 6, { repeat: false, then: 'pop' }], pop: [[2, 3, 2, 3, 2, 3, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 1, 0], 5, once], peek: [[1, 1, 1, 1, 0], 1.6, once], held: [[0], 1] }), { tags: ['toy'], ...lifted(0.1) }),
    actor('heart', [SPOT, 904, 173, 136], toy('heart'), { tags: ['toy', 'block'], ...lifted(0.15) }),
    actor('star', [SPOT + 5, 797, 172, 128], toy('star'), { z: 905, tags: ['toy', 'block'], ...lifted(0.15) }),
    actor('rocket', [1318, 902, 185, 237], toy('rocket'), { tags: ['toy'], ...lifted(0.1) }),
    actor('top', [1700, 922, 332, 334], sheet(TS, 'top', 12, 1, { idle: [[0], 1], held: [[11], 1], wind: [[10, 9], 7, { repeat: false, then: 'spin' }], spin: [spin, 15, { repeat: false, then: 'fall' }], fall: [[9, 1, 5, 9, 10, 10, 0], 9, once] }), { tags: ['toy'], ...lifted(0.1) }),
    actor('ball', [1470, 916, 217, 171], toy('ball'), { tags: ['toy'], ...lifted(0.68) }),
    actor('mouse', [800, 938, 275, 175], toy('mouse'), { tags: ['toy'], ...lifted(0.1) }),
    actor('robot', [1176, 944, 226, 252], sheet(TS, 'robot', 4, 2, { idle: [[4], 1], walk: [[0, 1, 2, 3], 5], held: [[6], 1], land: [[7, 7, 7, 7, 4], 2.4, { repeat: false }], wave: [[5, 4, 5, 4, 5, 4], 4, once] }), { tags: ['toy'], ...lifted(0.12) }),
  ],
  rules: [
    rule('The jack-in-the-box', clicked('jack'), [sound('typewriter/click-1', 0.35, 0), sound('typewriter/click-2', 0.35, 0.35), sound('typewriter/click-3', 0.35, 0.7), sound('typewriter/click-1', 0.35, 1.05), play('jack', 'crank'), sound('toy/boing', 0.45, 1.5), sound('animals/bird-1 animals/bird-2', 0.3, 1.9)], { cooldown: 5.5 }),
    rule('Somebody peeks out', every(700, 900), [play('jack', 'peek')]),
    rule('The top spins', clicked('top'), [play('top', 'wind'), sound('toy/pop', 0.35), sound('wood/drop', 0.25, 8.6)], { cooldown: 8 }),
    // It only turns the key; how far it walks depends on where it stands.
    rule('The robot is wound up', [clicked('robot'), every(420, 400)], [play('robot', 'wave'), sound('typewriter/carriage', 0.25), go('robot', 760, 944, 7.5, 1.6), go('robot', 1180, 944, 7.5, 9.8), play('robot', 'wave', 17.5)], { cooldown: 19 }),
    rule('The mouse is wound up', clicked('mouse'), [sound('typewriter/carriage', 0.25), go('mouse', 1560, 940, 2.6, 0.4, 'smooth'), go('mouse', 800, 938, 3, 3.6, 'smooth')], { cooldown: 7 }),
    rule('Lift-off', clicked('rocket'), [...[2, -2, 2, -2, 0].map((d, i) => tween('rocket', 'rotation', d, 0.1, i * 0.1)), burst('rocket', 'dust', 0.4, ['#F2E8D8', '#D8CBB8']), burst('rocket', 'sparks', 0.45, ['#FFC04A', '#FF7A3A']), sound('toy/pop', 0.4, 0.45), tween('rocket', 'y', -40, 1.5, 0.5), tween('rocket', 'y', 902, 2.4, 5), burst('rocket', 'dust', 7.2, ['#F2E8D8', '#D8CBB8']), sound('wood/drop', 0.35, 7.3)], { cooldown: 8 }),
    rule('The ball hops', clicked('ball'), [tween('ball', 'height', 150, 0.12), tween('ball', 'height', 171, 0.5, 0.12, 'spring'), sound('felt/click-1 felt/click-2', 0.5)], { cooldown: 0.6 }),
    // The star stands on the heart, until somebody lifts one of them or the ball hits it.
    rule('The star is taken', { type: 'grabbed', actor: 'star' }, [set('stacked', 0), tween('star', 'rotation', 0, 0.2)]),
    rule('The star falls', { type: 'grabbed', actor: 'heart' }, [set('stacked', 0), go('star', SPOT + 5, 892, 0.35, 0, 'bounce'), sound('wood/drop', 0.4, 0.25)], { onlyIf: [is('state.stacked', 1)] }),
    rule('The heart has left its place', { type: 'grabbed', actor: 'heart' }, [set('block', 0)]),
    rule('The heart is back', { type: 'dropped', actor: 'heart', on: 'block-spot' }, [go('heart', SPOT, 904, 0.25, 0.4, 'smooth'), set('block', 1, 0.7)]),
    rule('Star on heart', { type: 'dropped', actor: 'star', on: 'heart' }, [go('star', SPOT + 5, 797, 0.22, 0, 'smooth'), sound('wood/knock', 0.4, 0.2), set('stacked', 1, 0.2)], { onlyIf: [is('state.block', 1)] }),
    rule('Knocked over', meets('ball', 'star'), [set('stacked', 0), tween('star', 'rotation', 90, 0.45), go('star', SPOT + 165, 926, 0.55, 0, 'bounce'), sound('wood/knock', 0.45), sound('wood/drop', 0.4, 0.4)], { onlyIf: [is('state.stacked', 1)] }),
    rule('Toys knock together', [meets('ball', 'toy'), meets('mouse', 'toy')], [sound('wood/knock felt/drop', 0.25)], { cooldown: 1.2 }),
    rule('Down on the table', { type: 'landed', actor: 'toy' }, [sound('wood/drop toy/drop', 0.3)], { cooldown: 0.2 }),
  ],
};

// ---- Grand Hotel: a menu with three pages and no script -------------------
const GH = 'grand-hotel', DECO = 'Federo', INK = '#1E3A44';
const act = (action, after = 0) => step({ type: 'act', action }, after), turn = (page, after = 0) => step({ type: 'page', page }, after);
const say = (id, words, seconds = 3, after = 0) => step({ type: 'say', actor: id, text: words, seconds }, after);
const tip = (words, more = {}) => ({ hover: { scale: 1.03, ...more, tooltip: words } });
/** A thin needle that stands on the middle of its box; how busy the PC is moves it. */
const needle = (x, y, long, thick) => ({ ...shape([x - thick / 2, y - long, thick, long * 2], linear(180, '#8C2F28', '#8C2F28', '#8C2F28', '#8C2F28', '#8C2F2800', '#8C2F2800', '#8C2F2800'), 1), turn: { value: '{cpu.percent}', from: -72, to: 72 } });
const PIGEONHOLES = 'files browser mail calendar notes photos music video paint camera documents downloads calculator store settings'.split(' ');
const holes = apps(PIGEONHOLES.join(' ')).map(({ name, action }, i) => ({ id: `hole-${PIGEONHOLES[i]}`, role: PIGEONHOLES[i], name, action, x: [748, 1002, 1251, 1503, 1753][i % 5], plate: [752, 1006, 1256, 1506, 1760][i % 5], y: [292, 542, 804][Math.floor(i / 5)] }));
const FLOORS = [['Lobby', turn('lobby', 0.35)], ['Reception', turn('desk', 0.35)], ['Library', act(open('shell:Personal'))], ['Cinema', act(open('shell:My Video'))], ['Engine room', act(open('ms-settings:'))], ['Good night', act(system('lock'), 1.2)]];
const leaf = (side, x, w) => actor(`door-${side}`, [x, 832, w, 485], { type: 'layers', layers: [image([0, 0, w, 485], picture(GH, `door-${side}`))] }, { page: 'lobby', z: 11, tags: ['lift-door'], hover: { scale: 1, tooltip: 'Lift' } });
const doors = (gap, seconds, after = 0) => [['left', 1541, 105, 1], ['right', 1746, 100, -1]].flatMap(([side, edge, w, way]) => [tween(`door-${side}`, 'width', w - gap, seconds, after), tween(`door-${side}`, 'x', edge + (way * (w - gap)) / 2, seconds, after)]);
const stands = (id, [x, y, w, h], more) => actor(id, [x, y + 12, w, h], still(GH, id), { page: 'lobby', ...more });
const greeting = (from, to, words) => rule(`${words}`, clicked('bell'), [say('page', `${words}.`, 2.6, 0.5)], { onlyIf: [between(from, to)] });
const hotel = {
  background: picture(GH, 'lobby'), pages: ['lobby', 'desk', 'lift'], pageChange: 'fade',
  zones: [zone('floor', [300, 880], [740, 880], [1060, 960], [1400, 960], [1380, 1012], [300, 1012])],
  light: [['06:00', '#0F204860'], ['07:30', '#FFC09018'], ['09:00', '#FFFFFF00'], ['17:00', '#FFD9A000'], ['19:00', '#FF9A5A2C'], ['20:30', '#2A2A5A50'], ['22:00', '#0F204860']].map(([at, color]) => ({ at, color })),
  actors: [
    // Lobby.
    actor('clock', [1202, 335, 200, 200], { type: 'layers', layers: [analog([14, 14, 172, 172], null, INK, '#D9503F', true)] }, { page: 'lobby', z: 2, locked: true }),
    actor('lift-dial', [1646, 288, 190, 74], { type: 'layers', layers: [needle(95, 74, 60, 3), disc([87, 66, 16, 16], INK)] }, { page: 'lobby', z: 2, locked: true }),
    actor('pigeonholes', [1222, 630, 456, 256], { type: 'area' }, { page: 'lobby', z: 3, hover: { scale: 1, tooltip: 'Pigeonholes' } }),
    actor('cabin', [1643, 832, 205, 485], still(GH, 'cabin'), { page: 'lobby', z: 10, locked: true }), leaf('left', 1593.5, 105), leaf('right', 1696, 100),
    stands('bell', [990, 630, 104, 70], { z: 20, ...tip('Ring') }), stands('lilies', [1130, 630, 178, 182], { z: 20, moves: [loop('sway', 0.5, 7)] }), stands('telephone', [1330, 630, 121, 140], { z: 20, ...tip('Phone Link') }),
    stands('palm', [372, 758, 401, 357], { z: 30, moves: [loop('sway', 0.7, 9)] }), stands('gramophone', [690, 770, 253, 312], { z: 31, ...tip('Play or pause'), moves: [{ type: 'dance', amount: 7 }] }), stands('armchair', [540, 850, 295, 217], { z: 32 }),
    stands('papers', [345, 905, 241, 230], { z: 33, ...tip('Browser') }),
    actor('page', [1470, 926, 411, 462], sheet(GH, 'page', 4, 1, { idle: [[0], 1], bow: [[1, 1, 1, 0], 2, once], show: [[2, 2, 2, 2, 0], 1.6, once], sleep: [[3], 1], doze: [[3], 1, { repeat: false }] }), { page: 'lobby', z: 40, hover: { scale: 1 } }),
    actor('dachshund', [800, 1000, 281, 140], still(GH, 'dachshund'), { page: 'lobby', moves: [loop('pulse', 1.1, 4.2)], hover: { scale: 1 }, grab: { zone: 'floor', gravity: true, throw: false, bounce: 0, remember: true } }),

    // Behind the desk: every compartment opens something.
    actor('desk', [960, 1080, 1920, 1080], still(GH, 'desk'), { page: 'desk', z: 0, locked: true }),
    ...holes.map(({ id, role, name, x, y }) => actor(id, [x, y + 5, 158, 158], { type: 'picture', asset: `builtin:iconpack/${GH}/${role}` }, { page: 'desk', z: 5, tags: ['hole'], ...tip(name, { scale: 1.07, lift: 6 }) })),
    ...holes.map(({ role, name, plate, y }) => actor(`plate-${role}`, [plate, y + 22, 66, 22], { type: 'layers', layers: [center([0, 0, 66, 22], { Documents: 'Papers', Downloads: 'Luggage', Calculator: 'Sums', Calendar: 'Dates', Settings: 'Service' }[name] ?? name, [DECO, 16, 400], INK)] }, { page: 'desk', z: 5, locked: true })),
    actor('telephone-big', [345, 880, 292, 342], still(GH, 'telephone-big'), { page: 'desk', z: 8, ...tip('Phone Link', { scale: 1.02 }) }), actor('bell-big', [500, 880, 274, 182], still(GH, 'bell-big'), { page: 'desk', z: 9, ...tip('Back to the lobby', { scale: 1.02 }) }),

    // In the lift.
    actor('lift', [960, 1080, 1920, 1080], still(GH, 'lift'), { page: 'lift', z: 0, locked: true }),
    actor('floor-dial', [815, 206, 340, 160], { type: 'layers', layers: [needle(170, 160, 136, 5), disc([154, 144, 32, 32], INK)] }, { page: 'lift', z: 2, locked: true }),
    actor('page-inside', [850, 1112, 668, 751], sheet(GH, 'page', 4, 1, { idle: [[0], 1], show: [[2, 2, 2, 2, 2, 0], 1.4, once], bow: [[1, 1, 0], 1.6, once] }), { page: 'lift', z: 4, hover: { scale: 1 } }),
    ...FLOORS.map(([name], i) => actor(`button-${i + 1}`, [1436, [156, 268, 378, 490, 602, 712][i] + 48, 552, 96], { type: 'layers', layers: [disc([18, 12, 72, 72], '#E8604C', { opacity: 0.85, hoverOnly: true }), text([146, 4, 390, 88], name, [DECO, 42, 400], INK)] }, { page: 'lift', z: 5, hover: { scale: 1, tooltip: [null, null, 'Documents', 'Videos', 'Settings', 'Lock this PC'][i] } })),
  ],
  rules: [
    rule('To the pigeonholes', clicked('pigeonholes'), [sound('brass/click-1', 0.3), turn('desk')]),
    rule('The doors give a little', touched('lift-door'), [...doors(8, 0.3), ...doors(0, 0.5, 1.4)], { cooldown: 2 }),
    rule('Into the lift', clicked('lift-door'), [sound('brass/open', 0.35), ...doors(88, 0.7), turn('lift', 0.75), ...doors(0, 0.1, 1.6)], { cooldown: 2 }),
    rule('Mind the doors', { type: 'pageOpened', page: 'lift' }, [sound('chime/shop-bell', 0.2, 0.3), play('page-inside', 'show', 0.6)]),
    rule('Back to the lobby', clicked('bell-big'), [sound('brass/bell', 0.35), turn('lobby', 0.25)]),
    rule('Ring for service', clicked('bell'), [sound('brass/bell', 0.4), tween('bell', 'rotation', 4, 0.08), tween('bell', 'rotation', 0, 0.6, 0.08, 'spring'), play('page', 'bow', 0.4)], { cooldown: 1 }),
    greeting('05:00', '12:00', 'Good morning'), greeting('12:00', '18:00', 'Good afternoon'), greeting('18:00', '05:00', 'Good evening'),
    rule('This way, please', clicked('page'), [play('page', 'show')]), rule('Which floor?', clicked('page-inside'), [play('page-inside', 'bow')]),
    rule('Telephone', [clicked('telephone'), clicked('telephone-big')], [sound('brass/click-2', 0.35), act(open('ms-phone:'))], { cooldown: 1.5 }),
    rule('Newspapers', clicked('papers'), [sound('paper/page', 0.4), act(open('browser:'))], { cooldown: 1.5 }),
    rule('Gramophone', clicked('gramophone'), [sound('wood/click-1', 0.3), act(media('playPause'))], { cooldown: 0.6 }),
    rule('Music in the lobby', every(3.5, 1.5), [burst('gramophone', 'notes', 0, ['#E8604C', '#1E3A44', '#C99A3A'])], { onlyIf: [is('media.playing', true), { type: 'page', page: 'lobby' }] }),
    rule('A dream of rabbits', every(150, 200), [tween('dachshund', 'rotation', 2, 0.15), tween('dachshund', 'rotation', -2, 0.15, 0.15), tween('dachshund', 'rotation', 0, 0.4, 0.3)]),
    rule('Good dog', clicked('dachshund'), [burst('dachshund', 'hearts', 0, ['#E8604C']), sound('animals/dog-1', 0.2)], { cooldown: 1.5 }),
    ...holes.map(({ id, name, action }) => rule(`Open ${name}`, clicked(id), [sound('wood/open', 0.3), act(action)], { cooldown: 1 })),
    ...FLOORS.map(([name, what], i) => rule(name, clicked(`button-${i + 1}`), [sound('brass/click-1', 0.35), ...(i === 5 ? [play('page-inside', 'bow')] : []), what], { cooldown: 1 })),
  ],
};

// ---- Slow Train: strips of country behind a carriage window ---------------
const ST = 'slow-train';
/** Two copies side by side; the picture repeats without a seam. */
const strip = (name, y, height, z, speed) => [0, 1].map((n) => actor(`${name}-${n + 1}`, [960 + n * 1920, y, 1920, height], still(ST, name), { z, locked: true, moves: [{ type: 'drift', x: -speed }] }));
/** Something that goes by now and then, from right to left. `flip` because it is painted for a train that goes right. */
const passes = (id, [y, w, h], seconds, z, when) => [actor(id, [2060 + w / 2, y, w, h], still(ST, id), { z, flip: true, locked: true }),
  rule(`The ${id} goes by`, when, [go(id, 180 - w / 2, y, seconds), go(id, 2060 + w / 2, y, 0, seconds + 1)], { cooldown: seconds + 3 })];
const PASSING = [
  passes('station', [772, 872, 698], 29, 30, every(260, 200)), passes('signal', [800, 300, 514], 20.2, 34, every(170, 120)), passes('bridge', [905, 640, 452], 17, 41, every(390, 260)),
  passes('oak', [748, 640, 551], 36, 25, every(75, 70)), passes('cows', [700, 270, 77], 71.7, 21, every(110, 60))];
const night = (id, color) => actor(id, [1095, 812, 1650, 780], { type: 'layers', layers: [shape([0, 0, 1650, 780], color)] }, { z: 60, opacity: 0, locked: true });
const train = {
  interactive: false, state: { night: 0 }, background: null, fill: solid('#A9CDF4'),
  // Only a little on the carriage; outside, the panes below do the rest.
  light: [['05:30', '#1C1A3A48'], ['07:30', '#FFC89018'], ['09:30', '#FFFFFF00'], ['16:30', '#FFD9A000'], ['19:00', '#FF9A4A30'], ['20:30', '#5A2E3A38'], ['22:00', '#1C1A3A48']].map(([at, color]) => ({ at, color })),
  actors: [
    // Cut to what can be seen; art/tools/livingart.mjs says why.
    ...strip('sky', 411, 362, 0, 3), ...strip('hills', 581, 216, 10, 9), ...strip('fields', 790, 540, 20, 30), ...strip('near', 813, 270, 40, 108),
    actor('pole', [2200, 812, 271, 470], still(ST, 'pole'), { z: 35, locked: true, moves: [{ type: 'drift', x: -108 }] }),
    ...PASSING.map(([a]) => a), night('evening', '#101C46'),
    ...[['top', 0, 0, 1920, 104], ['left', 0, 102, 346, 676], ['right', 1860, 102, 60, 676], ['cup', 1290, 600, 270, 178], ['table', 0, 776, 1920, 304]].map(([name, x, y, w, h]) => actor(`carriage-${name}`, [x + w / 2, y + h, w, h], still(ST, `carriage-${name}`), { z: 100, locked: true })),
  ],
  rules: [...daylight('20:15', '06:20', (s) => [fade('evening', 0.72, s * 5)], (s) => [fade('evening', 0, s * 5)], 60), ...PASSING.map(([, r]) => r)],
};

// ---- Rooftop Rain: a wet roof in the evening ------------------------------
const RR = 'rooftop-rain';
/** The deck of the viaduct, from near to far: middle of the train, its rail, its height. The far end is in the mist. */
const DECK = [[1360, 546, 35], [1173, 552, 31], [880, 569, 21], [600, 591, 13], [390, 608, 7]], LONG = 514 / 80;
const LEGS = [3.2, 6.5, 10, 13];
const along = DECK.slice(1).flatMap(([x, y, h], i) => { const from = LEGS.slice(0, i).reduce((a, b) => a + b, 0); return [go('train', x, y, LEGS[i], from), tween('train', 'height', h, LEGS[i], from, 'linear'), tween('train', 'width', h * LONG, LEGS[i], from, 'linear')]; });
const lamp = (n, x, y) => [
  actor(`glow-${n}`, [x, y + 113, 170, 170], still(RR, 'glow'), { z: 40, locked: true, moves: [loop('pulse', 6, 5 + n)] }),
  actor(`lantern-${n}`, [x, y + 52, 45, 52], still(RR, 'globe'), { z: 41, locked: true, moves: [loop('sway', 2.2, 5.5 + n * 0.8)] })];
const drops = [[1130, 885], [1210, 868], [1090, 942], [1180, 951], [1330, 850], [1560, 925], [1690, 880], [1450, 905], [980, 900], [700, 968], [420, 972], [1290, 1000], [860, 1002], [1770, 965]];
const rainy = {
  interactive: false, background: picture(RR, 'roof'), weather: { style: 'rain', count: 150, speed: 0.8, size: 1.6, colors: ['#C9D8EC70', '#AFC3DE50'], mouse: 'none', audio: 0 },
  // The picture is dusk; the day is a paler grey and the night a deeper blue.
  light: [['05:30', '#070C2459'], ['08:00', '#C9D6E61E'], ['12:00', '#D3DEEA2E'], ['16:30', '#C9D6E61E'], ['18:30', '#00000000'], ['21:00', '#070C2440'], ['23:00', '#070C2459']].map(([at, color]) => ({ at, color })),
  actors: [
    actor('train', [DECK[0][0], DECK[0][1], 35 * LONG, 35], still(RR, 'train'), { z: 10, rotation: -4, opacity: 0.92, locked: true }),
    actor('front', [1217.5, 600, 565, 170], still(RR, 'front'), { z: 20, locked: true }),
    actor('line', [1127, 454, 256, 42], still(RR, 'line'), { z: 39, locked: true }),
    ...lamp(1, 1045, 429), ...lamp(2, 1105, 443), ...lamp(3, 1165, 444),
    actor('cat', [1070, 795, 62, 141], sheet(RR, 'cat', 4, 1, { idle: [[0, 0, 0, 0, 1, 1, 0, 0, 0, 2, 2, 0], 1.1], look: [[3, 3, 3, 3, 0], 1.1, once] }), { z: 50, locked: true }),
    ...[['pigeon-1', 806, 751, 48, 42], ['pigeon-2', 852, 750, 46, 40], ['pigeon-3', 925, 422, 39, 34]].map(([id, x, y, w, h], i) => actor(id, [x, y, w, h], sheet(RR, 'pigeon', 2, 1, { idle: [i === 1 ? [1] : [0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1], 0.3], wake: [[0, 0, 0, 0], 0.5, once] }), { z: 48 + i, flip: i === 1, locked: true })),
    ...drops.map(([x, y], i) => actor(`drop-${i + 1}`, [x, y, 34 + (y - 850) / 10, 13 + (y - 850) / 28], sheet(RR, 'drop', 12, 1, { idle: [[0, 1, 2, 3, 4, 5, 6, ...Array(4 + ((i * 5) % 9)).fill(11)], 9] }), { z: 30, opacity: 0.8, locked: true })),
  ],
  rules: [
    rule('The evening train', every(210, 180), [...along, fade('train', 0, 5, 27.7), go('train', DECK[0][0], DECK[0][1], 0, 34), tween('train', 'height', 35, 0, 34), tween('train', 'width', 35 * LONG, 0, 34), fade('train', 0.92, 0, 35), sound('nature/train', 0.12, 1), play('cat', 'look', 3)], { cooldown: 60 }),
    rule('The cat looks round', every(70, 80), [play('cat', 'look')]),
    rule('A pigeon wakes', every(55, 60), [play('pigeon-2', 'wake')]),
  ],
};

const JERSEY = 'Jersey 15';
/** Pixel type with a hard shadow, as in old games. */
const raised = (box, value, font, more) => [text(box, value, font, '#FFFFFF', { shadow: { color: '#16417F', blur: 0, x: 4, y: 4 }, ...more })];

const WORLDS = [
  { meta: [PH, 'Pocket Harbour', 'A sunny quay with a cat, gulls and crates. Everything can be picked up.', 'light pixel cute interactive'],
    palette: { accent: '#F2A33A', accent2: '#4FB6E8', bg: '#1D4E94', surface: '#2A62AE', text: '#FFFFFF', muted: '#CFE2F7' }, scene: harbour,
    widgets: [{ id: 'clock', name: 'Clock', width: 420, height: 170, anchor: 'topLeft', x: 372, y: 64, clickThrough: true, layers: [...raised([0, 0, 412, 116], '{time:H:mm}', [JERSEY, 136, 400]), ...raised([4, 114, 408, 44], '{date:dddd d MMMM}', [JERSEY, 40, 400])] }],
    taskbar: tinted('#143F7EF2'), mouse: { cursors: { builtin: 'pixel', fill: '#FFFFFF', outline: '#143F7E' } }, windows: { accent: '#C96A12', darkApps: false, darkSystem: true, transparency: true }, sounds: pack('toy', 'retro'), lockScreen: 'day',
    terminal: terminal('#10294F', '#EAF3FF', '#F2A33A', '#2A5796', '1B3B6B FF8F7A 7FD68A F5C860 7DBBFF D7A6F0 6FD8DE D6E4F5 6E8FBE FFAA99 9FE5A8 FFDA85 A3CFFF E6C3F8 9BE8EC FFFFFF') },

  { meta: [TP, 'Tide Pool', 'Low tide. Crabs to carry, shells to collect, anemones that close.', 'light painted nature interactive'],
    performance: { maxFps: 24 },
    palette: { accent: '#C8503C', accent2: '#2E8C8C', bg: '#DCD5CC', surface: '#EFEAE3', text: '#2E3A40', muted: '#5C625F' }, scene: tide,
    widgets: [],
    taskbar: tinted('#E9E3DAF2'), mouse: { cursors: { builtin: 'bubble', fill: '#EAF8F7', outline: '#1F5C66' } }, windows: { accent: '$accent2', darkApps: false, darkSystem: false, transparency: true }, sounds: pack('water', 'soft'), lockScreen: 'beach',
    terminal: terminal('#F3EFE9', '#2E3A40', '#C8503C', '#CFE0DE', '2E3A40 A93F2E 4B7048 85651E 34688C 86547A 1F7070 5F6664 5C625F B8472F 4F764B 86661F 3B7096 8C597F 22767A 2E3A40') },

  { meta: [TS, 'Toy Shelf', 'Wind up the robot, launch the rocket, knock over the blocks.', 'light craft cute interactive'],
    palette: { accent: '#D9473A', accent2: '#E3B23C', bg: '#4B6B69', surface: '#5C7E7B', text: '#FBF4E6', muted: '#D5E0D8' }, scene: shelf,
    widgets: [{ id: 'clock', name: 'Clock', width: 420, height: 210, anchor: 'topLeft', x: 284, y: 92, clickThrough: true, layers: [text([0, 0, 420, 140], '{time:H:mm}', ['Londrina Solid', 136, 400], '$text', { shadow: { color: '#1E343380', blur: 5, x: 3, y: 5 } }), text([4, 142, 416, 52], '{date:dddd d MMMM}', ['Londrina Solid', 38, 300], '$text', { shadow: { color: '#1E343380', blur: 3, x: 2, y: 3 } })] }],
    taskbar: tinted('#304B4AF2'), mouse: { cursors: { builtin: 'paws', fill: '#FBF4E6', outline: '#6B3A2E' } }, windows: { accent: '#C23A2E', darkApps: false, darkSystem: true, transparency: true }, sounds: pack('toy', 'wood'), lockScreen: 'shelf',
    terminal: terminal('#263C3B', '#F6EFE2', '#E3B23C', '#4B6B69', '35504E F08A7C A3C98A E8C15A 93BFE0 D9A3C0 8FCBC4 DDE3D8 7E9C98 FFA698 BBDBA4 F5D682 B2D3EE EABDD3 ABDDD7 FFFDF6') },

  { meta: [GH, 'Grand Hotel', 'A lobby from a travel poster. The bell, the telephone, the pigeonholes and the lift all work.', 'light poster menu interactive'],
    palette: { accent: '#D9503F', accent2: '#C99A3A', bg: '#0F4450', surface: '#17535F', text: '#FBF3E3', muted: '#C8D3CF' }, scene: hotel, widgets: [],
    taskbar: tinted('#0E3C47F4'), mouse: { cursors: { builtin: 'nib', fill: '#FBF3E3', outline: '#0F4450' } }, windows: { accent: '#C23F30', darkApps: false, darkSystem: true, transparency: true }, sounds: pack('glass', 'glass'), lockScreen: 'lobby',
    terminal: terminal('#0D343E', '#F7EFDF', '#E3B04A', '#1F5F6D', '17535F F08573 9CC49A E3B04A 8DBCD8 D79FB4 86CBC6 DDE2D6 7A9FA3 FFA192 B6D8B2 F3CB74 ACD3EA EBBBCB A6DFDA FFFBF2') },

  { meta: [ST, 'Slow Train', 'Fields, poplars and a small station go by. The tea stays warm.', 'light painted travel moving'],
    performance: { maxFps: 20 }, // a picture that fills the screen; nothing in it can be touched
    palette: { accent: '#D9543B', accent2: '#6E9B5A', bg: '#1C4632', surface: '#28593F', text: '#FAF4E6', muted: '#C9D5C2' }, scene: train,
    widgets: [{ id: 'clock', name: 'Clock', width: 480, height: 170, anchor: 'topLeft', x: 344, y: 84, clickThrough: true, layers: [text([0, 0, 480, 116], '{time:H:mm}', ['Hammersmith One', 108, 400], '#FFFFFF', { shadow: { color: '#2B527A66', blur: 10, x: 0, y: 3 } }), text([5, 116, 475, 44], '{date:dddd, d MMMM}', ['Hammersmith One', 30, 400], '#FFFFFF', { shadow: { color: '#2B527A80', blur: 8, x: 0, y: 2 } })] }],
    taskbar: tinted('#143A28F2'), mouse: { cursors: { builtin: 'nimbus', fill: '#FAF4E6', outline: '#5A2A18' } }, windows: { accent: '#B9452E', darkApps: false, darkSystem: true, transparency: true }, sounds: pack('wood', 'wood'), lockScreen: 'fields',
    terminal: terminal('#143526', '#F6F0E1', '#E8B45A', '#2F6249', '1C4632 F28A73 A8CE82 E8C06A 92BFDC DDA3B8 8ECBB5 DDE3CF 7F9F87 FFA590 BFDF9C F6D88C B2D5EA EFC0CF ACDECB FFFCF3') },

  { meta: [RR, 'Rooftop Rain', 'Rain on a flat roof. A cat watches the city, and now and then a train.', 'dark painted rain moving'],
    performance: { maxFps: 15 }, // a drawn film; rain has the whole screen painted anew every time
    palette: { accent: '#F0B95A', accent2: '#C9654F', bg: '#18233C', surface: '#233252', text: '#EEF2F8', muted: '#A9B6CC' }, scene: rainy,
    widgets: [{ id: 'clock', name: 'Clock', width: 480, height: 190, anchor: 'topLeft', x: 250, y: 92, clickThrough: true, layers: [text([0, 0, 480, 136], '{time:H:mm}', ['IM FELL Double Pica', 132, 400], '#EEF2F8', { shadow: { color: '#0B122480', blur: 12, x: 0, y: 3 } }), text([6, 138, 474, 44], '{date:dddd, d MMMM}', ['IM FELL Double Pica', 32, 400], '#EEF2F8', { shadow: { color: '#0B122490', blur: 8, x: 0, y: 2 } })] }],
    taskbar: tinted('#141D33F2'), mouse: { cursors: { builtin: 'nib', fill: '#F3DFA8', outline: '#18233C' } }, windows: { accent: '#A9683A', darkApps: true, darkSystem: true, transparency: true }, sounds: pack('water', 'water'), lockScreen: 'roof',
    terminal: terminal('#141D33', '#E6ECF6', '#F0B95A', '#33466E', '233252 E9877A 9DC495 F0C274 8FB4E3 C6A2D6 86C6CC D3DCEA 7687A6 F7A498 B7D9AE F7D597 AFCBF0 DABDE6 A6DDE1 F8FAFD') },
];

for (const { meta: [id, name, description, tags], scene, lockScreen, ...rest } of WORLDS) {
  const source = { type: 'scene', ...Object.fromEntries(Object.entries(scene).filter(([, v]) => v !== null)) };
  save('themes', id, { format: 1, meta: { id, name, author: 'WinThemr', description, version: '1.0.0', tags: tags.split(' '), preview: `builtin:preview/theme/${id}` }, palette: rest.palette, wallpapers: [{ source }], ...rest, icons: { pack: { builtin: `builtin:iconpack/${id}` } }, lockScreen: { image: picture(id, lockScreen) }, hotkeys: [{ keys: 'Ctrl+Alt+W', action: system('studio') }] });
  save('wallpapers', id, { id, name, description, tags: tags.split(' '), wallpaper: source });
}
console.log(`${WORLDS.length} worlds`, missing.size ? `Sounds not there yet: ${[...missing].join(' ')}` : '');
