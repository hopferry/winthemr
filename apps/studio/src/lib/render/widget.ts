// Draws one widget: a stack of layers, bottom first.
import type { Animation, Content, Fill, LaunchItem, Layer, Widget } from '$lib/model';
import { icons, paintIcon, type IconName } from '$lib/ui/icons';
import { isOn, number, render, type Lookup } from './bindings';
import { contrast, css, mix, resolve, shiftHue } from './color';
import { paintGlyph } from './glyphs';
import { wantFont } from './fonts';
import { assets, sizeOf } from './images';
import { paintPet, paintSprite } from './pets';
import { drawFitted, fillPath, fillStyle, mainColor, paint, roundRect, type Box, type Ctx, type Scene } from './scene';
import { fontOf, paintText } from './text';

const TAU = Math.PI * 2;

export function paintWidget(ctx: Ctx, s: Scene, w: Widget, box: Box, hover: boolean, base: DOMMatrix) {
  if (w.opacity <= 0) return;
  const look = s.data.at(s.time, w.props);
  ctx.save();
  ctx.translate(box.x + box.w / 2, box.y + box.h / 2);
  ctx.rotate((w.rotation * Math.PI) / 180);
  ctx.scale(w.scale, w.scale);
  ctx.translate(-w.width / 2, -w.height / 2);
  ctx.globalAlpha *= Math.min(1, w.opacity);
  for (const layer of w.layers) {
    if ((layer.hoverOnly && !hover) || (layer.visible && !isOn(layer.visible, look))) continue;
    paintLayer(ctx, s, layer, look, hover, base, w);
  }
  ctx.restore();
}

function paintLayer(ctx: Ctx, s: Scene, l: Layer, look: Lookup, hover: boolean, base: DOMMatrix, w: Widget) {
  ctx.save();
  ctx.globalAlpha *= Math.max(0, Math.min(1, l.opacity));
  const cx = l.x + l.width / 2, cy = l.y + l.height / 2;
  ctx.translate(cx, cy);
  const turn = l.turn ? l.turn.from + (l.turn.to - l.turn.from) * part(l.turn.value, look) : 0;
  if (l.rotation + turn) ctx.rotate(((l.rotation + turn) * Math.PI) / 180);
  const hue = l.animation && (l.animation.when !== 'hover' || hover) ? animate(ctx, l.animation, s.time) : 0;
  ctx.translate(-cx, -cy);
  if (l.shadow && l.shadow.blur + Math.abs(l.shadow.x) + Math.abs(l.shadow.y) > 0) {
    ctx.shadowColor = paint(s, l.shadow.color); ctx.shadowBlur = l.shadow.blur * s.px;
    ctx.shadowOffsetX = l.shadow.x * s.px; ctx.shadowOffsetY = l.shadow.y * s.px;
  }
  if (l.reveal) {
    let k = part(l.reveal.value, look);
    if (l.reveal.steps > 0) k = Math.max(0, Math.ceil(k * l.reveal.steps - 0.02)) / l.reveal.steps;
    const side = l.reveal.side, w = side === 'left' || side === 'right' ? l.width * k : l.width, h = side === 'left' || side === 'right' ? l.height : l.height * k;
    ctx.beginPath(); ctx.rect(side === 'right' ? l.x + l.width - w : l.x, side === 'left' || side === 'right' || side === 'top' ? l.y : l.y + l.height - h, w, h); ctx.clip();
  }
  paintContent(ctx, hue ? hueScene(s, hue) : s, l.content, { x: l.x, y: l.y, w: l.width, h: l.height }, look, base, w, l);
  ctx.restore();
}

/** A live value as 0..1. */
const part = (value: string, look: Lookup) => Math.max(0, Math.min(100, number(value, look) ?? 0)) / 100;

