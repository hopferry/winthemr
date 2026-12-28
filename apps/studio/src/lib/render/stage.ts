// Draws a living wallpaper. Where things are comes from the engine's own stage
// (see lib/scene/runner.ts); here they are only painted.
import type { Actor, Layer, Scene as StageModel, Widget } from '$lib/model';
import { defaultOf } from '$lib/model';
import { bool, isOn, num, text, type Lookup } from './bindings';
import { css, mix, resolve } from './color';
import { assets, sizeOf } from './images';
import { paintParticles } from './particles';
import { drawFitted, fillStyle, paint, roundRect, type Ctx, type Scene } from './scene';
import { paintWidget } from './widget';

/** One actor, ready to draw; `x`, `y` is its middle. Mirrors `View` in stage/view.rs. */
export interface View {
  uid: number; actor: number; copy: number; x: number; y: number; width: number; height: number; rotation: number; opacity: number;
  mirrored: boolean; animation: string; cell: number | null; hover: number; bubble: { text: string; x: number; y: number; opacity: number } | null;
}
export interface Spark { style: string; x: number; y: number; size: number; turn: number; opacity: number; color: string }
export interface Frame { views: View[]; sparks: Spark[]; page: string; state: Record<string, unknown>; time: number }

/** The picture a sprite shows while it only stands there. */
export function restingCell(a: Actor): number | null {
  if (a.look.type !== 'sprite') return null;
  const all = a.look.animations;
  return (all.idle ?? Object.values(all)[0])?.frames[0] ?? 0;
}

/** `Actor.visible`, with the scene's own values: the same answer as `Play::look` in stage/play.rs. */
export function isThere(a: Actor, state: Record<string, unknown>, look: Lookup): boolean {
  if (!a.visible?.trim()) return true;
  const own = (v: unknown) => (typeof v === 'boolean' ? bool(v) : typeof v === 'number' ? num(v) : typeof v === 'string' ? text(v) : null);
  return isOn(a.visible, { get: (n) => (n.startsWith('state.') ? own(state[n.slice(6)]) : look.get(n)), now: () => look.now() });
}

/** A stage before anything has happened: everybody at their place. `ghost` is how much is left to see of those who are hidden. */
export function resting(m: StageModel, look: Lookup, page = m.pages[0] ?? '', ghost = 0): View[] {
  const seen = (a: Actor) => (a.count !== 0 && isThere(a, m.state, look) ? 1 : ghost); // none yet: a rule makes them
  return m.actors.map((a, actor) => ({ a, actor })).filter(({ a }) => (!a.page || a.page === page) && seen(a) > 0)
    .map(({ a, actor }, i) => ({ a, i, order: a.z ?? a.y, actor })).sort((p, q) => p.order - q.order || p.i - q.i)
    .map(({ a, actor }) => ({ uid: actor, actor, copy: 0, x: a.x, y: a.y - a.height / 2, width: a.width, height: a.height, rotation: a.rotation, opacity: a.opacity * seen(a), mirrored: a.flip, animation: '', cell: restingCell(a), hover: 0, bubble: null }));
}

/** Where the stage lies on a desktop of this size. */
export function placeStage(m: StageModel, w: number, h: number) {
  const sx = w / m.width, sy = h / m.height;
  if (m.fit === 'stretch') return { x: 0, y: 0, sx, sy };
  const k = m.fit === 'contain' ? Math.min(sx, sy) : m.fit === 'center' ? 1 : Math.max(sx, sy);
  return { x: (w - m.width * k) / 2, y: (h - m.height * k) / 2, sx: k, sy: k };
}

