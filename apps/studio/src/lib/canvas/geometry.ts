// Pure maths for moving, sizing, turning and lining things up.
import type { Box } from '$lib/render/scene';

export interface Item { id: string; box: Box; turn: number }
export type Handle = 'n' | 's' | 'e' | 'w' | 'ne' | 'nw' | 'se' | 'sw';
export interface Guide { axis: 'x' | 'y'; at: number; from: number; to: number }

const rad = (d: number) => (d * Math.PI) / 180;

/** The upright box around a turned one. */
export function bounds({ box: b, turn }: { box: Box; turn: number }): Box {
  if (!turn) return { ...b };
  const c = Math.abs(Math.cos(rad(turn))), s = Math.abs(Math.sin(rad(turn)));
  const w = b.w * c + b.h * s, h = b.w * s + b.h * c;
  return { x: b.x + (b.w - w) / 2, y: b.y + (b.h - h) / 2, w, h };
}

export function union(list: Box[]): Box {
  const x = Math.min(...list.map((b) => b.x)), y = Math.min(...list.map((b) => b.y));
  return { x, y, w: Math.max(...list.map((b) => b.x + b.w)) - x, h: Math.max(...list.map((b) => b.y + b.h)) - y };
}

export const overlaps = (a: Box, b: Box) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

/**
 * Nudges `moving` so an edge or its middle meets another box's, or the
 * area's edges, middle or safe margin.
 */
export function snap(moving: Box, others: Box[], area: Box, reach: number, margin = 0): { dx: number; dy: number; guides: Guide[] } {
  const guides: Guide[] = [];
  const along = (axis: 'x' | 'y'): number => {
    const [p, l] = axis === 'x' ? (['x', 'w'] as const) : (['y', 'h'] as const);
    const [q, m] = axis === 'x' ? (['y', 'h'] as const) : (['x', 'w'] as const);
    const mine = [moving[p], moving[p] + moving[l] / 2, moving[p] + moving[l]];
    let best: { d: number; at: number; box: Box } | null = null;
    const offer = (at: number, box: Box) => { for (const v of mine) { const d = at - v; if (Math.abs(d) <= reach && (!best || Math.abs(d) < Math.abs(best.d) - 0.001)) best = { d, at, box }; } };
    for (const e of [0, area[l] / 2, area[l]]) offer(area[p] + e, area);
    if (margin) { offer(area[p] + margin, area); offer(area[p] + area[l] - margin, area); }
    for (const o of others) for (const e of [0, o[l] / 2, o[l]]) offer(o[p] + e, o);
    const hit = best as { d: number; at: number; box: Box } | null;
    if (!hit) return 0;
    const all = union([{ ...moving }, hit.box]);
    guides.push({ axis, at: hit.at, from: all[q], to: all[q] + all[m] });
    return hit.d;
  };
  return { dx: along('x'), dy: along('y'), guides };
}

/** Drags a handle of a turned box; the opposite side stays where it is. */
export function resize(b: Box, turn: number, handle: Handle, dx: number, dy: number, opt: { ratio?: boolean; min?: number } = {}): Box {
  const min = opt.min ?? 8, c = Math.cos(rad(turn)), s = Math.sin(rad(turn));
  // Pointer movement in the box's own directions.
  const lx = dx * c + dy * s, ly = -dx * s + dy * c;
  const hx = handle.includes('e') ? 1 : handle.includes('w') ? -1 : 0, hy = handle.includes('s') ? 1 : handle.includes('n') ? -1 : 0;
  let w = Math.max(min, b.w + lx * hx), h = Math.max(min, b.h + ly * hy);
  if (opt.ratio && b.w > 0 && b.h > 0) {
    const k = hx && hy ? Math.max(w / b.w, h / b.h) : hx ? w / b.w : h / b.h;
    w = Math.max(min, b.w * k); h = Math.max(min, b.h * k);
  }
  const mx = ((w - b.w) / 2) * hx, my = ((h - b.h) / 2) * hy;
  const cx = b.x + b.w / 2 + mx * c - my * s, cy = b.y + b.h / 2 + mx * s + my * c;
  return { x: cx - w / 2, y: cy - h / 2, w, h };
}

/** Degrees from the box's middle to a point; 0 is straight up. */
export function angleTo(b: Box, x: number, y: number, step = 0): number {
  const a = (Math.atan2(y - (b.y + b.h / 2), x - (b.x + b.w / 2)) * 180) / Math.PI + 90;
  const near = step ? Math.round(a / step) * step : [0, 45, 90, 135, 180, 225, 270].find((v) => Math.abs(a - v) < 3) ?? Math.round(a);
  return ((near + 540) % 360) - 180;
}

export type Align = 'left' | 'center' | 'right' | 'top' | 'middle' | 'bottom';
/** New top-left corners. One item lines up with the area, several with each other. */
export function align(items: Item[], how: Align, area: Box): Map<string, { x: number; y: number }> {
  const boxes = items.map(bounds), to = items.length > 1 ? union(boxes) : area;
  return new Map(items.map((it, i) => {
    const b = boxes[i];
    let dx = 0, dy = 0;
    if (how === 'left') dx = to.x - b.x;
    if (how === 'center') dx = to.x + to.w / 2 - b.x - b.w / 2;
    if (how === 'right') dx = to.x + to.w - b.x - b.w;
    if (how === 'top') dy = to.y - b.y;
    if (how === 'middle') dy = to.y + to.h / 2 - b.y - b.h / 2;
    if (how === 'bottom') dy = to.y + to.h - b.y - b.h;
    return [it.id, { x: it.box.x + dx, y: it.box.y + dy }];
  }));
}

/** Equal gaps between three or more items. */
export function spread(items: Item[], axis: 'x' | 'y'): Map<string, { x: number; y: number }> {
  const l = axis === 'x' ? 'w' : 'h';
  const list = items.map((it) => ({ it, b: bounds(it) })).sort((a, b) => a.b[axis] - b.b[axis]);
  const all = union(list.map((x) => x.b));
  const gap = (all[l] - list.reduce((n, x) => n + x.b[l], 0)) / Math.max(1, list.length - 1);
  let at = all[axis];
  return new Map(list.map(({ it, b }) => { const d = at - b[axis]; at += b[l] + gap; return [it.id, { x: it.box.x + (axis === 'x' ? d : 0), y: it.box.y + (axis === 'y' ? d : 0) }]; }));
}