/** Applies motion to the canvas; returns a hue turn in degrees. */
function animate(ctx: Ctx, a: Animation, time: number): number {
  const t = (time / Math.max(0.1, a.seconds || 3)) % 1;
  const swing = Math.sin(t * TAU);
  const amount = a.amount;
  switch (a.kind) {
    case 'float': ctx.translate(0, swing * (amount || 6)); break;
    case 'pulse': { const k = 1 + (0.5 + swing / 2) * (amount || 0.06); ctx.scale(k, k); break; }
    case 'spin': ctx.rotate(t * TAU * (amount < 0 ? -1 : 1)); break;
    case 'sway': ctx.rotate((swing * (amount || 4) * Math.PI) / 180); break;
    case 'fade': ctx.globalAlpha *= 1 - (0.5 + swing / 2) * Math.min(1, amount || 0.6); break;
    case 'bounce': ctx.translate(0, -Math.abs(swing) * (amount || 10)); break;
    case 'hue': return t * 360;
  }
  return 0;
}

const hueScene = (s: Scene, deg: number): Scene => ({
  ...s,
  theme: { ...s.theme, palette: Object.fromEntries(Object.keys(s.theme.palette).map((k) => {
    const c = shiftHue(resolve(s.theme.palette, `$${k}`), deg);
    return [k, `#${[c.r, c.g, c.b, c.a * 255].map((n) => Math.round(n).toString(16).padStart(2, '0')).join('')}`];
  })) },
});

function paintContent(ctx: Ctx, s: Scene, c: Content, b: Box, look: Lookup, base: DOMMatrix, w: Widget, layer: Layer) {
  switch (c.type) {
    case 'text': paintText(ctx, s, render(c.text, look), c.style, b); break;
    case 'shape': shape(ctx, s, c, b, base); break;
    case 'image': image(ctx, s, c, b, look); break;
    case 'icon': {
      const size = Math.min(b.w, b.h);
      paintGlyph(ctx, render(c.glyph, look), b.x + (b.w - size) / 2, b.y + (b.h - size) / 2, size, paint(s, c.color ?? '$text'));
      break;
    }
    case 'gauge': gauge(ctx, s, c, b, number(c.value, look) ?? 0); break;
    case 'graph': graph(ctx, s, c, b, w); break;
    case 'analogClock': analog(ctx, s, c, b, look, base); break;
    case 'visualizer': visualizer(ctx, s, c, b); break;
    case 'calendar': calendar(ctx, s, c, b, look); break;
    case 'note': {
      const style = { ...c.style, valign: 'top' };
      ctx.globalAlpha *= 0.7;
      paintText(ctx, s, render(c.placeholder, look), style, b);
      break;
    }
    case 'launcher': launcher(ctx, s, c.items, c.iconSize, c.columns, b); break;
    case 'pet': paintPet(ctx, s, c.kind, c.speed, b); break;
    case 'sprite': paintSprite(ctx, s, c, b, look.now().hour); break;
  }
  void layer;
}

function shape(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'shape' }>, b: Box, base: DOMMatrix) {
  if (c.shape === 'line') {
    ctx.strokeStyle = fillStyle(ctx, s, c.fill, b) ?? paint(s, c.stroke?.color ?? mainColor(c.fill));
    ctx.lineWidth = Math.max(0.5, c.stroke?.width || Math.min(b.w, b.h)); ctx.lineCap = 'round';
    ctx.beginPath();
    if (b.w >= b.h) { ctx.moveTo(b.x, b.y + b.h / 2); ctx.lineTo(b.x + b.w, b.y + b.h / 2); } else { ctx.moveTo(b.x + b.w / 2, b.y); ctx.lineTo(b.x + b.w / 2, b.y + b.h); }
    ctx.stroke();
    return;
  }
  const outline = (inset: number) => {
    const r = { x: b.x + inset, y: b.y + inset, w: Math.max(0, b.w - inset * 2), h: Math.max(0, b.h - inset * 2) };
    if (c.shape === 'ellipse') { const p = new Path2D(); p.ellipse(r.x + r.w / 2, r.y + r.h / 2, r.w / 2, r.h / 2, 0, 0, TAU); return p; }
    return roundRect(r, c.shape === 'pill' ? 9999 : c.radius - inset);
  };
  fillPath(ctx, s, c.fill, b, outline(0), base);
  if (c.stroke && c.stroke.width > 0) {
    ctx.shadowColor = 'transparent';
    ctx.strokeStyle = paint(s, c.stroke.color); ctx.lineWidth = c.stroke.width;
    ctx.stroke(outline(c.stroke.width / 2));
  }
}