export function paintStage(ctx: Ctx, s: Scene, m: StageModel, frame: Frame | null) {
  if (!(m.width > 0 && m.height > 0)) return;
  const at = placeStage(m, s.w, s.h), whole = { x: 0, y: 0, w: m.width, h: m.height };
  ctx.save();
  ctx.imageSmoothingEnabled = !m.pixelated;
  ctx.fillStyle = fillStyle(ctx, s, m.fill, { x: 0, y: 0, w: s.w, h: s.h }) ?? paint(s, '$bg');
  ctx.fillRect(0, 0, s.w, s.h);
  ctx.translate(at.x, at.y); ctx.scale(at.sx, at.sy);
  const back = m.background ? assets.image(m.background, s.root) : null;
  if (back) drawFitted(ctx, back, whole, 'cover');
  const views = frame?.views ?? resting(m, s.data.at(s.time, {})), state = frame?.state ?? m.state;
  for (const v of views) { const a = m.actors[v.actor]; if (a) paintActor(ctx, s, a, v, state); }
  for (const p of frame?.sparks ?? []) paintSpark(ctx, s, p);
  if (m.weather) paintParticles(ctx, m.weather, { w: m.width, h: m.height, time: m.animated ? s.time : 12, audio: s.data.loudness(s.time), mouse: null, palette: s.theme.palette }, true);
  const light = lightAt(m, s);
  if (light) { ctx.fillStyle = light; ctx.fillRect(0, 0, m.width, m.height); }
  for (const v of views) if (v.bubble) paintBubble(ctx, s, v.bubble, m.height);
  ctx.restore();
}

function lightAt(m: StageModel, s: Scene): string | null {
  const minute = (t: string) => { const x = /^(\d\d?):(\d\d)$/.exec(t); return x ? Number(x[1]) * 60 + Number(x[2]) : null; };
  const all = m.light.map((l) => ({ at: minute(l.at), color: resolve(s.theme.palette, l.color) })).filter((l): l is { at: number; color: typeof l.color } => l.at !== null).sort((a, b) => a.at - b.at);
  if (!all.length) return null;
  const n = s.data.at(s.time, {}).now(), now = n.hour * 60 + n.minute, i = all.findIndex((l) => l.at > now), next = all[Math.max(0, i)], from = all.at((i < 0 ? 0 : i) - 1)!;
  const length = (next.at - from.at + 1440) % 1440, t = length ? ((now - from.at + 1440) % 1440) / length : 0;
  return css(mix(from.color, next.color, t));
}

function paintActor(ctx: Ctx, s: Scene, a: Actor, v: View, state: Record<string, unknown>) {
  if (v.opacity <= 0 || v.width <= 0 || v.height <= 0) return;
  ctx.save();
  ctx.translate(v.x, v.y);
  if (v.rotation) ctx.rotate((v.rotation * Math.PI) / 180);
  if (v.mirrored) ctx.scale(-1, 1);
  ctx.globalAlpha *= Math.min(1, v.opacity);
  if (a.hover?.glow && v.hover > 0) { ctx.shadowColor = paint(s, a.hover.glow, v.hover); ctx.shadowBlur = Math.max(12, v.width * 0.12) * s.px; }
  const box = { x: -v.width / 2, y: -v.height / 2, w: v.width, h: v.height };
  if (a.look.type === 'picture') { const img = assets.image(a.look.asset, s.root); if (img) drawFitted(ctx, img, box, 'contain'); }
  else if (a.look.type === 'sprite') paintCell(ctx, s.root, a.look, v.cell ?? 0, box);
  else if (a.look.type === 'layers') {
    const w: Widget = { ...defaultOf<Widget>('Widget'), id: a.id, width: a.width, height: a.height, layers: withState(a.look.layers, state) };
    ctx.scale(v.width / a.width, v.height / a.height);
    paintWidget(ctx, s, w, { x: -a.width / 2, y: -a.height / 2, w: a.width, h: a.height }, v.hover > 0.5, new DOMMatrix([s.px, 0, 0, s.px, 0, 0]));
  }
  ctx.restore();
}

export function paintCell(ctx: Ctx, root: string, look: { asset: string; columns: number; rows: number }, cell: number, b: { x: number; y: number; w: number; h: number }) {
  const img = assets.image(look.asset, root);
  if (!img) return;
  const { w, h } = sizeOf(img), cols = Math.max(1, look.columns), rows = Math.max(1, look.rows), cw = w / cols, ch = h / rows;
  const k = Math.min(b.w / cw, b.h / ch), n = Math.max(0, Math.min(cols * rows - 1, cell));
  // Whatever its shape, a sprite stands on the bottom of its box.
  ctx.drawImage(img, (n % cols) * cw, Math.floor(n / cols) * ch, cw, ch, b.x + (b.w - cw * k) / 2, b.y + b.h - ch * k, cw * k, ch * k);
}

