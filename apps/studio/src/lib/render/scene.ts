import type { Color, Fill, Theme, Wallpaper } from '$lib/model';
import { css, resolve } from './color';
import type { DataSource } from './data';
import { assets, sizeOf } from './images';
import { paintParticles } from './particles';
import { shaders } from './shader';
import { paintStage, type Frame } from './stage';

export type Ctx = CanvasRenderingContext2D;

/** Everything a painter needs to know about the desktop it draws on. */
export interface Scene {
  theme: Theme;
  /** Folder the theme's own assets come from (a library id). */
  root: string;
  w: number;
  h: number;
  /** Canvas pixels per desktop unit. */
  px: number;
  /** Seconds, for motion. */
  time: number;
  data: DataSource;
  mouse: { x: number; y: number } | null;
  backdrop: Backdrop;
  /** Scale limit for shader wallpapers, in pixels wide. */
  shaderWidth: number;
  still: boolean;
  /** Where everything on a living wallpaper is right now. */
  frame?: Frame | null;
}

export const palette = (s: Scene): Record<string, Color> => s.theme.palette;
export const paint = (s: Scene, c: Color | null | undefined, alpha = 1) => css(resolve(s.theme.palette, c), alpha);

/** A small copy of the wallpaper that glass surfaces blur and draw from. */
export class Backdrop {
  private small = document.createElement('canvas');
  private levels = new Map<number, HTMLCanvasElement>();
  constructor(private shrink = 5) {}

  refresh(wall: HTMLCanvasElement, w: number, h: number) {
    this.small.width = Math.max(1, Math.round(w / this.shrink));
    this.small.height = Math.max(1, Math.round(h / this.shrink));
    this.small.getContext('2d')!.drawImage(wall, 0, 0, this.small.width, this.small.height);
    this.levels.clear();
  }

  get(blur: number): HTMLCanvasElement {
    const level = Math.round(Math.max(0, blur) / 4) * 4;
    let c = this.levels.get(level);
    if (!c) {
      c = document.createElement('canvas');
      c.width = this.small.width; c.height = this.small.height;
      const ctx = c.getContext('2d')!;
      const r = level / this.shrink;
      if (r > 0.2) ctx.filter = `blur(${r}px) saturate(1.25)`;
      // Draw a little larger so the blur does not fade out at the screen edge.
      ctx.drawImage(this.small, -r * 2, -r * 2, c.width + r * 4, c.height + r * 4);
      this.levels.set(level, c);
    }
    return c;
  }
}

export interface Box { x: number; y: number; w: number; h: number }

/** `null` for glass and "none", which are not plain canvas styles. */
export function fillStyle(ctx: Ctx, s: Scene, fill: Fill, b: Box): string | CanvasGradient | CanvasPattern | null {
  switch (fill.type) {
    case 'none': return null;
    case 'glass': return null;
    case 'solid': return paint(s, fill.color);
    case 'image': {
      const img = assets.image(fill.asset, s.root);
      const pattern = img && ctx.createPattern(img, 'no-repeat');
      if (!pattern) return paint(s, '$text');
      const { w, h } = sizeOf(img), k = Math.max(b.w / w, b.h / h);
      pattern.setTransform(new DOMMatrix([k, 0, 0, k, b.x + (b.w - w * k) / 2, b.y + (b.h - h * k) / 2]));
      return pattern;
    }
    case 'linear': {
      // Like CSS and the engine: 0 runs up, 90 to the right, 180 down.
      const a = (fill.angle * Math.PI) / 180, dx = Math.sin(a), dy = -Math.cos(a);
      const half = (Math.abs(b.w * dx) + Math.abs(b.h * dy)) / 2, cx = b.x + b.w / 2, cy = b.y + b.h / 2;
      return stops(ctx.createLinearGradient(cx - dx * half, cy - dy * half, cx + dx * half, cy + dy * half), s, fill.stops);
    }
    case 'radial': {
      const cx = b.x + b.w / 2, cy = b.y + b.h / 2;
      return stops(ctx.createRadialGradient(cx, cy, 0, cx, cy, Math.max(b.w, b.h) / 2 || 1), s, fill.stops);
    }
  }
}
function stops(g: CanvasGradient, s: Scene, list: Color[]) {
  const all = list.length ? list : ['$accent'];
  all.forEach((c, i) => g.addColorStop(all.length > 1 ? i / (all.length - 1) : 0, paint(s, c)));
  return g;
}

/** Colour that stands in for a fill where only one colour makes sense. */
export function mainColor(fill: Fill): Color {
  switch (fill.type) {
    case 'solid': return fill.color;
    case 'linear': case 'radial': return fill.stops[0] ?? '$accent';
    case 'glass': return fill.tint || '$surface';
    case 'image': return '$text';
    default: return '#00000000';
  }
}

export function fillPath(ctx: Ctx, s: Scene, fill: Fill, b: Box, path: Path2D, base: DOMMatrix) {
  if (fill.type === 'glass') {
    ctx.save();
    ctx.clip(path);
    // The blurred wallpaper stays put however the widget itself is turned.
    const here = ctx.getTransform();
    ctx.setTransform(base);
    ctx.drawImage(s.backdrop.get(fill.blur), 0, 0, s.w, s.h);
    ctx.setTransform(here);
    ctx.fillStyle = paint(s, fill.tint);
    ctx.fill(path);
    ctx.restore();
    return;
  }
  const style = fillStyle(ctx, s, fill, b);
  if (style) { ctx.fillStyle = style; ctx.fill(path); }
}

