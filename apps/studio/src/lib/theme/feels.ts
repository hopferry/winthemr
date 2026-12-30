// Ready-made ways for windows to behave, and names for every choice.
import type { Theme, WindowMove } from '$lib/model';
import type { Effect } from '$lib/render/moves';

export const LAYOUT_NAMES: Record<string, string> = { free: 'As you put them', columns: 'Columns', rows: 'Rows', grid: 'Grid', main: 'Main and stack', centre: 'Main in the middle', spiral: 'Spiral', single: 'One at a time' };
export const CURVE_NAMES: Record<string, string> = { smooth: 'Smooth', snappy: 'Quick, soft stop', spring: 'Springy', bounce: 'Bouncy', linear: 'Steady' };
export const FROM_NAMES: Record<string, string> = { auto: 'Whatever suits it', up: 'Above', down: 'Below', left: 'The left', right: 'The right', pointer: 'The mouse pointer' };

export type When = 'open' | 'close' | 'minimise' | 'restore';
export const WHENS: { id: When; label: string }[] = [{ id: 'open', label: 'Open' }, { id: 'close', label: 'Close' }, { id: 'minimise', label: 'Minimise' }, { id: 'restore', label: 'Come back' }];

const move = (effect: string, seconds: number, strength = 0.5, curve = 'linear', from = 'auto'): WindowMove => ({ effect, seconds, strength, curve, from });

export interface Feel { name: string; say: string; moves: Record<When, WindowMove>; travel: [string, number]; gap: number; corners: string }
/** They never switch a layout on: that moves people's own windows around. */
export const FEELS: Feel[] = [
  { name: 'Pudding', say: 'Everything wobbles', moves: { open: move('jelly', 0.9, 0.6), close: move('pop', 0.35, 0.8, 'spring'), minimise: move('genie', 0.5), restore: move('jelly', 0.8, 0.5) }, travel: ['spring', 0.6], gap: 16, corners: 'round' },
  { name: 'Magic lamp', say: 'In and out of the taskbar', moves: { open: move('genie', 0.55, 0.7), close: move('swirl', 0.5, 0.4, 'smooth'), minimise: move('genie', 0.5, 0.7), restore: move('genie', 0.5, 0.7) }, travel: ['smooth', 0.4], gap: 14, corners: 'round' },
  { name: 'Toy box', say: 'Falls in, breaks into blocks', moves: { open: move('drop', 0.8, 0.6), close: move('mosaic', 0.7, 0.6), minimise: move('genie', 0.45), restore: move('drop', 0.7, 0.4) }, travel: ['bounce', 0.6], gap: 18, corners: 'round' },
  { name: 'Bonfire', say: 'Handle with care', moves: { open: move('burn', 0.9, 0.5), close: move('burn', 0.8, 0.7), minimise: move('fade', 0.25, 0.5, 'smooth'), restore: move('burn', 0.7, 0.4) }, travel: ['smooth', 0.4], gap: 10, corners: 'roundSmall' },
  { name: 'Arcade', say: 'Big blocks, old screen', moves: { open: move('pixels', 0.6, 0.6), close: move('television', 0.4, 0.7, 'smooth'), minimise: move('pixels', 0.4, 0.6), restore: move('pixels', 0.4, 0.6) }, travel: ['snappy', 0.3], gap: 8, corners: 'square' },
  { name: 'Bad signal', say: 'Something is off', moves: { open: move('glitch', 0.45, 0.6), close: move('glitch', 0.35, 0.8), minimise: move('television', 0.35, 0.5, 'smooth'), restore: move('glitch', 0.35, 0.5) }, travel: ['snappy', 0.25], gap: 6, corners: 'square' },
  { name: 'Theatre', say: 'Doors, curtains, a card trick', moves: { open: move('door', 0.65, 0.5, 'spring'), close: move('flip', 0.45, 0.6, 'smooth'), minimise: move('blinds', 0.45, 0.5, 'smooth', 'down'), restore: move('blinds', 0.45, 0.5, 'smooth', 'up') }, travel: ['spring', 0.55], gap: 20, corners: 'round' },
  { name: 'Wet paper', say: 'Spreads from your pointer', moves: { open: move('ink', 0.7, 0.5, 'smooth', 'pointer'), close: move('ink', 0.5, 0.5, 'smooth', 'pointer'), minimise: move('fade', 0.25, 0.5, 'smooth'), restore: move('ink', 0.5, 0.4, 'smooth', 'pointer') }, travel: ['smooth', 0.45], gap: 12, corners: 'round' },
  { name: 'Whisper', say: 'Barely there', moves: { open: move('slide', 0.35, 0.05, 'snappy'), close: move('fade', 0.18, 0.5, 'smooth'), minimise: move('slide', 0.25, 0.08, 'smooth'), restore: move('slide', 0.3, 0.05, 'snappy') }, travel: ['snappy', 0.35], gap: 10, corners: 'round' },
  { name: 'No nonsense', say: 'At once, every time', moves: { open: move('snap', 0.05), close: move('snap', 0.05), minimise: move('snap', 0.05), restore: move('snap', 0.05) }, travel: ['snap', 0.05], gap: 4, corners: 'square' },
];

export function setFeel(t: Theme, f: Feel) {
  for (const w of WHENS) t.arrange[w.id] = { ...f.moves[w.id] };
  [t.arrange.travel, t.arrange.travelSeconds] = f.travel;
  t.arrange.gap = t.arrange.margin = f.gap;
  t.windows.corners = f.corners;
}
export const hasFeel = (t: Theme, f: Feel) => WHENS.every((w) => JSON.stringify({ ...t.arrange[w.id] }) === JSON.stringify(f.moves[w.id])) && t.arrange.travel === f.travel[0];

/** Every effect at its best speed, so chance only decides which. */
export const suited = (e: Effect, strength = 0.5): WindowMove => move(e.id, e.seconds, strength, e.curve);
export function surpriseFeel(t: Theme, effects: Effect[], rnd: () => number = Math.random) {
  if (!effects.length) return;
  const pick = <T>(list: T[]) => list[Math.floor(rnd() * list.length)], some = () => suited(pick(effects), Math.round((0.3 + rnd() * 0.6) * 20) / 20);
  t.arrange.open = some();
  t.arrange.close = some();
  t.arrange.minimise = some();
  // Coming back the way it went is what people expect.
  t.arrange.restore = { ...t.arrange.minimise };
  t.arrange.travel = pick(['smooth', 'snappy', 'spring', 'bounce']);
  t.arrange.travelSeconds = 0.5;
  t.arrange.gap = t.arrange.margin = pick([4, 8, 12, 16, 20, 28]);
}

/** What people from tiling window managers reach for, on keys Windows leaves free. */
export const SHORTCUTS: [string, string][] = [['Ctrl+Alt+Space', 'nextLayout'], ['Ctrl+Alt+J', 'nextWindow'], ['Ctrl+Alt+K', 'previousWindow'], ['Ctrl+Alt+Enter', 'makeMain'], ['Ctrl+Alt+S', 'swapWindow'], ['Ctrl+Alt+F', 'freeWindow'], ['Ctrl+Alt+L', 'widerMain'], ['Ctrl+Alt+H', 'narrowerMain']];
export function addShortcuts(t: Theme) {
  for (const [keys, command] of SHORTCUTS) {
    if (t.hotkeys.some((h) => h.keys.toLowerCase() === keys.toLowerCase() || (h.action.type === 'system' && h.action.command === command))) continue;
    t.hotkeys.push({ keys, action: { type: 'system', command } });
  }
}
