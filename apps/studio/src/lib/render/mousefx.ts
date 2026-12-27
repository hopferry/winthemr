import type { ClickEffect, Trail } from '$lib/model';
import { css, fromHsv, mix, resolve, type Rgba } from './color';
import { hash } from './rand';
import type { Ctx, Scene } from './scene';

interface Point { x: number; y: number; t: number; id: number }
const TAU = Math.PI * 2;
const HEART = typeof Path2D === 'undefined' ? null : new Path2D('M0 .9C-1.3 0-1-.9-.45-.9-.15-.9 0-.65 0-.5 0-.65.15-.9.45-.9 1-.9 1.3 0 0 .9Z');

/** Pointer trails and click bursts. Remembers just enough of the past. */
export class MouseFx {
  private points: Point[] = [];
  private clicks: Point[] = [];
  private next = 0;

  move(x: number, y: number, t: number) {
    const last = this.points.at(-1);
    if (last && Math.hypot(last.x - x, last.y - y) < 2) return;
    this.points.push({ x, y, t, id: this.next++ });
    if (this.points.length > 400) this.points.splice(0, 100);
  }
  click(x: number, y: number, t: number) { this.clicks.push({ x, y, t, id: this.next++ }); }
  clear() { this.points = []; this.clicks = []; }
  /** False when nothing is left to draw. */
  get busy() { return this.points.length > 0 || this.clicks.length > 0; }

  paint(ctx: Ctx, s: Scene, trail: Trail | null, click: ClickEffect | null) {
    const life = trail ? Math.max(0.1, trail.length) * (['line', 'comet', 'rainbow'].includes(trail.style) ? 1 : 2) : 0;
    this.points = this.points.filter((p) => s.time - p.t < life);
    this.clicks = this.clicks.filter((c) => s.time - c.t < 0.9);
    ctx.save();
    if (trail) this.trail(ctx, s, trail, life);
    if (click) for (const c of this.clicks) burst(ctx, s, click, c);
    ctx.restore();
  }

  private trail(ctx: Ctx, s: Scene, tr: Trail, life: number) {
    const colors = ramp(s, tr.colors);
    const age = (p: Point) => Math.min(1, (s.time - p.t) / life);
    if (['line', 'comet', 'rainbow'].includes(tr.style)) {
      ctx.lineCap = 'round';
      const n = this.points.length;
      for (let i = 1; i < n; i++) {
        const a = this.points[i - 1], b = this.points[i], k = 1 - age(b);
        const c = tr.style === 'rainbow' ? fromHsv({ h: (i * 7 + s.time * 200) % 360, s: 0.85, v: 1 }) : colors(1 - i / n);
        ctx.strokeStyle = css(c, tr.style === 'line' ? 0.9 * k : k * k); ctx.lineWidth = tr.size * (tr.style === 'comet' ? k : 0.7);
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
      }
      return;
    }
    for (const p of this.points) {
      if (p.id % 2) continue;
      const k = 1 - age(p), c = colors(hash(p.id, 5)), dx = (hash(p.id, 1) - 0.5) * 26 * (1 - k), fall = (1 - k) ** 2, size = tr.size * (0.5 + hash(p.id, 2) * 0.8);
      ctx.fillStyle = css(c, k); ctx.strokeStyle = css(c, k);
      switch (tr.style) {
        case 'sparkle': star(ctx, p.x + dx, p.y + fall * 24 - 6 * (1 - k), size * 1.5 * k, p.id + (1 - k) * 2); break;
        case 'bubbles': ctx.lineWidth = 1.3; ctx.beginPath(); ctx.arc(p.x + dx, p.y - (1 - k) * 46, size * (1.5 - k * 0.6), 0, TAU); ctx.stroke(); break;
        case 'snow': ctx.beginPath(); ctx.arc(p.x + dx, p.y + (1 - k) * 44, size * 0.55, 0, TAU); ctx.fill(); break;
        case 'hearts': shapeAt(ctx, HEART, p.x + dx, p.y - (1 - k) * 34, size * (0.5 + k * 0.6), (hash(p.id, 3) - 0.5) * 0.8); break;
        default: ctx.beginPath(); ctx.arc(p.x, p.y, (tr.size / 2) * k, 0, TAU); ctx.fill();
      }
    }
  }
}

function ramp(s: Scene, list: string[]) {
  const c = (list.length ? list : ['$accent']).map((x) => resolve(s.theme.palette, x));
  return (t: number): Rgba => {
    const at = Math.max(0, Math.min(1, t)) * (c.length - 1), i = Math.floor(at);
    return mix(c[i], c[Math.min(i + 1, c.length - 1)], at - i);
  };
}
function star(ctx: Ctx, x: number, y: number, r: number, turn: number) {
  if (r <= 0) return;
  ctx.beginPath();
  for (let i = 0; i < 8; i++) { const a = turn + (i / 8) * TAU, q = i % 2 ? r * 0.36 : r; ctx.lineTo(x + Math.cos(a) * q, y + Math.sin(a) * q); }
  ctx.fill();
}
function shapeAt(ctx: Ctx, p: Path2D | null, x: number, y: number, size: number, turn: number) {
  if (!p) return;
  ctx.save(); ctx.translate(x, y); ctx.rotate(turn); ctx.scale(size, size); ctx.fill(p); ctx.restore();
}

function burst(ctx: Ctx, s: Scene, e: ClickEffect, c: Point) {
  const span = e.style === 'confetti' ? 0.9 : 0.55, t = (s.time - c.t) / span;
  if (t > 1) return;
  const out = 1 - (1 - t) ** 3, colors = ramp(s, e.colors), fade = 1 - t;
  ctx.lineCap = 'round';
  if (e.style === 'ripple' || e.style === 'ring') {
    ctx.beginPath(); ctx.arc(c.x, c.y, (e.size / 2) * out, 0, TAU);
    if (e.style === 'ripple') { ctx.fillStyle = css(colors(0), fade * 0.35); ctx.fill(); }
    ctx.strokeStyle = css(colors(0), fade); ctx.lineWidth = e.style === 'ring' ? 5 * fade + 0.5 : 2; ctx.stroke();
    return;
  }
  const n = e.style === 'confetti' ? 22 : e.style === 'burst' ? 12 : 8;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * TAU + hash(c.id, i) * 0.5, far = (e.size / 2) * (0.6 + hash(c.id, i + 50) * 0.8), color = css(colors(i / Math.max(1, n - 1)), fade);
    const x = c.x + Math.cos(a) * far * out, y = c.y + Math.sin(a) * far * out;
    ctx.fillStyle = color; ctx.strokeStyle = color;
    if (e.style === 'spark') { ctx.lineWidth = 2.4 * fade + 0.4; ctx.beginPath(); ctx.moveTo(c.x + Math.cos(a) * far * out * 0.55, c.y + Math.sin(a) * far * out * 0.55); ctx.lineTo(x, y); ctx.stroke(); } else if (e.style === 'confetti') {
      ctx.save(); ctx.translate(x, y + t * t * 60); ctx.rotate(t * 9 + i); ctx.fillRect(-3.5, -2, 7, 4); ctx.restore();
    } else { ctx.beginPath(); ctx.arc(x, y, (e.size / 11) * fade, 0, TAU); ctx.fill(); }
  }
}
