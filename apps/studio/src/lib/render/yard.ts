// A pretend desktop full of pretend windows, that open, close and line up as
// the engine would do it with real ones.
import type { Arrange, Theme, WindowMove } from '$lib/model';
import { ease, places } from './arrange';
import { inkOn, mix, resolve, toHex, css, type Rgba } from './color';
import { moves, roomFor, type Effect } from './moves';
import { roundRect, type Box } from './scene';

type Ctx = CanvasRenderingContext2D;
export const KINDS = ['Notes', 'Music', 'Browser', 'Photos', 'Terminal', 'Files'] as const;
type Kind = (typeof KINDS)[number];
interface Film { how: WindowMove; effect: Effect; start: number; leaving: 'close' | 'minimise' | null; seed: number }
interface Win { id: number; kind: Kind; at: Box; from: Box; since: number; home: Box; small: boolean; film: Film | null; picture: HTMLCanvasElement | null; key: string }

/** How dark and which colours the windows of apps have in this theme. */
function look(t: Theme, active: boolean) {
  const dark = t.windows.darkApps ?? true, accent = { ...resolve(t.palette, '$accent'), a: 1 }, body: Rgba = dark ? { r: 32, g: 33, b: 37, a: 1 } : { r: 252, g: 252, b: 250, a: 1 };
  const title = t.windows.titleBarColor ? { ...resolve(t.palette, t.windows.titleBarColor), a: 1 } : mix(body, dark ? { r: 255, g: 255, b: 255, a: 1 } : { r: 0, g: 0, b: 0, a: 1 }, 0.06);
  const text = t.windows.titleTextColor ? css(resolve(t.palette, t.windows.titleTextColor)) : inkOn(title);
  const border = active ? t.windows.borderColor : t.windows.inactiveBorderColor ?? t.windows.borderColor;
  return { dark, accent, accent2: { ...resolve(t.palette, '$accent2'), a: 1 }, body, title, text, ink: inkOn(body), border: border ? css(resolve(t.palette, border)) : dark ? '#ffffff2e' : '#0000002e' };
}

