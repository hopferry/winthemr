// Every trigger, condition, action and behaviour as a plain sentence. `{name}`
// in a sentence is a word that can be changed; `fields` says how. The scene
// editor, the sound screen and the import screen all speak through this list.
import { complete, type Condition, type Do, type Move, type Trigger } from '$lib/model';
import type { IconName } from '$lib/ui/icons';

export type Slot =
  | { as: 'actor'; pointer?: boolean; none?: string }
  | { as: 'zone'; none: string }
  | { as: 'drop' } // An area or an actor, or nowhere in particular.
  | { as: 'page' } | { as: 'playlist' } | { as: 'animation'; of: string }
  | { as: 'number'; min: number; max: number; step?: number; unit?: string; scale?: number; /** Up to this value, say this. */ words?: [number, string][] }
  | { as: 'choice'; options: [string, string][] }
  | { as: 'text'; placeholder: string; live?: boolean }
  | { as: 'name'; what: string } // A value or signal of the scene, by name.
  | { as: 'app'; none?: string }
  | { as: 'time' } | { as: 'days' } | { as: 'source' } | { as: 'value' } | { as: 'sounds' } | { as: 'colors' } | { as: 'action' }
  | { as: 'yes'; yes: string; no: string };

export interface Word<T> {
  id: string; group: string; icon: IconName;
  /** In the menu. */
  menu: string;
  say: string;
  fields: Record<string, Slot>;
  first: Partial<T> & { type: string };
  /** Only makes sense inside a scene. */
  scene?: boolean;
  /** Shown under the sentence while editing it. */
  more?: string[];
}

const SPEED: Slot = { as: 'number', min: 5, max: 400, step: 5, words: [[25, 'very slowly'], [55, 'slowly'], [110, 'at a walk'], [220, 'quickly'], [1e9, 'in a rush']] };
const SECONDS = (min: number, max: number, step = 0.1): Slot => ({ as: 'number', min, max, step, unit: 's' });
const EASE: Slot = { as: 'choice', options: [['smooth', 'smoothly'], ['linear', 'evenly'], ['bounce', 'with a bounce'], ['spring', 'like a spring']] };
const WHO: Slot = { as: 'actor' };
const IS: Slot = { as: 'choice', options: [['=', 'is'], ['!=', 'is not'], ['>', 'is over'], ['<', 'is under'], ['>=', 'is at least'], ['<=', 'is at most']] };

// --------------------------------------------------------------- behaviours

export const MOVES: Word<Move>[] = [
  { id: 'wander', group: 'Walks and swims', icon: 'paw', menu: 'Walks around', say: 'Walks around in {zone}, {speed}, and rests for {rest}', fields: { zone: { as: 'zone', none: 'its whole stage' }, speed: SPEED, rest: SECONDS(0, 60, 0.5) }, first: { type: 'wander' } },
  { id: 'path', group: 'Walks and swims', icon: 'route', menu: 'Follows a path', say: 'Follows its path {speed}, {repeat}', fields: { speed: SPEED, repeat: { as: 'choice', options: [['loop', 'round and round'], ['backAndForth', 'back and forth'], ['once', 'once']] } }, first: { type: 'path', repeat: 'loop' } },
  { id: 'follow', group: 'Walks and swims', icon: 'heart', menu: 'Follows the pointer or a friend', say: 'Follows {target} {speed}, and stops {distance} away', fields: { target: { as: 'actor', pointer: true }, speed: SPEED, distance: { as: 'number', min: 0, max: 600, step: 10 } }, first: { type: 'follow', target: 'pointer', speed: 90, distance: 60 } },
  { id: 'flee', group: 'Walks and swims', icon: 'run', menu: 'Runs away', say: 'Runs away from {target} {speed}, when it is closer than {distance}', fields: { target: { as: 'actor', pointer: true }, speed: SPEED, distance: { as: 'number', min: 20, max: 800, step: 10 } }, first: { type: 'flee', target: 'pointer', speed: 180 } },
  { id: 'drift', group: 'Walks and swims', icon: 'cloud', menu: 'Drifts past, like a cloud', say: 'Drifts {x} across and {y} down each second, and comes back on the other side', fields: { x: { as: 'number', min: -300, max: 300 }, y: { as: 'number', min: -300, max: 300 } }, first: { type: 'drift', x: 12 } },
  ...([['float', 'Floats up and down', 'bubble', 10], ['sway', 'Sways, like a branch', 'leaf', 4], ['spin', 'Spins', 'rotate', 1], ['pulse', 'Breathes', 'heart', 4], ['bounce', 'Bounces', 'ball', 24], ['orbit', 'Goes round in circles', 'ring', 60], ['shake', 'Shivers', 'bolt', 3]] satisfies [string, string, IconName, number][])
    .map(([kind, menu, icon, amount]): Word<Move> => ({ id: `loop:${kind}`, group: 'On the spot', icon, menu, say: `${menu.split(',')[0]}, {amount} strong, every {seconds}`, fields: { amount: { as: 'number', min: 0, max: 200 }, seconds: SECONDS(0.2, 60) }, first: { type: 'loop', kind, amount } })),
  { id: 'look', group: 'Reacts', icon: 'eye', menu: 'Looks at the pointer', say: 'Looks at the pointer, moving {amount}', fields: { amount: { as: 'number', min: 0, max: 60, words: [[0, 'on the spot'], [1e9, '']] } }, first: { type: 'look', amount: 0 } },
  { id: 'dance', group: 'Reacts', icon: 'music', menu: 'Dances to music', say: 'Dances to music, {amount} strong', fields: { amount: { as: 'number', min: 1, max: 100 } }, first: { type: 'dance' } },
];