export function roundRect(b: Box, r: number): Path2D {
  const p = new Path2D();
  p.roundRect(b.x, b.y, Math.max(0, b.w), Math.max(0, b.h), Math.max(0, Math.min(r, b.w / 2, b.h / 2)));
  return p;
}

// ---------------------------------------------------------------- wallpaper

export const wallpaperMoves = (w: Wallpaper) =>
  w.type === 'shader' || w.type === 'particles' || w.type === 'video' || (w.type === 'gradient' && w.animate) || (w.type === 'slideshow' && w.assets.length > 1)
  || (w.type === 'image' && w.parallax > 0) || (w.type === 'scene' && (w.animated || w.interactive));

export function paintWallpaper(ctx: Ctx, s: Scene, w: Wallpaper) {
  ctx.fillStyle = paint(s, '$bg');
  ctx.fillRect(0, 0, s.w, s.h);
  switch (w.type) {
    case 'color':
      ctx.fillStyle = paint(s, w.color); ctx.fillRect(0, 0, s.w, s.h); break;
    case 'gradient': {
      const angle = w.angle + (w.animate ? Math.sin(s.time * 0.25) * 40 : 0);
      ctx.fillStyle = fillStyle(ctx, s, { type: 'linear', stops: w.stops, angle }, { x: 0, y: 0, w: s.w, h: s.h })!;
      ctx.fillRect(0, 0, s.w, s.h);
      break;
    }
    case 'image': picture(ctx, s, w.asset, w.fit, w.blur, w.dim, w.parallax); break;
    case 'scene': paintStage(ctx, s, w, s.frame ?? null); break;
    case 'video': picture(ctx, s, w.asset, w.fit, 0, 0, 0, w.speed); break;
    case 'slideshow':
      if (w.assets.length) picture(ctx, s, w.assets[Math.floor(s.time / Math.max(2, w.seconds)) % w.assets.length], w.fit, 0, 0, 0);
      break;
    case 'particles':
      paintParticles(ctx, w, { w: s.w, h: s.h, time: s.time, audio: s.data.loudness(s.time), mouse: s.mouse, palette: s.theme.palette });
      break;
    case 'shader': {
      const source = assets.text(w.asset, s.root);
      if (!source) break;
      const width = Math.round(Math.min(s.shaderWidth, s.w * s.px)), height = Math.max(1, Math.round((width * s.h) / s.w));
      const out = shaders().draw(source, {
        width, height, time: s.time, audio: s.data.loudness(s.time),
        mouse: s.mouse ? [s.mouse.x / s.w, s.mouse.y / s.h] : [0.5, 0.5],
        palette: s.theme.palette, colors: w.colors, params: w.params,
      });
      if (out) ctx.drawImage(out, 0, 0, width, height, 0, 0, s.w, s.h);
      break;
    }
  }
}

function picture(ctx: Ctx, s: Scene, ref: string, fit: string, blur: number, dim: number, parallax: number, speed = 1) {
  const img = assets.image(ref, s.root);
  if (!img) return;
  if (img instanceof HTMLVideoElement) {
    img.playbackRate = Math.max(0.1, Math.min(4, speed));
    if (s.still) img.pause(); else if (img.paused) void img.play().catch(() => {});
  }
  ctx.save();
  if (blur > 0) ctx.filter = `blur(${blur * s.px}px)`;
  const move = parallax > 0 && s.mouse ? { x: (0.5 - s.mouse.x / s.w) * parallax * 60, y: (0.5 - s.mouse.y / s.h) * parallax * 60 } : { x: 0, y: 0 };
  const grow = blur * 2 + (parallax > 0 ? parallax * 32 : 0);
  drawFitted(ctx, img, { x: -grow + move.x, y: -grow + move.y, w: s.w + grow * 2, h: s.h + grow * 2 }, fit);
  ctx.restore();
  if (dim > 0) { ctx.fillStyle = `rgba(0,0,0,${Math.min(1, dim)})`; ctx.fillRect(0, 0, s.w, s.h); }
}

export function drawFitted(ctx: Ctx, img: HTMLImageElement | HTMLVideoElement, b: Box, fit: string) {
  const { w: iw, h: ih } = sizeOf(img);
  if (!iw || !ih) return;
  if (fit === 'stretch') { ctx.drawImage(img, b.x, b.y, b.w, b.h); return; }
  if (fit === 'tile') {
    for (let y = b.y; y < b.y + b.h; y += ih) for (let x = b.x; x < b.x + b.w; x += iw) ctx.drawImage(img, x, y, iw, ih);
    return;
  }
  const k = fit === 'center' ? 1 : fit === 'contain' ? Math.min(b.w / iw, b.h / ih) : Math.max(b.w / iw, b.h / ih);
  ctx.drawImage(img, b.x + (b.w - iw * k) / 2, b.y + (b.h - ih * k) / 2, iw * k, ih * k);
}