/** One app window, drawn once and then only moved and bent. */
function paintApp(g: Ctx, w: number, h: number, kind: Kind, t: Theme) {
  const l = look(t, true), bar = 34, soft = (a: number) => { const c = l.ink === '#FFFFFF' ? 255 : 16; return `rgba(${c},${c},${c},${a})`; };
  g.fillStyle = css(l.body); g.fillRect(0, 0, w, h);
  g.fillStyle = css(l.title); g.fillRect(0, 0, w, bar);
  g.fillStyle = css(l.accent); g.beginPath(); g.roundRect(12, 10, 14, 14, 4); g.fill();
  g.fillStyle = l.text; g.font = '600 13px "Segoe UI Variable Text", "Segoe UI", sans-serif'; g.textBaseline = 'middle'; g.fillText(kind, 36, bar / 2 + 1);
  g.strokeStyle = l.text; g.lineWidth = 1.2;
  const x = w - 24, y = bar / 2;
  g.beginPath(); g.moveTo(x - 5, y - 5); g.lineTo(x + 5, y + 5); g.moveTo(x + 5, y - 5); g.lineTo(x - 5, y + 5); g.moveTo(x - 79, y); g.lineTo(x - 69, y); g.stroke(); g.strokeRect(x - 42, y - 5, 10, 10);
  g.save(); g.beginPath(); g.rect(0, bar, w, h - bar); g.clip(); g.translate(0, bar);
  const H = h - bar, line = (x: number, y: number, w: number, a = 0.22, tall = 8) => { g.fillStyle = soft(a); g.beginPath(); g.roundRect(x, y, Math.max(4, w), tall, tall / 2); g.fill(); };
  if (kind === 'Notes') { line(24, 26, w * 0.4, 0.7, 14); for (let i = 0, y = 62; y < H - 20; i++, y += 22) if (i % 7 !== 4) line(24, y, (w - 48) * [0.92, 0.8, 0.96, 0.5, 0, 0.88, 0.7][i % 7]); }
  else if (kind === 'Music') {
    const s = Math.min(w * 0.5, H * 0.5), a = g.createLinearGradient(0, 0, s, s); a.addColorStop(0, css(l.accent)); a.addColorStop(1, css(l.accent2));
    g.save(); g.translate((w - s) / 2, H * 0.1); g.fillStyle = a; g.beginPath(); g.roundRect(0, 0, s, s, 14); g.fill(); g.fillStyle = css(l.body); g.beginPath(); g.arc(s / 2, s / 2, s * 0.13, 0, 7); g.fill(); g.restore();
    line(w * 0.3, H * 0.68, w * 0.4, 0.6, 11); line(w * 0.38, H * 0.75, w * 0.24); line(w * 0.12, H * 0.87, w * 0.76, 0.16, 6); g.fillStyle = css(l.accent); g.beginPath(); g.roundRect(w * 0.12, H * 0.87, w * 0.3, 6, 3); g.fill();
  } else if (kind === 'Browser') {
    line(16, 12, w - 32, 0.1, 22); g.fillStyle = css(mix(l.accent, l.body, 0.15)); g.fillRect(0, 46, w, H * 0.34); g.fillStyle = inkOn(l.accent); g.globalAlpha = 0.9; g.beginPath(); g.roundRect(28, 46 + H * 0.1, w * 0.42, 16, 8); g.fill(); g.globalAlpha = 0.5; g.beginPath(); g.roundRect(28, 46 + H * 0.1 + 28, w * 0.3, 8, 4); g.fill(); g.globalAlpha = 1;
    for (let i = 0; i < 3; i++) { const cw = (w - 28 * 2 - 24) / 3, x = 28 + i * (cw + 12), y = 46 + H * 0.34 + 20; line(x, y, cw, 0.1, Math.min(70, H * 0.2)); line(x, y + Math.min(70, H * 0.2) + 12, cw * 0.8); line(x, y + Math.min(70, H * 0.2) + 28, cw * 0.5); }
  } else if (kind === 'Photos') {
    const n = Math.max(2, Math.round(w / 150)), s = (w - 12 * (n + 1)) / n;
    for (let i = 0; 12 + Math.floor(i / n) * (s + 12) < H; i++) { const x = 12 + (i % n) * (s + 12), y = 12 + Math.floor(i / n) * (s + 12), k = ((i * 37) % 10) / 10, a = g.createLinearGradient(x, y, x, y + s); a.addColorStop(0, css(mix(l.accent, l.accent2, k))); a.addColorStop(1, css(mix(l.accent2, l.body, 0.2 + k * 0.5))); g.fillStyle = a; g.beginPath(); g.roundRect(x, y, s, s, 8); g.fill(); }
  } else if (kind === 'Terminal') {
    g.fillStyle = t.terminal ? css(resolve(t.palette, t.terminal.background)) : '#0d0f12'; g.fillRect(0, 0, w, H);
    g.font = '13px "Cascadia Mono", Consolas, monospace';
    ['~ $ make tea', 'boiling water ... ok', 'finding the good mug ... ok', 'warning: no biscuits', '~ $ sudo make tea --with-biscuits', 'done'].forEach((text, i) => { g.fillStyle = text.startsWith('~') ? css(l.accent) : text.startsWith('warn') ? '#f5b83d' : '#d9dcd6'; g.fillText(text, 16, 22 + i * 22); });
  } else for (let i = 0; 16 + i * 32 < H - 12; i++) { g.fillStyle = css(i % 3 ? l.accent : l.accent2); g.beginPath(); g.roundRect(18, 16 + i * 32, 20, 16, 4); g.fill(); line(50, 20 + i * 32, w * [0.34, 0.5, 0.26, 0.42][i % 4], 0.4); line(w * 0.78, 20 + i * 32, w * 0.14, 0.16); }
  g.restore();
}

const close = (a: Box, b: Box) => Math.abs(a.x - b.x) + Math.abs(a.y - b.y) + Math.abs(a.w - b.w) + Math.abs(a.h - b.h) < 0.5;

export class Yard {
  /** Back to front. */
  windows: Win[] = [];
  /** The order they stand in. */
  private row: number[] = [];
  private count = 0;
  theme!: Theme;
  effects: Effect[] = [];
  screen: Box = { x: 0, y: 0, w: 1600, h: 900 };
  floor = 48;
  px = 1;
  calm = false;
  pointer: { x: number; y: number } | null = null;