// ----------------------------------------------------------------- triggers

const system = (event: string, group: string, icon: IconName, menu: string, app = false): Word<Trigger> => ({
  id: `system:${event}`, group, icon, menu, say: app ? `${menu} {app}` : menu, fields: app ? { app: { as: 'app', none: '(any)' } } : {}, first: { type: 'system', event, app: null } as never,
});

export const TRIGGERS: Word<Trigger>[] = [
  { id: 'click', group: 'Pointer', icon: 'mouse', menu: 'Something is clicked', say: '{actor} is clicked', fields: { actor: WHO }, first: { type: 'click' }, scene: true },
  { id: 'doubleClick', group: 'Pointer', icon: 'mouse', menu: 'Something is double-clicked', say: '{actor} is double-clicked', fields: { actor: WHO }, first: { type: 'doubleClick' }, scene: true },
  { id: 'hoverStart', group: 'Pointer', icon: 'pin', menu: 'The pointer comes over something', say: 'the pointer comes over {actor}', fields: { actor: WHO }, first: { type: 'hoverStart' }, scene: true },
  { id: 'hoverEnd', group: 'Pointer', icon: 'pin', menu: 'The pointer leaves something', say: 'the pointer leaves {actor}', fields: { actor: WHO }, first: { type: 'hoverEnd' }, scene: true },
  { id: 'grabbed', group: 'Picking up', icon: 'hand', menu: 'Something is picked up', say: '{actor} is picked up', fields: { actor: WHO }, first: { type: 'grabbed' }, scene: true },
  { id: 'dropped', group: 'Picking up', icon: 'hand', menu: 'Something is put down', say: '{actor} is put down {on}', fields: { actor: WHO, on: { as: 'drop' } }, first: { type: 'dropped', on: null }, scene: true },
  { id: 'landed', group: 'Picking up', icon: 'ball', menu: 'Something lands on the ground', say: '{actor} lands', fields: { actor: WHO }, first: { type: 'landed' }, scene: true },
  { id: 'meets', group: 'On the stage', icon: 'heart', menu: 'Two actors meet', say: '{actor} meets {other}', fields: { actor: WHO, other: WHO }, first: { type: 'meets' }, scene: true },
  { id: 'enters', group: 'On the stage', icon: 'area', menu: 'Someone enters an area', say: '{actor} enters {zone}', fields: { actor: WHO, zone: { as: 'zone', none: 'an area' } }, first: { type: 'enters' }, scene: true },
  { id: 'pageOpened', group: 'On the stage', icon: 'pages', menu: 'A page opens', say: 'the page {page} opens', fields: { page: { as: 'page' } }, first: { type: 'pageOpened' }, scene: true },
  { id: 'every', group: 'Time', icon: 'clock', menu: 'Every so often', say: 'every {seconds}, up to {vary} later', fields: { seconds: SECONDS(0.5, 3600, 0.5), vary: SECONDS(0, 3600, 0.5) }, first: { type: 'every', seconds: 20, vary: 10 } },
  { id: 'at', group: 'Time', icon: 'clock', menu: 'At a time', say: 'it is {time}', fields: { time: { as: 'time' } }, first: { type: 'at', time: '18:00' } },
  { id: 'hour', group: 'Time', icon: 'clock', menu: 'Every hour, on the hour', say: 'a new hour starts', fields: {}, first: { type: 'hour' } },
  system('appOpen', 'Apps and windows', 'window', 'an app opens', true), system('appClose', 'Apps and windows', 'window', 'an app closes', true),
  system('windowFocus', 'Apps and windows', 'window', 'a window comes to the front', true), system('windowMinimize', 'Apps and windows', 'minus', 'a window is minimised', true),
  system('windowMaximize', 'Apps and windows', 'maximize', 'a window is maximised', true), system('windowRestore', 'Apps and windows', 'restore', 'a window goes back to its size', true),
  system('gameStart', 'Apps and windows', 'game', 'a game starts'), system('gameEnd', 'Apps and windows', 'game', 'a game ends'),
  system('startOpen', 'Desktop', 'start', 'Start opens'), system('startClose', 'Desktop', 'start', 'Start closes'), system('dockClick', 'Desktop', 'dock', 'the dock is clicked'), system('dockHover', 'Desktop', 'dock', 'the pointer moves over the dock'),
  system('widgetClick', 'Desktop', 'widgets', 'a widget is clicked'), system('notification', 'Desktop', 'bell', 'a message pops up'), system('volumeChange', 'Desktop', 'volume', 'the volume changes'), system('recycleBin', 'Desktop', 'trash', 'the recycle bin changes'),
  system('signIn', 'This PC', 'power', 'you sign in'), system('lock', 'This PC', 'lock', 'the PC is locked'), system('unlock', 'This PC', 'unlock', 'the PC is unlocked'), system('sleep', 'This PC', 'moon', 'the PC goes to sleep'), system('wake', 'This PC', 'sun', 'the PC wakes up'),
  system('idle', 'This PC', 'moon', 'nobody uses the PC for a while'), system('idleEnd', 'This PC', 'sun', 'somebody comes back'),
  system('chargerOn', 'Power and devices', 'bolt', 'the charger is plugged in'), system('chargerOff', 'Power and devices', 'bolt', 'the charger is taken out'), system('batteryLow', 'Power and devices', 'battery', 'the battery is low'), system('batteryFull', 'Power and devices', 'battery', 'the battery is full'),
  system('networkOn', 'Power and devices', 'globe', 'the internet comes back'), system('networkOff', 'Power and devices', 'globe', 'the internet drops out'), system('deviceOn', 'Power and devices', 'usb', 'a device is plugged in'), system('deviceOff', 'Power and devices', 'usb', 'a device is taken out'),
  system('musicStart', 'Music', 'music', 'music starts in another app'), system('musicStop', 'Music', 'music', 'music stops in another app'), system('trackChange', 'Music', 'music', 'a new song starts'), system('beat', 'Music', 'music', 'the music has a beat'),
  system('themeStart', 'WinThemr', 'palette', 'this theme starts'), system('themeChange', 'WinThemr', 'palette', 'the theme changes'),
  { id: 'becomes', group: 'Advanced', icon: 'gauge', menu: 'A live value reaches something', say: '{value} {is} {to}', fields: { value: { as: 'source' }, is: IS, to: { as: 'value' } }, first: { type: 'becomes', value: 'cpu.percent', is: '>', to: 90 } },
  { id: 'signal', group: 'Advanced', icon: 'bell', menu: 'A signal arrives', say: 'the signal {name} arrives', fields: { name: { as: 'name', what: 'signal' } }, first: { type: 'signal' } },
];

