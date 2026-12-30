// Where windows go in each layout, and how movements speed up and slow down.
// The same arithmetic as crates/theme/src/arrange.rs; a unit test runs both
// against crates/theme/tests/arrange-cases.json.
import type { Arrange } from '$lib/model';
import type { Box } from './scene';

export const LAYOUTS = ['free', 'columns', 'rows', 'grid', 'main', 'centre', 'spiral', 'single'] as const;

const inset = (b: Box, by: number): Box => { const dx = Math.min(by, b.w * 0.4), dy = Math.min(by, b.h * 0.4); return { x: b.x + dx, y: b.y + dy, w: b.w - dx * 2, h: b.h - dy * 2 }; };

function cut(b: Box, across: boolean, part: number, space: number): [Box, Box] {
  const whole = across ? b.w : b.h, gap = Math.min(space, whole * 0.4), first = (whole - gap) * part, rest = whole - gap - first;
  return across ? [{ ...b, w: first }, { ...b, x: b.x + first + gap, w: rest }] : [{ ...b, h: first }, { ...b, y: b.y + first + gap, h: rest }];
}

function share(b: Box, across: boolean, count: number, space: number): Box[] {
  const whole = across ? b.w : b.h, gap = count > 1 ? Math.min(space, (whole * 0.4) / (count - 1)) : 0, each = (whole - gap * (count - 1)) / Math.max(1, count);
  return Array.from({ length: count }, (_, i) => (across ? { ...b, x: b.x + i * (each + gap), w: each } : { ...b, y: b.y + i * (each + gap), h: each }));
}

function mainAndStack(a: Arrange, room: Box, count: number, part: number, gap: number): Box[] {
  const across = a.mainSide !== 'top' && a.mainSide !== 'bottom', last = a.mainSide === 'right' || a.mainSide === 'bottom';
  const [one, two] = cut(room, across, last ? 1 - part : part, gap), [main, stack] = last ? [two, one] : [one, two];
  return [main, ...share(stack, !across, count - 1, gap)];
}

/** One place per window, in order; the first window is the main one. */
export function places(a: Arrange, whole: Box, count: number, scale = 1): Box[] {
  if (!count || a.layout === 'free') return [];
  const gap = Math.max(0, a.gap) * scale, alone = count === 1 || a.layout === 'single';
  const room = alone && !a.marginWhenAlone ? whole : inset(whole, Math.max(0, a.margin) * scale);
  const part = Math.max(0.2, Math.min(0.8, a.mainShare / 100));
  if (a.layout === 'single') return Array.from({ length: count }, () => ({ ...room }));
  if (count === 1) return [room];
  if (a.layout === 'rows') return share(room, false, count, gap);
  if (a.layout === 'grid') {
    const columns = Math.ceil(Math.sqrt(count));
    let left = count;
    return share(room, false, Math.ceil(count / columns), gap).flatMap((row) => { const here = Math.min(left, columns); left -= here; return share(row, true, here, gap); });
  }
  if (a.layout === 'main' || (a.layout === 'centre' && count === 2)) return mainAndStack(a, room, count, part, gap);
  if (a.layout === 'centre') {
    const space = Math.min(gap, room.w * 0.2), side = ((room.w - space * 2) * (1 - part)) / 2, rest = count - 1;
    const main = { ...room, x: room.x + side + space, w: room.w - (side + space) * 2 };
    const right = share({ ...room, x: main.x + main.w + space, w: side }, false, Math.ceil(rest / 2), space), left = share({ ...room, w: side }, false, Math.floor(rest / 2), space);
    return [main, ...Array.from({ length: rest }, (_, i) => (i % 2 ? left : right)[i >> 1])];
  }
  if (a.layout === 'spiral') {
    const out: Box[] = [];
    let left = room;
    for (let i = 0; i < count - 1; i++) { const [one, rest] = cut(left, i % 2 === 0, i ? 0.5 : part, gap); out.push(one); left = rest; }
    return [...out, left];
  }
  return share(room, true, count, gap);
}

/** How far a movement is after `t` of its time. */
export function ease(curve: string, t: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  if (curve === 'linear') return t;
  if (curve === 'snappy') return 1 - (1 - t) ** 6;
  if (curve === 'spring') return 1 - Math.exp(-6.5 * t) * Math.cos(12 * t) * (1 - t ** 3);
  if (curve === 'bounce') {
    const k = 7.5625, d = 2.75;
    if (t < 1 / d) return k * t * t;
    if (t < 2 / d) return k * (t - 1.5 / d) ** 2 + 0.75;
    if (t < 2.5 / d) return k * (t - 2.25 / d) ** 2 + 0.9375;
    return k * (t - 2.625 / d) ** 2 + 0.984375;
  }
  return 1 - (1 - t) ** 3;
}