  get arrange(): Arrange { return this.theme.arrange; }
  get target() { return { x: this.screen.w / 2, y: this.screen.h - Math.max(8, this.floor) / 2 }; }
  get shown() { return this.windows.filter((w) => !w.small && !w.film?.leaving); }
  get front(): Win | undefined { return this.shown.at(-1); }
  get minimised() { return this.windows.filter((w) => w.small && !w.film); }

  private film(how: WindowMove, leaving: Film['leaving'], now: number): Film | null {
    const effect = this.effects.find((e) => e.id === (how.effect === 'windows' ? 'pop' : how.effect));
    if (!effect || this.calm) return null;
    // Windows' own way is close to a quick, small pop.
    return { how: how.effect === 'windows' ? { effect: 'pop', seconds: 0.2, strength: 0.1, curve: 'smooth', from: 'auto' } : { ...how }, effect, start: now, leaving, seed: (this.count * 7.3) % 97 };
  }

  open(now: number, kind: Kind = KINDS[this.count % KINDS.length]) {
    const i = this.count++, w = this.screen.w * 0.42, h = this.screen.h * 0.52;
    const home = { x: this.screen.w * (0.07 + ((i * 0.17) % 0.48)), y: this.screen.h * (0.08 + ((i * 0.11) % 0.27)), w, h };
    const win: Win = { id: i, kind, at: home, from: home, since: -9, home, small: false, film: this.film(this.arrange.open, null, now), picture: null, key: '' };
    this.windows.push(win);
    if (this.arrange.newWindows === 'first') this.row.unshift(i); else this.row.push(i);
    this.settle(now, i);
  }
  close(now: number, win = this.front) { if (win) { win.film = this.film(this.arrange.close, 'close', now); if (!win.film) this.drop(win); this.settle(now); } }
  minimise(now: number, win = this.front) { if (win) { win.small = true; win.film = this.film(this.arrange.minimise, 'minimise', now); this.settle(now); } }
  restore(now: number, win = this.minimised.at(-1)) { if (win) { win.small = false; win.film = this.film(this.arrange.restore, null, now); this.raise(win); this.settle(now, win.id); } }
  raise(win: Win) { this.windows = [...this.windows.filter((w) => w !== win), win]; }
  makeMain(now: number, win = this.front) { const i = win ? this.row.indexOf(win.id) : -1; if (i > 0) { [this.row[0], this.row[i]] = [this.row[i], this.row[0]]; this.settle(now); } }
  private drop(win: Win) { if (win.picture) moves().forget(win.picture); this.windows = this.windows.filter((w) => w !== win); this.row = this.row.filter((id) => id !== win.id); }

  /** Sends every window to its place; `fresh` is there at once. */
  settle(now: number, fresh = -1) {
    const row = this.row.map((id) => this.shown.find((w) => w.id === id)).filter((w) => w !== undefined);
    const all = places(this.arrange, { ...this.screen, h: this.screen.h - this.floor }, row.length);
    row.forEach((w, i) => {
      const to = all[i] ?? w.home;
      if (close(to, w.at)) return;
      w.from = this.where(w, now); w.at = to;
      w.since = w.id === fresh || this.calm || this.arrange.travel === 'snap' ? -9 : now;
    });
  }
  private where(w: Win, now: number): Box {
    const part = (now - w.since) / Math.max(0.05, this.arrange.travelSeconds);
    if (part >= 1) return w.at;
    const k = ease(this.arrange.travel, part);
    // As with real windows: the size changes at once, the place takes its time.
    return { ...w.at, x: w.from.x + (w.at.x - w.from.x) * k, y: w.from.y + (w.at.y - w.from.y) * k };
  }
  at(x: number, y: number) { return this.shown.findLast((w) => x >= w.at.x && y >= w.at.y && x < w.at.x + w.at.w && y < w.at.y + w.at.h); }

  private picture(w: Win, box: Box) {
    const t = this.theme, key = JSON.stringify([w.kind, Math.round(box.w), Math.round(box.h), this.px, t.palette, t.windows, t.terminal]);
    if (w.picture && w.key === key) return w.picture;
    if (w.picture) moves().forget(w.picture);
    const c = document.createElement('canvas'), g = c.getContext('2d')!;
    c.width = Math.max(1, Math.round(box.w * this.px)); c.height = Math.max(1, Math.round(box.h * this.px));
    g.scale(this.px, this.px); paintApp(g, box.w, box.h, w.kind, t);
    w.key = key;
    return (w.picture = c);
  }