// --------------------------------------------------------------- conditions

const SEASONS: [string, string][] = [['spring', 'spring'], ['summer', 'summer'], ['autumn', 'autumn'], ['winter', 'winter']];
export const CONDITIONS: Word<Condition>[] = [
  { id: 'between', group: 'Time', icon: 'clock', menu: 'Between two times', say: 'it is between {from} and {to}', fields: { from: { as: 'time' }, to: { as: 'time' } }, first: { type: 'between', from: '20:00', to: '07:00' } },
  { id: 'days', group: 'Time', icon: 'calendar', menu: 'On some days', say: 'it is {days}', fields: { days: { as: 'days' } }, first: { type: 'days', days: ['sat', 'sun'] } },
  { id: 'season', group: 'Time', icon: 'leaf', menu: 'In a season', say: 'it is {is}', fields: { is: { as: 'choice', options: SEASONS } }, first: { type: 'season', is: 'winter' } },
  { id: 'appRunning', group: 'This PC', icon: 'window', menu: 'An app is open', say: '{app} is open', fields: { app: { as: 'app' } }, first: { type: 'appRunning', app: '' } },
  { id: 'musicPlaying', group: 'This PC', icon: 'music', menu: 'Another app plays sound', say: 'another app plays sound', fields: {}, first: { type: 'musicPlaying' } },
  { id: 'fullScreen', group: 'This PC', icon: 'maximize', menu: 'Something is full screen', say: 'something is full screen', fields: {}, first: { type: 'fullScreen' } },
  { id: 'onBattery', group: 'This PC', icon: 'battery', menu: 'It runs on battery', say: 'it runs on battery', fields: {}, first: { type: 'onBattery' } },
  { id: 'page', group: 'On the stage', icon: 'pages', menu: 'A page is open', say: 'the page {page} is open', fields: { page: { as: 'page' } }, first: { type: 'page' }, scene: true },
  { id: 'value', group: 'Advanced', icon: 'gauge', menu: 'A value is…', say: '{value} {is} {to}', fields: { value: { as: 'source' }, is: IS, to: { as: 'value' } }, first: { type: 'value', value: 'weather.rain', is: '>', to: 50 } },
];

