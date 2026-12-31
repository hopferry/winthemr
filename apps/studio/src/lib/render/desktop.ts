// One live picture of a desktop on one canvas. Redraws only when something
// changed or moves; everything on screen shares a single animation frame.
import { slotFor, wallpaperFor, type Scene as Living, type Theme, type Wallpaper, type Widget } from '$lib/model';
import { Player, ready } from '$lib/scene/runner';
import type { DataSource } from './data';
import { assets } from './images';
import { MouseFx } from './mousefx';
import { place } from './place';
import { placeStage } from './stage';
import { Backdrop, paintWallpaper, wallpaperMoves, type Box, type Ctx, type Scene } from './scene';
import { paintDesktopIcons, paintDock, paintStart, paintTaskbar } from './shell';
import { paintWidget, widgetMoves } from './widget';

export interface Show { widgets: boolean; taskbar: boolean; start: boolean; dock: boolean; icons: boolean; mouse: boolean; wallpaper: boolean }
export const SHOW_ALL: Show = { widgets: true, taskbar: true, start: false, dock: true, icons: false, mouse: true, wallpaper: true };

const STILL_AT = 12.4; // A moment where every wallpaper has something to see.

export class DesktopPainter {
  theme: Theme | null = null;
  root = '';
  w = 1920;
  h = 1080;
  monitor = 0;
  show: Show = { ...SHOW_ALL };
  maxFps = 30;
  shaderWidth = 960;
  mouse: { x: number; y: number } | null = null;
  hovered: string | null = null;
  readonly fx = new MouseFx();

  private ctx: Ctx;
  private wall = document.createElement('canvas');
  private backdrop = new Backdrop();
  private dirty = true;
  private wallDirty = true;
  private last = -1;
  private lastGlass = -1;
  private started = performance.now() / 1000 - STILL_AT;
  private off: () => void;
  onpaint: (() => void) | null = null;

  constructor(readonly canvas: HTMLCanvasElement, private data: DataSource) {
    this.ctx = canvas.getContext('2d', { alpha: false })!;
    this.off = assets.onReady(() => this.changed(true));
    loop.add(this);
  }
  private running = true;
  /** Paused pictures still update once when something changes. */
  get playing() { return this.running; }
  set playing(on: boolean) {
    // Carry on from the moment the still picture shows.
    if (on && !this.running) this.started = performance.now() / 1000 - STILL_AT;
    this.running = on;
  }
  destroy() { loop.delete(this); this.off(); }

  changed(wallpaper = false) { this.dirty = true; if (wallpaper) this.wallDirty = true; loop.wake(); }
  resize(width: number, height: number) {
    const w = Math.max(1, Math.round(width)), h = Math.max(1, Math.round(height));
    if (this.canvas.width === w && this.canvas.height === h) return;
    this.canvas.width = this.wall.width = w; this.canvas.height = this.wall.height = h;
    this.changed(true);
  }

  time(now = performance.now() / 1000) { return this.playing ? now - this.started : STILL_AT; }

  private scene(time: number): Scene {
    return { theme: this.theme!, root: this.root, w: this.w, h: this.h, px: this.canvas.width / this.w, time, data: this.data, mouse: this.mouse, backdrop: this.backdrop, shaderWidth: Math.round(this.shaderWidth * loop.quality), still: !this.playing, frame: this.player?.frame ?? null };
  }

  /** A living wallpaper in this preview. Starts over when the scene changes. */
  private player: Player | null = null;
  private played = '';
  private stage(w: Wallpaper, now: number) {
    if (w.type !== 'scene' || !this.running) { this.player = null; this.played = ''; return; }
    if (!ready()) return;
    if (this.player && !this.wallDirty) { this.step(w, now); return; }
    const key = JSON.stringify(w);
    if (key !== this.played) {
      this.played = key;
      try { this.player = new Player(JSON.parse(key) as typeof w, this.root, this.data); } catch (e) { console.warn('Scene did not start', e); this.player = null; }
    }
    this.step(w, now);
  }
  private step(w: Living, now: number) {
    const at = placeStage(w, this.w, this.h);
    this.player?.advance(Math.max(0, Math.min(0.25, now - this.last)), this.time(now), this.mouse && [(this.mouse.x - at.x) / at.sx, (this.mouse.y - at.y) / at.sy]);
    this.player?.take();
  }

  /** Called every animation frame; returns true while it wants more. */
  tick(now: number): boolean {
    if (!this.theme) return false;
    const wp = wallpaperFor(this.theme, this.monitor);
    const wallMoves = this.show.wallpaper && wallpaperMoves(wp), fxMoves = this.show.mouse && this.fx.busy;
    const moves = this.playing && (wallMoves || (this.show.widgets && this.theme.widgets.some(widgetMoves)));
    const second = Math.floor(now) !== Math.floor(this.last);
    const due = this.dirty || fxMoves || (moves && now - this.last >= 0.94 / Math.min(this.maxFps, loop.fps())) || (this.playing && second);
    if (due) { this.paint(now, wallMoves); this.last = now; }
    return moves || this.playing || fxMoves;
  }

