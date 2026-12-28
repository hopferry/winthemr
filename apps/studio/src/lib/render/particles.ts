// Particle wallpapers. Positions are a pure function of time, so any preview
// can start, stop or jump without simulating what came before.
import type { Color, Particles } from '$lib/model';
import { css, mix, resolve, type Rgba } from './color';
import { hash, noise } from './rand';

type Ctx = CanvasRenderingContext2D;
export interface ParticleView { w: number; h: number; time: number; audio: number; mouse: { x: number; y: number } | null; palette: Record<string, Color> }

const wrap = (v: number, max: number) => ((v % max) + max) % max;
const KATA = 'アイウエオカキクケコサシスセソタチツテトナニヌネノ0123456789';

/** `over`: only the particles, to lie on top of something else. */
export function paintParticles(ctx: Ctx, p: Particles, v: ParticleView, over = false) {
  const { w, h } = v;
  if (!over) {
    const back = (p.background.length ? p.background : ['$bg']).map((c) => resolve(v.palette, c));
    const g = ctx.createLinearGradient(0, 0, w * 0.3, h);
    back.forEach((c, i) => g.addColorStop(back.length > 1 ? i / (back.length - 1) : 0, css(c)));
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  }

  const colors = (p.colors.length ? p.colors : ['$accent']).map((c) => resolve(v.palette, c));
  const pick = (i: number): Rgba => {
    if (colors.length === 1) return colors[0];
    const at = hash(i, 91) * (colors.length - 1), n = Math.floor(at);
    return mix(colors[n], colors[Math.min(n + 1, colors.length - 1)], at - n);
  };
  const t = v.time * p.speed;
  const boost = 1 + p.audio * v.audio * 1.5;
  const count = Math.min(600, p.count);
  const push = (x: number, y: number): [number, number] => {
    if (!v.mouse || (p.mouse !== 'repel' && p.mouse !== 'attract')) return [x, y];
    const dx = x - v.mouse.x, dy = y - v.mouse.y, d = Math.hypot(dx, dy) || 1, reach = 170;
    if (d > reach) return [x, y];
    const k = ((1 - d / reach) ** 2) * 80 * (p.mouse === 'repel' ? 1 : -Math.min(1, d / 80));
    return [x + (dx / d) * k, y + (dy / d) * k];
  };

  ctx.save();
  const each = (draw: (i: number, x: number, y: number, size: number, c: Rgba) => void, at: (i: number) => [number, number]) => {
    for (let i = 0; i < count; i++) {
      const [x, y] = push(...at(i));
      draw(i, x, y, p.size * (0.5 + hash(i, 3)) * boost, pick(i));
    }
  };
  const disc = (x: number, y: number, r: number) => { ctx.beginPath(); ctx.arc(x, y, Math.max(0.2, r), 0, Math.PI * 2); ctx.fill(); };
  const drift = (i: number, vx = 14, vy = 14): [number, number] => [
    wrap(hash(i, 1) * w + t * vx * (hash(i, 4) - 0.5) * 2 + noise(t * 0.2, i) * 20, w),
    wrap(hash(i, 2) * h + t * vy * (hash(i, 5) - 0.5) * 2 + noise(t * 0.2, i + 999) * 20, h),
  ];
  const fall = (i: number, speed: number, sway: number): [number, number] => {
    const k = 0.5 + hash(i, 6);
    return [wrap(hash(i, 1) * w + Math.sin(t * 0.6 + i) * sway, w), wrap(hash(i, 2) * (h + 60) + t * speed * k, h + 60) - 30];
  };

  switch (p.style) {
    case 'network': {
      const pts: [number, number, Rgba][] = [];
      each((_, x, y, s, c) => { pts.push([x, y, c]); ctx.fillStyle = css(c, 0.9); disc(x, y, s * 0.6); }, (i) => drift(i, 22, 22));
      const reach = Math.min(170, Math.sqrt((w * h) / Math.max(1, count)) * 1.35);
      ctx.lineWidth = Math.max(0.6, p.size * 0.28);
      const link = (ax: number, ay: number, bx: number, by: number, c: Rgba, r: number) => {
        const d = Math.hypot(ax - bx, ay - by);
        if (d > r) return;
        ctx.strokeStyle = css(c, (1 - d / r) * 0.55);
        ctx.beginPath(); ctx.moveTo(ax, ay); ctx.lineTo(bx, by); ctx.stroke();
      };
      const near = pts.slice(0, 260);
      near.forEach((a, i) => { for (let j = i + 1; j < near.length; j++) link(a[0], a[1], near[j][0], near[j][1], a[2], reach); });
      if (v.mouse && p.mouse === 'link') near.forEach((a) => link(a[0], a[1], v.mouse!.x, v.mouse!.y, a[2], 220));
      break;
    }
    case 'snow':
      each((i, x, y, s, c) => { ctx.fillStyle = css(c, 0.35 + hash(i, 7) * 0.6); disc(x, y, s * 0.7); }, (i) => fall(i, 38, 26));
      break;
    case 'rain':
      ctx.lineCap = 'round';
      each((i, x, y, s, c) => {
        const len = 12 + s * 5;
        ctx.strokeStyle = css(c, 0.2 + hash(i, 7) * 0.5); ctx.lineWidth = Math.max(0.6, s * 0.35);
        ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x - len * 0.14, y + len); ctx.stroke();
      }, (i) => fall(i, 620, 0));
      break;
    case 'fireflies':
      ctx.globalCompositeOperation = 'lighter';
      each((i, x, y, s, c) => {
        const glow = Math.max(0, Math.sin(t * (0.6 + hash(i, 8)) + i)) ** 2;
        const r = s * 5, grad = ctx.createRadialGradient(x, y, 0, x, y, r);
        grad.addColorStop(0, css(c, glow)); grad.addColorStop(0.25, css(c, glow * 0.45)); grad.addColorStop(1, css(c, 0));
        ctx.fillStyle = grad; ctx.fillRect(x - r, y - r, r * 2, r * 2);
      }, (i) => drift(i, 26, 16));
      break;
    case 'bubbles':
      each((_, x, y, s, c) => {
        const r = s * 2.6;
        ctx.fillStyle = css(c, 0.1); disc(x, h - y, r);
        ctx.strokeStyle = css(c, 0.6); ctx.lineWidth = 1.2; ctx.beginPath(); ctx.arc(x, h - y, r, 0, Math.PI * 2); ctx.stroke();
        ctx.beginPath(); ctx.arc(x, h - y, r * 0.68, Math.PI * 1.1, Math.PI * 1.45); ctx.stroke();
      }, (i) => fall(i, 34, 18));
      break;
    case 'stars':
      each((i, x, y, s, c) => {
        ctx.fillStyle = css(c, 0.25 + 0.75 * Math.abs(Math.sin(t * (0.3 + hash(i, 8) * 1.2) + i * 2)));
        disc(x, y, s * 0.42);
      }, (i) => [wrap(hash(i, 1) * w + t * 2.5 * (0.3 + hash(i, 3)), w), hash(i, 2) * h]);
      break;
    case 'leaves':
      each((i, x, y, s, c) => {
        const r = s * 2.6;
        ctx.save(); ctx.translate(x, y); ctx.rotate(t * (hash(i, 8) - 0.5) * 2 + i); ctx.scale(1, 0.35 + 0.65 * Math.abs(Math.sin(t * 0.9 + i)));
        ctx.fillStyle = css(c, 0.9); ctx.beginPath(); ctx.moveTo(-r, 0); ctx.quadraticCurveTo(0, -r, r, 0); ctx.quadraticCurveTo(0, r, -r, 0); ctx.fill();
        ctx.restore();
      }, (i) => fall(i, 46, 70));
      break;
    case 'matrix': {
      const cell = Math.max(10, p.size * 5), cols = Math.ceil(w / cell);
      ctx.font = `600 ${cell * 0.9}px "Cascadia Mono", "Noto Sans Mono", monospace`;
      ctx.textAlign = 'center';
      const lanes = Math.min(cols, Math.max(8, count));
      for (let n = 0; n < lanes; n++) {
        const col = lanes < cols ? Math.floor(hash(n, 1) * cols) : n;
        const len = 8 + Math.floor(hash(n, 2) * 16), rows = Math.ceil(h / cell) + len;
        const head = Math.floor(wrap(hash(n, 3) * rows + t * (6 + hash(n, 4) * 10), rows));
        for (let k = 0; k < len; k++) {
          const y = (head - k) * cell;
          if (y < 0 || y > h + cell) continue;
          ctx.fillStyle = k === 0 ? css(mix(pick(n), { r: 255, g: 255, b: 255, a: 1 }, 0.6)) : css(pick(n), (1 - k / len) * 0.85);
          ctx.fillText(KATA[Math.floor(hash(n * 57 + head - k, Math.floor(t * 0.7 + k * 0.1)) * KATA.length)], (col + 0.5) * cell, y);
        }
      }
      break;
    }
    default:
      each((i, x, y, s, c) => { ctx.fillStyle = css(c, 0.4 + hash(i, 7) * 0.55); disc(x, y, s); }, (i) => drift(i));
  }
  ctx.restore();
}