// ------------------------------------------------------------------- things to do

const BURSTS: [string, string][] = [['hearts', 'hearts'], ['stars', 'stars'], ['confetti', 'confetti'], ['dust', 'dust'], ['splash', 'a splash'], ['sparks', 'sparks'], ['notes', 'music notes'], ['leaves', 'leaves']];
export const DOES: Word<Do>[] = [
  { id: 'sound', group: 'Sound', icon: 'volume', menu: 'Play a sound', say: 'play {sounds}', fields: { sounds: { as: 'sounds' }, volume: { as: 'number', min: 0, max: 1, step: 0.01, scale: 100, unit: '%' }, vary: { as: 'number', min: 0, max: 0.5, step: 0.01, scale: 100, unit: '%' } }, more: ['volume', 'vary'], first: { type: 'sound', sounds: [] } },
  { id: 'music', group: 'Sound', icon: 'music', menu: 'Start or stop music', say: '{command} {playlist}', fields: { command: { as: 'choice', options: [['play', 'play'], ['stop', 'stop'], ['next', 'skip a song in']] }, playlist: { as: 'playlist' } }, first: { type: 'music', command: 'play' } },
  { id: 'burst', group: 'Show', icon: 'sparkle', menu: 'Show hearts, stars or a splash', say: 'show {style} on {actor}', fields: { style: { as: 'choice', options: BURSTS }, actor: WHO, colors: { as: 'colors' } }, more: ['colors'], first: { type: 'burst', style: 'hearts' }, scene: true },
  { id: 'say', group: 'Show', icon: 'bubble', menu: 'Say something', say: '{actor} says {text} for {seconds}', fields: { actor: WHO, text: { as: 'text', placeholder: 'Quack!', live: true }, seconds: SECONDS(0.5, 30, 0.5) }, first: { type: 'say', text: 'Hello!' }, scene: true },
  { id: 'animate', group: 'Show', icon: 'film', menu: 'Play an animation', say: '{actor} plays {animation}', fields: { actor: WHO, animation: { as: 'animation', of: 'actor' } }, first: { type: 'animate' }, scene: true },
  { id: 'show', group: 'Show', icon: 'eye', menu: 'Make something appear', say: '{actor} appears', fields: { actor: WHO }, first: { type: 'show' }, scene: true },
  { id: 'hide', group: 'Show', icon: 'eyeOff', menu: 'Make something disappear', say: '{actor} disappears', fields: { actor: WHO }, first: { type: 'hide' }, scene: true },
  { id: 'moveTo', group: 'Move', icon: 'route', menu: 'Go somewhere', say: '{actor} goes to {x} across, {y} down, in {seconds}, {ease}', fields: { actor: WHO, x: { as: 'number', min: 0, max: 1920 }, y: { as: 'number', min: 0, max: 1080 }, seconds: SECONDS(0, 20), ease: EASE }, first: { type: 'moveTo', x: 960, y: 700, ease: 'smooth' }, scene: true },
  { id: 'tween', group: 'Move', icon: 'resize', menu: 'Grow, turn or fade', say: 'change the {property} of {actor} to {to} in {seconds}, {ease}', fields: { property: { as: 'choice', options: [['width', 'width'], ['height', 'height'], ['rotation', 'turn'], ['opacity', 'strength'], ['x', 'place across'], ['y', 'place down']] }, actor: WHO, to: { as: 'number', min: 0, max: 1920, step: 0.1 }, seconds: SECONDS(0, 20), ease: EASE }, first: { type: 'tween', property: 'rotation', to: 15, ease: 'smooth' }, scene: true },
  { id: 'spawn', group: 'Move', icon: 'copy', menu: 'Add another one', say: 'add another {actor} {atPointer}, at most {limit}', fields: { actor: WHO, atPointer: { as: 'yes', yes: 'at the pointer', no: 'in its area' }, limit: { as: 'number', min: 1, max: 100 } }, first: { type: 'spawn', atPointer: true, limit: 20 }, scene: true },
  { id: 'remove', group: 'Move', icon: 'trash', menu: 'Take something away', say: 'take {actor} away', fields: { actor: WHO }, first: { type: 'remove' }, scene: true },
  { id: 'page', group: 'Do', icon: 'pages', menu: 'Go to a page', say: 'open {page}', fields: { page: { as: 'page' } }, first: { type: 'page' }, scene: true },
  { id: 'act', group: 'Do', icon: 'rocket', menu: 'Open an app, control music…', say: '{action}', fields: { action: { as: 'action' } }, first: { type: 'act', action: { type: 'open', target: '' } } as never },
  { id: 'add', group: 'Count', icon: 'plus', menu: 'Add to a number', say: 'add {by} to {name}', fields: { by: { as: 'number', min: -100, max: 100 }, name: { as: 'name', what: 'number' } }, first: { type: 'add', by: 1 }, scene: true },
  { id: 'set', group: 'Count', icon: 'text', menu: 'Set a value', say: 'set {name} to {to}', fields: { name: { as: 'name', what: 'value' }, to: { as: 'value' } }, first: { type: 'set', to: 0 }, scene: true },
  { id: 'signal', group: 'Count', icon: 'bell', menu: 'Send a signal', say: 'send the signal {name}', fields: { name: { as: 'name', what: 'signal' } }, first: { type: 'signal' } },
];