function image(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'image' }>, b: Box, look: Lookup) {
  const ref = c.asset.includes('{') ? render(c.asset, look) : c.asset;
  const img = assets.image(ref, s.root);
  const path = roundRect(b, c.radius);
  if (!img) {
    if (!ref || assets.failed(ref, s.root)) { ctx.fillStyle = paint(s, '$muted', 0.18); ctx.fill(path); paintIcon(ctx, 'image', b.x + b.w / 2 - 12, b.y + b.h / 2 - 12, 24, paint(s, '$muted')); }
    return;
  }
  if (c.tint) {
    // Tint keeps the picture's shape and replaces its colours.
    const off = document.createElement('canvas');
    off.width = Math.max(1, Math.round(b.w * 2)); off.height = Math.max(1, Math.round(b.h * 2));
    const o = off.getContext('2d')!;
    drawFitted(o, img, { x: 0, y: 0, w: off.width, h: off.height }, c.fit);
    o.globalCompositeOperation = 'source-in'; o.fillStyle = paint(s, c.tint); o.fillRect(0, 0, off.width, off.height);
    ctx.save(); ctx.clip(path); ctx.drawImage(off, b.x, b.y, b.w, b.h); ctx.restore();
    return;
  }
  if (c.radius <= 0 && c.fit !== 'tile' && c.fit !== 'center') {
    // Without a clip, so the shadow of a cut-out shape is whole.
    const { w: iw, h: ih } = sizeOf(img), k = Math.max(b.w / iw, b.h / ih);
    if (c.fit === 'cover') ctx.drawImage(img, (iw - b.w / k) / 2, (ih - b.h / k) / 2, b.w / k, b.h / k, b.x, b.y, b.w, b.h);
    else drawFitted(ctx, img, b, c.fit);
    return;
  }
  if (ctx.shadowBlur || ctx.shadowOffsetX || ctx.shadowOffsetY) { ctx.fillStyle = paint(s, '$bg'); ctx.fill(path); ctx.shadowColor = 'transparent'; }
  ctx.save(); ctx.clip(path); drawFitted(ctx, img, b, c.fit); ctx.restore();
}

function gauge(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'gauge' }>, b: Box, value: number) {
  const v = Math.max(0, Math.min(100, value)) / 100;
  const track = paint(s, c.track ?? '$muted', c.track ? 1 : 0.22);
  const fill = fillStyle(ctx, s, c.fill, b) ?? paint(s, mainColor(c.fill));
  ctx.lineCap = 'round';
  if (c.style === 'bar') {
    ctx.fillStyle = track; ctx.fill(roundRect(b, b.h / 2));
    if (v > 0) { ctx.save(); ctx.clip(roundRect(b, b.h / 2)); ctx.fillStyle = fill; ctx.fill(roundRect({ ...b, w: Math.max(b.h, b.w * v) }, b.h / 2)); ctx.restore(); }
    return;
  }
  if (c.style === 'segments') {
    const n = Math.max(4, Math.round(b.w / Math.max(6, c.thickness * 1.6))), gap = Math.max(2, c.thickness * 0.35), w = (b.w - gap * (n - 1)) / n;
    for (let i = 0; i < n; i++) { ctx.fillStyle = (i + 0.5) / n <= v ? fill : track; ctx.fill(roundRect({ x: b.x + i * (w + gap), y: b.y, w, h: b.h }, Math.min(w, b.h) * 0.3)); }
    return;
  }
  const r = Math.max(1, Math.min(b.w, b.h) / 2 - c.thickness / 2), cx = b.x + b.w / 2, cy = b.y + b.h / 2;
  const arc = c.style === 'arc', from = arc ? Math.PI * 0.75 : -Math.PI / 2, sweep = arc ? Math.PI * 1.5 : TAU;
  ctx.lineWidth = c.thickness;
  ctx.strokeStyle = track; ctx.beginPath(); ctx.arc(cx, cy, r, from, from + sweep); ctx.stroke();
  if (v > 0) { ctx.strokeStyle = fill; ctx.beginPath(); ctx.arc(cx, cy, r, from, from + sweep * v); ctx.stroke(); }
}

