// Mirrors crates/theme/src/color.rs, plus the colour maths the editor needs.
import type { Color } from '$lib/model';

export interface Rgba { r: number; g: number; b: number; a: number }
type Palette = Record<string, Color>;
const CLEAR: Rgba = { r: 0, g: 0, b: 0, a: 0 };

export function parseHex(text: string): Rgba | null {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.exec(text.trim());
  if (!m) return null;
  const h = m[1].length === 3 ? [...m[1]].map((c) => c + c).join('') : m[1];
  const at = (i: number) => parseInt(h.slice(i, i + 2), 16);
  return { r: at(0), g: at(2), b: at(4), a: h.length === 8 ? at(6) / 255 : 1 };
}

export function tryResolve(palette: Palette, color: string): Rgba | null {
  let current = color.trim();
  for (let i = 0; i < 8; i++) {
    if (!current.startsWith('$')) return parseHex(current);
    const next = palette[current.slice(1)];
    if (next === undefined) return null;
    current = next.trim();
  }
  return null;
}
export const resolve = (palette: Palette, color: string | null | undefined): Rgba => (color && tryResolve(palette, color)) || CLEAR;

export const css = (c: Rgba, alpha = 1) => `rgba(${c.r | 0},${c.g | 0},${c.b | 0},${+(c.a * alpha).toFixed(3)})`;
export const cssOf = (palette: Palette, color: string | null | undefined, alpha = 1) => css(resolve(palette, color), alpha);

const hex2 = (n: number) => Math.round(Math.min(255, Math.max(0, n))).toString(16).padStart(2, '0').toUpperCase();
export const toHex = (c: Rgba) => `#${hex2(c.r)}${hex2(c.g)}${hex2(c.b)}${c.a < 0.998 ? hex2(c.a * 255) : ''}`;

export const mix = (a: Rgba, b: Rgba, t: number): Rgba => ({
  r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t,
});

export function luminance(c: Rgba): number {
  const lin = (v: number) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  return 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
}
export function contrast(a: Rgba, b: Rgba): number {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

export interface Hsv { h: number; s: number; v: number }
export function toHsv({ r, g, b }: Rgba): Hsv {
  const max = Math.max(r, g, b), d = max - Math.min(r, g, b);
  let h = 0;
  if (d) h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: (h * 60 + 360) % 360, s: max ? d / max : 0, v: max / 255 };
}
export function fromHsv({ h, s, v }: Hsv, a = 1): Rgba {
  const f = (n: number) => {
    const k = (n + h / 60) % 6;
    return 255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1)));
  };
  return { r: f(5), g: f(3), b: f(1), a };
}

export const shiftHue = (c: Rgba, deg: number): Rgba => {
  const hsv = toHsv(c);
  return fromHsv({ ...hsv, h: (hsv.h + deg + 360) % 360 }, c.a);
};

/** Black or white, whichever reads better on `c`. */
export const inkOn = (c: Rgba) => (luminance(c) > 0.32 ? '#101214' : '#FFFFFF');

/** A matching six-colour palette from one main colour. */
export function paletteFrom(accent: string, dark: boolean, spread = 42): Palette {
  const base = toHsv(parseHex(accent) ?? { r: 60, g: 140, b: 255, a: 1 });
  const at = (h: number, s: number, v: number, a = 1) => toHex(fromHsv({ h: (base.h + h + 360) % 360, s, v }, a));
  return dark
    ? { accent, accent2: at(spread, Math.min(1, base.s * 0.85 + 0.1), Math.max(0.85, base.v)), bg: at(8, 0.45, 0.09), surface: at(4, 0.38, 0.17, 0.8), text: at(0, 0.03, 0.98), muted: at(0, 0.14, 0.72) }
    : { accent, accent2: at(spread, Math.min(1, base.s * 0.85 + 0.1), Math.min(0.85, base.v)), bg: at(-6, 0.1, 0.96), surface: at(0, 0.03, 1, 0.82), text: at(0, 0.5, 0.13), muted: at(0, 0.24, 0.42) };
}

