import type { TextStyle } from '$lib/model';
import { cssOf } from './color';
import { wantFont } from './fonts';
import { fillStyle, mainColor, type Box, type Ctx, type Scene } from './scene';

/** Fonts the preview falls back to when a theme's font is not installed. */
const FALLBACK = '"Segoe UI Variable Display", "Segoe UI Variable", "Segoe UI", "Atkinson Hyperlegible Next Variable", "Noto Sans", sans-serif';

export const fontOf = (st: Pick<TextStyle, 'font' | 'size' | 'weight' | 'italic'>) =>
  `${st.italic ? 'italic ' : ''}${Math.min(1000, Math.max(1, st.weight || 400))} ${Math.max(1, st.size)}px "${st.font.replace(/["\\]/g, '')}", ${FALLBACK}`;

function wrapLines(ctx: Ctx, input: string, width: number): string[] {
  const out: string[] = [];
  for (const para of input.split('\n')) {
    let line = '';
    for (const word of para.split(/(?<=\s)/)) {
      if (line && ctx.measureText((line + word).trimEnd()).width > width) { out.push(line.trimEnd()); line = word; } else line += word;
    }
    out.push(line.trimEnd());
  }
  return out;
}

export function ellipsis(ctx: Ctx, input: string, width: number): string {
  if (ctx.measureText(input).width <= width) return input;
  let lo = 0, hi = input.length;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (ctx.measureText(`${input.slice(0, mid).trimEnd()}…`).width <= width) lo = mid; else hi = mid - 1;
  }
  return `${input.slice(0, lo).trimEnd()}…`;
}

export function paintText(ctx: Ctx, s: Scene, input: string, st: TextStyle, b: Box, wrap = true) {
  if (!input) return;
  ctx.save();
  wantFont(st.font);
  ctx.font = fontOf(st);
  ctx.letterSpacing = `${st.letterSpacing}px`;
  // Canvas cannot ask for tabular figures; the engine does.
  // The engine lines text up by the font's own height, so do the same here.
  const m = ctx.measureText('x'), own = m.fontBoundingBoxAscent + m.fontBoundingBoxDescent;
  const height = st.lineHeight > 0 ? st.size * st.lineHeight : own, rise = st.lineHeight > 0 ? height * 0.8 : m.fontBoundingBoxAscent;
  let lines = wrap ? wrapLines(ctx, input, b.w + 1) : [ellipsis(ctx, input, b.w + 1)];
  const room = Math.max(1, Math.floor((b.h + height * 0.35) / height));
  if (lines.length > room) lines = [...lines.slice(0, room - 1), ellipsis(ctx, `${lines[room - 1]}…`, b.w)];
  const total = lines.length * height;
  const top = st.valign === 'top' ? b.y : st.valign === 'bottom' ? b.y + b.h - total : b.y + (b.h - total) / 2;
  // Trailing letter spacing would push centred text to the left.
  const nudge = st.letterSpacing;
  ctx.textAlign = st.align === 'center' ? 'center' : st.align === 'right' ? 'right' : 'left';
  const x = st.align === 'center' ? b.x + b.w / 2 + nudge / 2 : st.align === 'right' ? b.x + b.w + nudge : b.x;
  ctx.fillStyle = fillStyle(ctx, s, st.fill, { x: b.x, y: top, w: b.w, h: total }) ?? cssOf(s.theme.palette, mainColor(st.fill));
  if (st.glow > 0) { ctx.shadowColor = cssOf(s.theme.palette, mainColor(st.fill)); ctx.shadowBlur = st.glow * s.px; }
  lines.forEach((l, i) => ctx.fillText(l, x, top + height * i + rise));
  ctx.restore();
}