function graph(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'graph' }>, b: Box, w: Widget) {
  const n = Math.max(2, Math.min(240, c.samples)), now = Math.floor(s.time);
  // Offset keeps the clock out of negative time for a preview that just began.
  const points = Array.from({ length: n }, (_, i) => Math.max(0, Math.min(100, number(c.value, s.data.at(now + 500 - n + i + 1, w.props)) ?? 0)) / 100);
  const fill = fillStyle(ctx, s, c.fill, b) ?? paint(s, mainColor(c.fill));
  if (c.style === 'bars') {
    const step = b.w / n;
    ctx.fillStyle = fill;
    points.forEach((p, i) => ctx.fill(roundRect({ x: b.x + i * step, y: b.y + b.h * (1 - p), w: Math.max(1, step * 0.72), h: Math.max(1, b.h * p) }, step * 0.3)));
    return;
  }
  const line = new Path2D();
  const at = (i: number) => [b.x + (b.w * i) / (n - 1), b.y + 2 + (b.h - 4) * (1 - points[i])] as const;
  line.moveTo(...at(0));
  for (let i = 1; i < n; i++) {
    const [px, py] = at(i - 1), [x, y] = at(i);
    line.bezierCurveTo((px + x) / 2, py, (px + x) / 2, y, x, y);
  }
  if (c.style === 'area') {
    const area = new Path2D(line);
    area.lineTo(b.x + b.w, b.y + b.h); area.lineTo(b.x, b.y + b.h); area.closePath();
    ctx.save(); ctx.globalAlpha *= 0.35; ctx.fillStyle = fill; ctx.fill(area); ctx.restore();
  }
  ctx.strokeStyle = fill; ctx.lineWidth = 2; ctx.lineJoin = 'round'; ctx.stroke(line);
}

function analog(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'analogClock' }>, b: Box, look: Lookup, base: DOMMatrix) {
  const r = Math.min(b.w, b.h) / 2, cx = b.x + b.w / 2, cy = b.y + b.h / 2;
  const disc = new Path2D(); disc.arc(cx, cy, r, 0, TAU);
  fillPath(ctx, s, c.face, { x: cx - r, y: cy - r, w: r * 2, h: r * 2 }, disc, base);
  ctx.shadowColor = 'transparent';
  const hands = paint(s, c.hands ?? '$text');
  ctx.lineCap = 'round';
  const ray = (turn: number, from: number, to: number, width: number, color: string) => {
    const a = turn * TAU - Math.PI / 2;
    ctx.strokeStyle = color; ctx.lineWidth = width; ctx.beginPath();
    ctx.moveTo(cx + Math.cos(a) * r * from, cy + Math.sin(a) * r * from); ctx.lineTo(cx + Math.cos(a) * r * to, cy + Math.sin(a) * r * to); ctx.stroke();
  };
  if (c.ticks) for (let i = 0; i < 12; i++) { ctx.save(); ctx.globalAlpha *= i % 3 ? 0.45 : 0.9; ray(i / 12, i % 3 ? 0.86 : 0.8, 0.91, r * (i % 3 ? 0.018 : 0.03), hands); ctx.restore(); }
  const t = look.now();
  ray(((t.hour % 12) + t.minute / 60) / 12, -0.08, 0.5, r * 0.065, hands);
  ray((t.minute + t.second / 60) / 60, -0.08, 0.74, r * 0.045, hands);
  const accent = paint(s, c.seconds ?? '$accent');
  ray(t.second / 60, -0.16, 0.82, r * 0.018, accent);
  ctx.fillStyle = accent; ctx.beginPath(); ctx.arc(cx, cy, r * 0.045, 0, TAU); ctx.fill();
}