  /** Draws this moment. True while something still moves. */
  paint(g: Ctx, now: number): boolean {
    let busy = false;
    const t = this.theme, radius = t.windows.corners === 'square' ? 0 : t.windows.corners === 'roundSmall' ? 4 : 8, front = this.front;
    for (const w of [...this.windows]) {
      const box = this.where(w, now), f = w.film;
      if (f) {
        const part = (now - f.start) / Math.max(0.05, f.how.seconds);
        if (part >= 1) { w.film = null; if (f.leaving === 'close') { this.drop(w); continue; } } else {
          busy = true;
          const room = roomFor(f.effect, box, this.screen, this.target, this.px);
          moves().draw(g, f.effect, this.picture(w, box), { t: ease(f.how.curve, f.leaving ? 1 - part : part), how: f.how, frame: box, room, target: this.target, pointer: this.pointer, radius, seed: f.seed, accent: resolve(t.palette, '$accent'), accent2: resolve(t.palette, '$accent2'), px: this.px });
          continue;
        }
      }
      if (w.small) continue;
      if (now - w.since < this.arrange.travelSeconds) busy = true;
      const path = roundRect(box, radius), active = w === front;
      g.save();
      g.globalAlpha = active || t.windows.inactiveOpacity === null ? 1 : t.windows.inactiveOpacity / 100;
      g.shadowColor = `rgba(0,0,0,${active ? 0.42 : 0.24})`; g.shadowBlur = (active ? 30 : 16) * this.px; g.shadowOffsetY = 7 * this.px; g.fillStyle = '#000'; g.fill(path);
      g.shadowColor = 'transparent'; g.save(); g.clip(path); g.drawImage(this.picture(w, box), box.x, box.y, box.w, box.h); g.restore();
      g.strokeStyle = look(t, active).border; g.lineWidth = active && t.windows.borderColor ? 2 : 1; g.stroke(path);
      g.restore();
    }
    return busy;
  }
  destroy() { for (const w of this.windows) if (w.picture) moves().forget(w.picture); this.windows = []; }
}

/** One moment of an effect on a small sample window, for the buttons. */
export function paintSample(g: Ctx, w: number, h: number, px: number, effect: Effect, how: WindowMove, t: number, theme: Theme) {
  const frame = { x: w * 0.2, y: h * 0.18, w: w * 0.6, h: h * 0.56 }, key = JSON.stringify([w, h, px, theme.palette, theme.windows.darkApps]);
  if (sample?.key !== key) {
    if (sample) moves().forget(sample.canvas);
    const canvas = document.createElement('canvas'), c = canvas.getContext('2d')!, a = resolve(theme.palette, '$accent'), b = resolve(theme.palette, '$accent2');
    canvas.width = Math.round(frame.w * px * 2); canvas.height = Math.round(frame.h * px * 2); c.scale(px * 2, px * 2);
    c.fillStyle = css({ ...mix(a, { r: 255, g: 255, b: 255, a: 1 }, 0.1), a: 1 }); c.fillRect(0, 0, frame.w, frame.h);
    c.fillStyle = '#14171a'; c.fillRect(0, 0, frame.w, frame.h * 0.2); c.fillStyle = toHex({ ...b, a: 1 }); c.beginPath(); c.arc(frame.w * 0.3, frame.h * 0.62, frame.h * 0.17, 0, 7); c.fill(); c.fillStyle = '#ffffffcc'; c.fillRect(frame.w * 0.52, frame.h * 0.48, frame.w * 0.34, 3); c.fillRect(frame.w * 0.52, frame.h * 0.66, frame.w * 0.24, 3);
    sample = { key, canvas };
  }
  return moves().draw(g, effect, sample.canvas, { t, how, frame, room: { x: 0, y: 0, w, h }, target: { x: w / 2, y: h * 0.97 }, radius: 3, seed: 5, accent: resolve(theme.palette, '$accent'), accent2: resolve(theme.palette, '$accent2'), px });
}
let sample: { key: string; canvas: HTMLCanvasElement } | null = null;