const filled = new WeakMap<Layer[], { key: string; layers: Layer[] }>();
/** Puts the scene's own values into `{state.x}`. */
function withState(layers: Layer[], state: Record<string, unknown>): Layer[] {
  const text = JSON.stringify(layers);
  if (!text.includes('{state.')) return layers;
  const key = text + JSON.stringify(state), had = filled.get(layers);
  if (had?.key === key) return had.layers;
  const done = JSON.parse(text.replace(/\{state\.([\p{L}\p{N}_-]+)[^}"]*\}/gu, (_, n: string) => JSON.stringify(String(state[n] ?? '')).slice(1, -1))) as Layer[];
  filled.set(layers, { key, layers: done });
  return done;
}

function paintBubble(ctx: Ctx, s: Scene, b: { text: string; x: number; y: number; opacity: number }, height: number) {
  const size = Math.max(18, height / 42);
  ctx.save();
  ctx.globalAlpha *= b.opacity;
  ctx.font = `600 ${size}px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`;
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  const words = b.text.slice(0, 200).split(/\s+/), lines: string[] = [];
  for (const w of words) { const line = lines.at(-1); if (line !== undefined && ctx.measureText(`${line} ${w}`).width < size * 15) lines[lines.length - 1] = `${line} ${w}`; else lines.push(w); }
  const w = Math.max(...lines.map((l) => ctx.measureText(l).width)) + size * 1.5, h = lines.length * size * 1.3 + size * 0.9, top = b.y - size * 0.7 - h;
  const p = roundRect({ x: b.x - w / 2, y: top, w, h }, size * 0.75);
  p.moveTo(b.x - size * 0.45, top + h - 1); p.lineTo(b.x, b.y - size * 0.1); p.lineTo(b.x + size * 0.45, top + h - 1); p.closePath();
  ctx.fillStyle = '#fffdf8'; ctx.shadowColor = '#0000004d'; ctx.shadowBlur = size * 0.6 * s.px; ctx.shadowOffsetY = size * 0.15 * s.px;
  ctx.fill(p);
  ctx.shadowColor = 'transparent'; ctx.fillStyle = '#23211d';
  lines.forEach((l, i) => ctx.fillText(l, b.x, top + size * 1.12 + i * size * 1.3));
  ctx.restore();
}

/** The small shapes that fly out of a burst. */
function paintSpark(ctx: Ctx, s: Scene, p: Spark) {
  const r = p.size / 2;
  ctx.save();
  ctx.translate(p.x, p.y); ctx.rotate((p.turn * Math.PI) / 180);
  ctx.globalAlpha *= Math.max(0, Math.min(1, p.opacity));
  ctx.fillStyle = ctx.strokeStyle = paint(s, p.color);
  ctx.beginPath();
  switch (p.style) {
    case 'hearts': ctx.moveTo(0, r * 0.9); ctx.bezierCurveTo(-r * 1.5, -r * 0.1, -r * 0.8, -r * 1.2, 0, -r * 0.4); ctx.bezierCurveTo(r * 0.8, -r * 1.2, r * 1.5, -r * 0.1, 0, r * 0.9); break;
    case 'stars': for (let i = 0; i < 10; i++) { const a = (i / 10) * Math.PI * 2 - Math.PI / 2, d = i % 2 ? r * 0.45 : r; ctx.lineTo(Math.cos(a) * d, Math.sin(a) * d); } break;
    case 'confetti': ctx.rect(-r, -r * 0.5, r * 2, r); break;
    case 'leaves': ctx.moveTo(-r, 0); ctx.quadraticCurveTo(0, -r * 1.1, r, 0); ctx.quadraticCurveTo(0, r * 1.1, -r, 0); break;
    case 'notes': ctx.ellipse(-r * 0.3, r * 0.6, r * 0.45, r * 0.34, -0.3, 0, Math.PI * 2); ctx.rect(r * 0.02, -r, r * 0.18, r * 1.6); ctx.rect(r * 0.02, -r, r * 0.7, r * 0.3); break;
    default: ctx.arc(0, 0, r, 0, Math.PI * 2);
  }
  ctx.fill();
  ctx.restore();
}