function visualizer(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'visualizer' }>, b: Box) {
  const n = Math.max(3, Math.min(128, c.bars));
  const fill = fillStyle(ctx, s, c.fill, b) ?? paint(s, mainColor(c.fill));
  const level = (i: number) => s.data.band(i, n, s.time);
  ctx.fillStyle = fill; ctx.strokeStyle = fill; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  if (c.style === 'wave') {
    ctx.lineWidth = 3; ctx.beginPath();
    for (let i = 0; i <= n; i++) {
      const x = b.x + (b.w * i) / n, y = b.y + b.h / 2 + Math.sin(i * 0.9 + s.time * 5) * level(Math.min(i, n - 1)) * b.h * 0.45 * Math.sin((i / n) * Math.PI);
      if (i) ctx.lineTo(x, y); else ctx.moveTo(x, y);
    }
    ctx.stroke();
  } else if (c.style === 'ring') {
    const r = Math.min(b.w, b.h) / 2, cx = b.x + b.w / 2, cy = b.y + b.h / 2;
    ctx.lineWidth = Math.max(1.5, (TAU * r * 0.62) / n * 0.55);
    for (let i = 0; i < n; i++) {
      const a = (i / n) * TAU - Math.PI / 2, l = r * (0.62 + 0.38 * level(i < n / 2 ? i * 2 : (n - i) * 2 - 1));
      ctx.beginPath(); ctx.moveTo(cx + Math.cos(a) * r * 0.6, cy + Math.sin(a) * r * 0.6); ctx.lineTo(cx + Math.cos(a) * l, cy + Math.sin(a) * l); ctx.stroke();
    }
  } else {
    const step = b.w / n, w = Math.max(1, step * 0.62);
    for (let i = 0; i < n; i++) {
      const h = Math.max(w, b.h * level(i)), x = b.x + i * step + (step - w) / 2;
      if (c.style === 'dots') { for (let y = b.y + b.h - w; y >= b.y + b.h - h; y -= w * 1.5) { ctx.beginPath(); ctx.arc(x + w / 2, y + w / 2, w / 2, 0, TAU); ctx.fill(); } } else ctx.fill(roundRect({ x, y: b.y + b.h - h, w, h }, w / 2));
    }
  }
}

function calendar(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'calendar' }>, b: Box, look: Lookup) {
  const now = look.now(), first = (now.weekday - (now.day - 1) % 7 + 7) % 7;
  const days = new Date(Date.UTC(now.year, now.month, 0)).getUTCDate(), rows = Math.ceil((first + days) / 7);
  const cw = b.w / 7, ch = b.h / (rows + 1);
  const color = paint(s, mainColor(c.style.fill)), today = c.today ?? '$accent';
  wantFont(c.style.font); ctx.font = fontOf(c.style); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  ctx.fillStyle = color;
  ctx.save(); ctx.globalAlpha *= 0.55;
  'MTWTFSS'.split('').forEach((d, i) => ctx.fillText(d, b.x + cw * (i + 0.5), b.y + ch / 2));
  ctx.restore();
  for (let d = 1; d <= days; d++) {
    const at = first + d - 1, x = b.x + cw * ((at % 7) + 0.5), y = b.y + ch * (Math.floor(at / 7) + 1.5);
    const ring = d === now.day && c.mark ? assets.image(c.mark, s.root) : null;
    if (ring) {
      const size = Math.min(cw, ch) * 1.35;
      drawFitted(ctx, ring, { x: x - size / 2, y: y - size / 2, w: size, h: size }, 'contain');
      ctx.fillStyle = color;
    } else if (d === now.day) {
      ctx.fillStyle = paint(s, today); ctx.beginPath(); ctx.arc(x, y, Math.min(cw, ch) * 0.46, 0, TAU); ctx.fill();
      const bg = resolve(s.theme.palette, today), own = resolve(s.theme.palette, mainColor(c.style.fill));
      ctx.fillStyle = contrast(bg, own) > 3 ? color : contrast(bg, { r: 0, g: 0, b: 0, a: 1 }) > 6 ? '#101214' : '#fff';
    } else ctx.fillStyle = color;
    ctx.fillText(String(d), x, y + c.style.size * 0.05);
  }
}