// ------------------------------------------------------------------ using them

export type Part = 'Trigger' | 'Condition' | 'Do' | 'Move';
export type Said = { type: string } & Record<string, unknown>;
const LISTS = { Trigger: TRIGGERS, Condition: CONDITIONS, Do: DOES, Move: MOVES } as unknown as Record<Part, Word<Said>[]>;
export const listFor = (part: Part, scene: boolean) => LISTS[part].filter((w) => scene || !w.scene);

/** The entry a value belongs to; `system` and `loop` hold many. */
export function wordFor(part: Part, value: Said): Word<Said> | undefined {
  const id = value.type === 'system' ? `system:${value.event}` : value.type === 'loop' ? `loop:${value.kind}` : value.type;
  return LISTS[part].find((w) => w.id === id);
}

/** What a rule can talk about. */
export interface Cast {
  scene: boolean;
  actors: { id: string; name: string; tags: string[]; animations: string[] }[];
  zones: string[]; pages: string[]; playlists: { id: string; name: string }[]; names: string[];
}
export const NOBODY: Cast = { scene: false, actors: [], zones: [], pages: [], playlists: [], names: [] };

/** A new value for a menu entry, filled with what the scene has. */
export function make<T>(part: Part, word: Word<T>, cast: Cast, who = ''): T {
  const v = complete<Said>(part, structuredClone(word.first)).value;
  const me = who || cast.actors[0]?.id || '';
  for (const [k, f] of Object.entries(word.fields)) {
    if (f.as === 'actor' && !v[k] && !f.none) v[k] = k === 'other' ? cast.actors.find((a) => a.id !== me)?.id ?? '' : me;
    if (f.as === 'zone' && !v[k] && word.id === 'enters') v[k] = cast.zones[0] ?? '';
    if (f.as === 'page' && !v[k]) v[k] = cast.pages.at(-1) ?? '';
    if (f.as === 'playlist' && !v[k]) v[k] = cast.playlists[0]?.id ?? '';
    if (f.as === 'animation' && !v[k]) v[k] = cast.actors.find((a) => a.id === me)?.animations.find((a) => a === 'happy') ?? cast.actors.find((a) => a.id === me)?.animations[0] ?? '';
    if (f.as === 'name' && !v[k]) v[k] = cast.names[0] ?? 'count';
  }
  return v as T;
}

