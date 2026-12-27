// Vector cursor sets: a port of `CursorArt::draw` (crates/theme/src/cursor.rs)
// on top of Path2D. Also turns drawings into real .cur files.
import type { CursorSet, Theme } from '$lib/model';
import { css, parseHex, resolve, type Rgba } from './color';

export interface CursorShape {
  d?: string | null; circle?: [number, number, number] | null; fill?: string | null; stroke?: string | null; width?: number; rotate?: number;
  origin?: [number, number] | null; opacity?: number | null;
  animate?: { spin?: number; scale?: number | null; shift?: [number, number] | null; opacity?: number | null; phase?: number } | null;
}
export interface CursorRole { hotspot?: [number, number]; frames?: number; ms?: number; rotate?: number; shapes?: CursorShape[] }
export interface CursorArt { id: string; name: string; description: string; fill: string; outline: string; accent: string; roles: Record<string, CursorRole> }

export const ROLES: [string, string][] = [
  ['Arrow', 'Normal'], ['Hand', 'Link'], ['IBeam', 'Text'], ['Wait', 'Busy'], ['AppStarting', 'Working'], ['Cross', 'Precise'], ['SizeNS', 'Up and down'], ['SizeWE', 'Left and right'],
  ['SizeNWSE', 'Diagonal \\'], ['SizeNESW', 'Diagonal /'], ['SizeAll', 'Move'], ['No', 'Not allowed'], ['Help', 'Help'], ['UpArrow', 'Alternate'], ['NWPen', 'Pen'],
];

export interface Inks { fill?: Rgba | null; outline?: Rgba | null; accent?: Rgba | null }

/** The theme's cursor colours; missing ones keep the set's own. */
export function inksOf(theme: Theme, set: CursorSet | null): Inks {
  const own = (c: string | null | undefined) => (c ? resolve(theme.palette, c) : null);
  return { fill: own(set?.fill), outline: own(set?.outline) };
}

const TAU = Math.PI * 2;
/** Draws a role in the top-left 32 × 32 units of the current transform. */
export function drawCursor(ctx: CanvasRenderingContext2D, art: CursorArt, role: string, inks: Inks, time = 0): boolean {
  const r = art.roles[role];
  if (!r) return false;
  const frames = Math.max(1, Math.min(60, r.frames ?? 1)), ms = Math.max(16, r.ms ?? 16);
  const at = (Math.floor((time * 1000) / ms) % frames) / frames;
  const ink = (name: string | null | undefined, alpha: number): string | null => {
    if (!name) return null;
    const c = name === 'fill' ? inks.fill ?? parseHex(art.fill) : name === 'outline' ? inks.outline ?? parseHex(art.outline) : name === 'accent' ? inks.accent ?? parseHex(art.accent) : parseHex(name);
    return c && css(c, Math.max(0, Math.min(1, alpha)));
  };
  ctx.save();
  if (r.rotate) { ctx.translate(16, 16); ctx.rotate((r.rotate * Math.PI) / 180); ctx.translate(-16, -16); }
  ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  for (const sh of r.shapes ?? []) {
    const path = new Path2D(sh.d ?? undefined);
    if (!sh.d && sh.circle) path.arc(...sh.circle, 0, TAU);
    const [ox, oy] = sh.origin ?? (sh.circle ? [sh.circle[0], sh.circle[1]] : [16, 16]);
    let turn = sh.rotate ?? 0, scale = 1, shift = [0, 0], alpha = sh.opacity ?? 1;
    const m = sh.animate;
    if (m) {
      const t = (at + (m.phase ?? 0)) % 1, swing = 0.5 - 0.5 * Math.cos(t * TAU);
      turn += (m.spin ?? 0) * t; scale += ((m.scale ?? 1) - 1) * swing; shift = (m.shift ?? [0, 0]).map((v) => v * swing); alpha += ((m.opacity ?? alpha) - alpha) * swing;
    }
    ctx.save();
    ctx.translate(ox + shift[0], oy + shift[1]); ctx.rotate((turn * Math.PI) / 180); ctx.scale(scale, scale); ctx.translate(-ox, -oy);
    const fill = ink(sh.fill, alpha), stroke = ink(sh.stroke, alpha);
    if (fill) { ctx.fillStyle = fill; ctx.fill(path); }
    if (stroke && sh.width) { ctx.strokeStyle = stroke; ctx.lineWidth = sh.width; ctx.stroke(path); }
    ctx.restore();
  }
  ctx.restore();
  return true;
}

export function hotspotOf(role: CursorRole): [number, number] {
  const [x, y] = role.hotspot ?? [0, 0], a = ((role.rotate ?? 0) * Math.PI) / 180;
  return [16 + (x - 16) * Math.cos(a) - (y - 16) * Math.sin(a), 16 + (x - 16) * Math.sin(a) + (y - 16) * Math.cos(a)];
}

/**
 * A Windows .cur file from square RGBA pictures. Plain 32-bit bitmaps, not
 * PNG: Windows only reads PNG inside cursors at some sizes.
 */
export function encodeCur(images: { size: number; pixels: Uint8ClampedArray }[], hotspot: [number, number]): Uint8Array<ArrayBuffer> {
  const mask = (n: number) => Math.ceil(n / 32) * 4 * n;
  const bytes = images.map(({ size }) => 40 + size * size * 4 + mask(size));
  const out = new Uint8Array(6 + 16 * images.length + bytes.reduce((a, b) => a + b, 0)), v = new DataView(out.buffer);
  v.setUint16(2, 2, true); v.setUint16(4, images.length, true);
  let at = 6 + 16 * images.length;
  images.forEach(({ size, pixels }, i) => {
    const e = 6 + 16 * i;
    out[e] = size & 255; out[e + 1] = size & 255; // 256 is written as 0
    v.setUint16(e + 4, Math.min(size - 1, Math.round((hotspot[0] / 32) * size)), true); v.setUint16(e + 6, Math.min(size - 1, Math.round((hotspot[1] / 32) * size)), true);
    v.setUint32(e + 8, bytes[i], true); v.setUint32(e + 12, at, true);
    v.setUint32(at, 40, true); v.setInt32(at + 4, size, true); v.setInt32(at + 8, size * 2, true); v.setUint16(at + 12, 1, true); v.setUint16(at + 14, 32, true);
    const stride = Math.ceil(size / 32) * 4, maskAt = at + 40 + size * size * 4;
    for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
      const p = (y * size + x) * 4, row = size - 1 - y, o = at + 40 + (row * size + x) * 4; // bottom-up, BGRA
      out[o] = pixels[p + 2]; out[o + 1] = pixels[p + 1]; out[o + 2] = pixels[p]; out[o + 3] = pixels[p + 3];
      if (pixels[p + 3] === 0) out[maskAt + row * stride + (x >> 3)] |= 0x80 >> (x & 7);
    }
    at += bytes[i];
  });
  return out;
}