  private paint(now: number, wallMoves: boolean) {
    if (this.show.wallpaper) this.stage(wallpaperFor(this.theme!, this.monitor), now);
    const time = this.time(now), s = this.scene(time);
    const wctx = this.wall.getContext('2d', { alpha: false })!;
    if (this.wallDirty || (this.playing && wallMoves)) {
      wctx.setTransform(s.px, 0, 0, s.px, 0, 0);
      if (this.show.wallpaper) {
        const slot = slotFor(s.theme, this.monitor);
        paintWallpaper(wctx, s, slot.source);
        if (slot.dim > 0) { wctx.setTransform(s.px, 0, 0, s.px, 0, 0); wctx.fillStyle = `rgba(0, 0, 0, ${Math.min(1, slot.dim)})`; wctx.fillRect(0, 0, s.w, s.h); }
      } else { wctx.fillStyle = '#1b1c1f'; wctx.fillRect(0, 0, s.w, s.h); }
      // Blurring is the dear part, and nobody can tell a tenth of a second.
      if (this.wallDirty || now - this.lastGlass > 0.1) { this.backdrop.refresh(this.wall, this.w, this.h); this.lastGlass = now; }
      this.wallDirty = false;
    }
    this.dirty = false;
    paintDesktop(this.ctx, s, this.wall, this.show, this.monitor, this.hovered, this.fx);
    this.onpaint?.();
  }
}

function paintDesktop(ctx: Ctx, s: Scene, wall: HTMLCanvasElement, show: Show, monitor: number, hovered: string | null, fx: MouseFx | null) {
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.drawImage(wall, 0, 0);
  ctx.setTransform(s.px, 0, 0, s.px, 0, 0);
  const base = ctx.getTransform();
  if (show.icons && s.theme.icons.showDesktopIcons !== false) paintDesktopIcons(ctx, s);
  if (show.widgets) {
    for (const w of layered(s.theme.widgets)) {
      if (w.monitor !== monitor) continue;
      paintWidget(ctx, s, w, place(w, s), hovered === w.id, base);
    }
  }
  if (show.start) paintStart(ctx, s, base);
  if (show.taskbar) paintTaskbar(ctx, s, base, show.start);
  if (show.dock && monitor === 0) paintDock(ctx, s, s.theme.dock, base);
  if (show.mouse && fx?.busy) fx.paint(ctx, s, s.theme.mouse.trail, s.theme.mouse.click);
}

const RANK: Record<string, number> = { desktop: 0, normal: 1, top: 2 };
/** Paint order: by layer, then as listed. */
export const layered = (widgets: Widget[]) => widgets.map((w, i) => ({ w, i })).sort((a, b) => (RANK[a.w.layer] ?? 0) - (RANK[b.w.layer] ?? 0) || a.i - b.i).map((x) => x.w);

/** A desktop that is not on the page and does not move. Waits for its pictures. */
export async function still(theme: Theme, root: string, data: DataSource, width: number, height: number, over: Partial<Pick<DesktopPainter, 'show' | 'monitor'>> = {}): Promise<HTMLCanvasElement> {
  const canvas = document.createElement('canvas');
  const p = new DesktopPainter(canvas, data);
  Object.assign(p, { theme, root, playing: false, shaderWidth: width, ...over });
  p.resize(width, height);
  for (let i = 0; i < 12; i++) { p.changed(true); p.tick(performance.now() / 1000); await new Promise((r) => setTimeout(r, i ? 60 : 250)); }
  p.destroy();
  return canvas;
}
/** Everything in one still picture, for exports. */
export async function snapshot(theme: Theme, root: string, data: DataSource, width: number, height: number): Promise<Blob> {
  const canvas = await still(theme, root, data, width, height);
  return new Promise((ok, bad) => canvas.toBlob((b) => (b ? ok(b) : bad(new Error('Could not make a picture'))), 'image/png'));
}

/** Draws a lone widget, for pickers and the widget editor. */
export function paintAlone(ctx: Ctx, s: Scene, w: Widget, b: Box, hover = false) { paintWidget(ctx, s, w, b, hover, ctx.getTransform()); }

class Loop {
  /** Share of the full shader size. Drops on a PC that cannot keep up. */
  quality = 1;
  private before = 0;
  private slow = 0;
  private all = new Set<DesktopPainter>();
  private id = 0;
  add(p: DesktopPainter) { this.all.add(p); this.wake(); }
  delete(p: DesktopPainter) { this.all.delete(p); }
  /** Behind another window a preview need not be smooth. */
  fps() { return !document.hasFocus() ? 10 : this.quality <= 0.25 ? 15 : 60; }
  private measure(now: number) {
    const took = now - this.before;
    this.before = now;
    // A long gap means the window slept, not that it was busy.
    this.slow = took > 0.045 && took < 1.5 ? this.slow + 1 : Math.max(0, this.slow - 1);
    if (this.slow >= 5 && this.quality > 0.25) { this.quality = Math.max(0.25, this.quality * 0.6); this.slow = 0; }
  }
  wake() { this.id ||= requestAnimationFrame(this.run); }
  private run = () => {
    this.id = 0;
    const now = performance.now() / 1000;
    this.measure(now);
    let more = false;
    for (const p of this.all) { try { more = p.tick(now) || more; } catch (e) { console.error('Preview failed', e); } }
    if (more) this.wake();
  };
}
const loop = new Loop();