const DAY = { mon: 'Monday', tue: 'Tuesday', wed: 'Wednesday', thu: 'Thursday', fri: 'Friday', sat: 'Saturday', sun: 'Sunday' } as Record<string, string>;
export const DAYS = Object.keys(DAY);
export const list = (items: string[], and = 'and') => (items.length < 2 ? items.join('') : `${items.slice(0, -1).join(', ')} ${and} ${items.at(-1)}`);
const fileName = (ref: string) => (ref.split('/').pop() ?? '').replace(/(-[0-9a-f]{8})?\.\w+$/, '').replace(/[-_]+/g, ' ');

export const whoIs = (cast: Cast, id: string) => {
  if (id === 'pointer') return 'the pointer';
  if (id === 'this') return 'the same one';
  const a = cast.actors.find((x) => x.id === id);
  if (a) return a.name || a.id;
  return cast.actors.some((x) => x.tags.includes(id)) ? `any ${id}` : '';
};

/** How a word reads right now; empty means it still has to be chosen. */
export function show(slot: Slot, value: unknown, cast: Cast, action: (v: unknown) => string = () => ''): string {
  switch (slot.as) {
    case 'actor': return value ? whoIs(cast, String(value)) : slot.none ?? '';
    case 'zone': return value ? (cast.zones.includes(String(value)) ? String(value) : '') : slot.none;
    case 'drop': return value ? `on ${whoIs(cast, String(value)) || value}` : 'anywhere';
    case 'page': if (value === 'next' || value === 'previous') return `the ${value} page`; return cast.pages.includes(String(value)) ? String(value) : '';
    case 'playlist': return cast.playlists.find((p) => p.id === value)?.name ?? '';
    case 'number': {
      const n = Number(value) || 0, word = slot.words?.find(([to]) => n <= to)?.[1];
      return word || `${Number((n * (slot.scale ?? 1)).toFixed(2))}${slot.unit === '%' ? '%' : slot.unit ? ` ${slot.unit}` : ''}`;
    }
    case 'choice': return slot.options.find(([id]) => id === value)?.[1] ?? slot.options[0][1];
    case 'yes': return value ? slot.yes : slot.no;
    case 'app': return value ? String(value).replace(/\.exe$/i, '') : slot.none ?? '';
    case 'days': return list((value as string[]).map((d) => DAY[d] ?? d), 'or');
    case 'sounds': { const v = value as string[]; return v.length > 1 ? `one of ${v.length} sounds` : v.length ? fileName(v[0]) : ''; }
    case 'colors': return (value as string[]).length ? 'own colours' : 'usual colours';
    case 'action': return action(value);
    case 'text': return value ? `“${value}”` : '';
    default: return value === null || value === undefined ? '' : String(value);
  }
}

export type Token = { text: string } | { key: string; slot: Slot };
/** Cuts a sentence into words and gaps. */
export const tokens = (word: Word<never> | Word<Said>): Token[] =>
  word.say.split(/(\{\w+\})/).filter(Boolean).map((p) => (/^\{\w+\}$/.test(p) ? { key: p.slice(1, -1), slot: word.fields[p.slice(1, -1)] } : { text: p }));

/** The whole sentence as text, for lists, screen readers and the import screen. */
export function sentence(part: Part, value: Said, cast: Cast, action?: (v: unknown) => string): string {
  if (value.type === 'not') return `not: ${sentence('Condition', value.not as Said, cast, action)}`;
  if (value.type === 'any') return list((value.any as Said[]).map((c) => sentence('Condition', c, cast, action)), 'or');
  const w = wordFor(part, value);
  if (!w) return value.type === 'nothing' ? 'nothing' : value.type;
  return tokens(w).map((t) => ('text' in t ? t.text : show(t.slot, value[t.key], cast, action) || '…')).join('').replace(/\s+/g, ' ').trim();
}