export function launcher(ctx: Ctx, s: Scene, items: LaunchItem[], size: number, columns: number, b: Box) {
  const n = items.length;
  if (!n) return;
  const cols = columns > 0 ? columns : Math.max(1, Math.min(n, Math.floor((b.w + 8) / (size + 8)))), rows = Math.ceil(n / cols);
  const cw = b.w / cols, ch = b.h / rows;
  items.forEach((it, i) => appIcon(ctx, s, it, b.x + cw * (i % cols) + (cw - size) / 2, b.y + ch * Math.floor(i / cols) + (ch - size) / 2, size));
}

const GUESS: [RegExp, IconName][] = [
  [/file|explorer|folder|document/i, 'folder'], [/web|brows|edge|chrome|firefox|internet/i, 'globe'], [/mail|outlook/i, 'mail'], [/set/i, 'settings'], [/term|shell|console/i, 'terminal'], [/code|studio|edit/i, 'code'],
  [/music|spotify|player/i, 'music'], [/photo|picture|image/i, 'image'], [/game|steam|xbox/i, 'game'], [/note|pad|word/i, 'note'], [/calc/i, 'plus'], [/cal/i, 'calendar'], [/chat|team|discord/i, 'bell'], [/paint|draw/i, 'brush'], [/store|shop/i, 'heart'], [/video|film|movie/i, 'play'], [/camera/i, 'camera'],
];

/** An app tile: the item's own picture, or a coloured tile with a fitting icon. */
export function appIcon(ctx: Ctx, s: Scene, item: LaunchItem, x: number, y: number, size: number) {
  const img = item.icon ? assets.image(item.icon, s.root) : null;
  if (img) { drawFitted(ctx, img, { x, y, w: size, h: size }, 'contain'); return; }
  const seed = [...item.name].reduce((n, c) => n + c.charCodeAt(0), 0);
  const a = resolve(s.theme.palette, '$accent'), b = resolve(s.theme.palette, '$accent2');
  const from = mix(a, b, (seed % 5) / 4), to = mix(from, { r: 0, g: 0, b: 0, a: 1 }, 0.28);
  const g = ctx.createLinearGradient(x, y, x, y + size);
  g.addColorStop(0, css(from)); g.addColorStop(1, css(to));
  ctx.fillStyle = g; ctx.fill(roundRect({ x, y, w: size, h: size }, size * 0.26));
  const icon = GUESS.find(([re]) => re.test(item.name))?.[1] ?? 'star';
  const ink = contrast(from, { r: 255, g: 255, b: 255, a: 1 }) > 2.2 ? '#fff' : '#14161a';
  if (icon in icons) paintIcon(ctx, icon, x + size * 0.23, y + size * 0.23, size * 0.54, ink, 2);
}

/** True when drawing this once a second would look wrong. */
export function widgetMoves(w: Widget): boolean {
  return w.layers.some((l) => (l.animation && l.animation.when !== 'hover' && l.animation.kind) || l.content.type === 'visualizer' || l.content.type === 'pet' || l.content.type === 'sprite');
}
export const usesGlass = (fills: (Fill | undefined)[]) => fills.some((f) => f?.type === 'glass');
