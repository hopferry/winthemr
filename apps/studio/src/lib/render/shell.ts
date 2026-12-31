// A stand-in for the parts Windows draws: desktop icons, taskbar and Start.
// The dock and the replacement Start menu are drawn by the engine for real.
import type { Color, Dock, Fill, LaunchItem, StartMenu, Stroke } from '$lib/model';
import { paintIcon, type IconName } from '$lib/ui/icons';
import { render } from './bindings';
import { mix, resolve, css } from './color';
import { fillPath, paint, roundRect, type Box, type Ctx, type Scene } from './scene';
import { ellipsis, fontOf } from './text';
import { dressed, picture } from './packs';
import { appIcon as drawIcon } from './widget';

// The apps a preview pretends are installed, with WinThemr's own pictures.
const APPS: [string, string][] = [['Files', 'files'], ['Web', 'browser'], ['Mail', 'mail'], ['Music', 'music'], ['Photos', 'photos'], ['Terminal', 'terminal'], ['Settings', 'settings'], ['Books', 'book'], ['Notes', 'notes'], ['Calendar', 'calendar'], ['Store', 'store'], ['Paint', 'paint'], ['Games', 'games'], ['Video', 'video'], ['Chat', 'chat'], ['Camera', 'camera'], ['Calculator', 'calculator'], ['Maps', 'map']];
export const SAMPLE_APPS = APPS.map(([name, icon]): LaunchItem => ({ name, icon: `builtin:icon/${icon}`, action: { type: 'none' } }));
/** How far a taskbar icon grows under the pointer; the same sums as native/shellhook/core/swell.cpp. */
export function swell(distance: number, size: number, step: number, bar: number, magnify: number): number {
  const most = Math.max(1, Math.min(magnify, (step - 2) / size, 1 + 16 / size, (bar - 6) / size)), near = Math.max(0, 1 - Math.abs(distance) / 90);
  return 1 + (most - 1) * near * near * (3 - 2 * near);
}
/** In our own dock and Start; the real taskbar has a switch of its own. */
function appIcon(ctx: Ctx, s: Scene, item: LaunchItem, x: number, y: number, size: number, place: 'dock' | 'taskbar' = 'dock') {
  const pack = s.theme.icons.pack;
  drawIcon(ctx, s, dressed(pack?.[place] ? pack : null, item), x, y, size);
}
const RUNNING = [0, 1, 3];
/** One of the taskbar's own buttons with the pack's picture. False if it has none. */
function ownButton(ctx: Ctx, s: Scene, role: string, x: number, y: number, size: number): boolean {
  const pack = s.theme.icons.pack, icon = pack?.taskbar ? picture(pack, role) : null;
  if (icon) drawIcon(ctx, s, { name: '', icon, action: { type: 'none' } }, x, y, size);
  return !!icon;
}

function label(ctx: Ctx, s: Scene, text: string, x: number, y: number, size: number, color: string, align: CanvasTextAlign = 'left', weight = 400, max = 9999) {
  ctx.font = fontOf({ font: 'Segoe UI Variable Text', size, weight, italic: false });
  ctx.textAlign = align; ctx.textBaseline = 'middle'; ctx.fillStyle = color;
  ctx.fillText(ellipsis(ctx, text, max), x, y + size * 0.04);
  void s;
}

function surface(ctx: Ctx, s: Scene, b: Box, fill: Fill, border: Stroke | null, radius: number, base: DOMMatrix, shadow = 0) {
  const path = roundRect(b, radius);
  if (shadow) {
    // Shadow only outside the shape: glass must not get darker.
    ctx.save();
    const outside = new Path2D(); outside.rect(b.x - 200, b.y - 200, b.w + 400, b.h + 400); outside.addPath(path);
    ctx.clip(outside, 'evenodd');
    ctx.shadowColor = 'rgba(0,0,0,.35)'; ctx.shadowBlur = shadow * s.px; ctx.shadowOffsetY = shadow * 0.25 * s.px; ctx.fillStyle = '#000'; ctx.fill(path);
    ctx.restore();
  }
  fillPath(ctx, s, fill, b, path, base);
  if (border && border.width > 0) {
    ctx.strokeStyle = paint(s, border.color); ctx.lineWidth = border.width;
    ctx.stroke(roundRect({ x: b.x + border.width / 2, y: b.y + border.width / 2, w: b.w - border.width, h: b.h - border.width }, radius - border.width / 2));
  }
}

export interface ShellLook { dark: boolean; fill: Fill; text: string }
/** What Windows itself would show with this theme's light/dark choice. */
function stock(s: Scene): ShellLook {
  const dark = s.theme.windows.darkSystem ?? true, see = s.theme.windows.transparency !== false;
  const tinted = s.theme.windows.accentOnTaskbar && dark;
  const color = tinted ? s.theme.windows.accent ?? '$accent' : dark ? '#1C1C1C' : '#F3F3F3';
  return { dark, fill: see && !tinted ? { type: 'glass', blur: 36, tint: `${color}D8` } : { type: 'solid', color }, text: dark ? '#FFFFFF' : '#1B1B1B' };
}

export interface TaskbarPlan { visible: boolean; edge: number; islands: Box[]; bar: Box; icon: number }

export function taskbarHeight(s: Pick<Scene, 'theme'>): number {
  const t = s.theme.taskbar, d = s.theme.dock;
  if ((d.enabled && d.replaceTaskbar) || (t.styled && t.mode === 'hidden') || t.autoHide) return 0;
  return (t.styled && t.height > 0 ? t.height : 48) + (t.styled && t.mode !== 'full' ? t.margin : 0);
}

/** What the taskbar and a dock that stays in place leave free, as in Windows. */
export function workArea(s: Pick<Scene, 'theme' | 'w' | 'h'>): Box {
  const d = s.theme.dock, bar = taskbarHeight(s), area = { x: 0, y: 0, w: s.w, h: s.h - bar };
  if (!d.enabled || d.autoHide) return area;
  const deep = d.margin + d.padding * 2 + d.iconSize;
  if (d.edge === 'left' || d.edge === 'right') { area.w -= deep; if (d.edge === 'left') area.x = deep; } else { area.h -= deep; if (d.edge === 'top') area.y = deep; }
  return area;
}

export function paintTaskbar(ctx: Ctx, s: Scene, base: DOMMatrix, startOpen: boolean) {
  const t = s.theme.taskbar;
  if (!taskbarHeight(s)) return;
  const styled = t.styled, plain = stock(s);
  const h = styled && t.height > 0 ? t.height : 48, m = styled && t.mode !== 'full' ? t.margin : 0;
  const icon = Math.min(h - 12, styled && t.iconSize > 0 ? t.iconSize : 24);
  const step = icon + 16 + (styled ? t.itemSpacing : 0);
  const y = s.h - h - m, mid = y + h / 2;
  const fg: Color = styled ? t.text ?? '$text' : plain.text, ink = paint(s, fg);
  const extras: IconName[] = [];
  if (t.showSearch !== false) extras.push('search');
  if (t.showTaskView !== false) extras.push('copy');
  const apps = SAMPLE_APPS.slice(0, 6);
  const width = (1 + extras.length + apps.length) * step;
  const left = t.alignment === 'left';
  const x0 = left ? m + 10 : (s.w - width) / 2;
  const trayW = 196, trayX = s.w - m - trayW - 6;
  const widgetsButton = t.showWidgetsButton !== false;

  const fill = styled ? t.background : plain.fill, border = styled ? t.border : null, radius = styled ? t.radius : 0;
  const mode = styled ? t.mode : 'full';
  if (mode === 'islands') {
    surface(ctx, s, { x: x0 - 8, y, w: width + 16, h }, fill, border, radius, base, 14);
    surface(ctx, s, { x: trayX, y, w: trayW + 6, h }, fill, border, radius, base, 14);
    if (widgetsButton && !left) surface(ctx, s, { x: m, y, w: 128, h }, fill, border, radius, base, 14);
  } else {
    const bar = { x: m, y, w: s.w - m * 2, h };
    surface(ctx, s, bar, fill, border, radius, base, mode === 'floating' ? 16 : 0);
    if (!styled) { ctx.fillStyle = plain.dark ? 'rgba(255,255,255,.08)' : 'rgba(0,0,0,.08)'; ctx.fillRect(0, y, s.w, 1); }
  }

  if (widgetsButton && !left) {
    const look = s.data.at(s.time, {});
    if (!ownButton(ctx, s, 'widgets', m + 13, mid - 12, 24)) paintIcon(ctx, 'cloud', m + 14, mid - 11, 22, paint(s, '#FFC83D'));
    label(ctx, s, render('{weather.temp:0}°', look), m + 44, mid - 8, 12, ink, 'left', 500);
    label(ctx, s, render('{weather.text}', look), m + 44, mid + 8, 11, ink, 'left', 400, 76);
  }

  let x = x0;
  const over = t.magnify > 1 && s.mouse && s.mouse.y >= y && s.mouse.y <= y + h ? s.mouse.x : null;
  const cell = (draw: (cx: number) => void) => {
    const cx = x + step / 2, grown = over === null ? 1 : swell(over - cx, icon, step, h, t.magnify), foot = mid + icon / 2;
    x += step;
    if (grown === 1) { draw(cx); return; }
    // From the middle of its lower edge, and down again as far as it must to stay inside.
    ctx.save(); ctx.translate(cx, foot + Math.max(0, y + 3 - (foot - icon * grown))); ctx.scale(grown, grown); ctx.translate(-cx, -foot);
    draw(cx); ctx.restore();
  };
  cell((cx) => {
    if (startOpen) { ctx.fillStyle = paint(s, fg, 0.12); ctx.fill(roundRect({ x: cx - step / 2 + 2, y: mid - icon / 2 - 6, w: step - 4, h: icon + 12 }, 6)); }
    if (ownButton(ctx, s, 'start', cx - icon / 2, mid - icon / 2, icon)) return;
    // Four squares: enough to read as "Start" without copying a logo.
    const g = icon * 0.4, gap = icon * 0.09;
    ctx.fillStyle = paint(s, s.theme.windows.accent ?? '$accent');
    for (const [dx, dy] of [[-1, -1], [0, -1], [-1, 0], [0, 0]]) ctx.fill(roundRect({ x: cx + dx * g + (dx ? -gap / 2 : gap / 2), y: mid + dy * g + (dy ? -gap / 2 : gap / 2), w: g, h: g }, 2));
  });
  for (const e of extras) cell((cx) => ownButton(ctx, s, e === 'search' ? 'search' : 'taskView', cx - icon / 2, mid - icon / 2, icon) || paintIcon(ctx, e, cx - icon * 0.42, mid - icon * 0.42, icon * 0.84, ink));
  apps.forEach((a) => cell((cx) => {
    appIcon(ctx, s, a, cx - icon / 2, mid - icon / 2, icon, 'taskbar');
  }));
  x = x0 + (1 + extras.length) * step;
  apps.forEach((_, i) => {
    const cx = x + step / 2; x += step;
    if (RUNNING.includes(i)) indicator(ctx, s, styled ? t.indicator : 'line', styled ? t.indicatorColor ?? '$accent' : s.theme.windows.accent ?? '$accent', cx, y + h - 3.5, i === 1, mid, icon);
  });

  const now = s.data.at(s.time, {}).now();
  const time = styled && t.clockFormat ? t.clockFormat : 'HH:mm';
  const look = s.data.at(s.time, {});
  ['wifi', 'volume', 'battery'].forEach((n, i) => paintIcon(ctx, n as IconName, trayX + 14 + i * 25, mid - 8.5, 17, ink));
  const right = s.w - m - 16;
  label(ctx, s, clockText(time, look), right, mid - 8, 12, ink, 'right');
  label(ctx, s, `${String(now.day).padStart(2, '0')}/${String(now.month).padStart(2, '0')}/${now.year}`, right, mid + 8, 12, ink, 'right');
}
const clockText = (format: string, look: Parameters<typeof render>[1]) => render(`{time:${format.replace(/[{}|]/g, '')}}`, look);

export function indicator(ctx: Ctx, s: Scene, style: string, color: Color, cx: number, y: number, active: boolean, mid: number, size: number) {
  ctx.fillStyle = paint(s, color, active ? 1 : 0.6);
  if (style === 'line') ctx.fill(roundRect({ x: cx - (active ? 8 : 3), y: y - 1.5, w: active ? 16 : 6, h: 3 }, 1.5));
  else if (style === 'dot') { ctx.beginPath(); ctx.arc(cx, y, active ? 2.6 : 2, 0, Math.PI * 2); ctx.fill(); } else if (style === 'glow') {
    const g = ctx.createRadialGradient(cx, mid + size * 0.4, 0, cx, mid + size * 0.4, size * 0.9);
    g.addColorStop(0, paint(s, color, active ? 0.75 : 0.4)); g.addColorStop(1, paint(s, color, 0));
    ctx.save(); ctx.globalCompositeOperation = 'lighter'; ctx.fillStyle = g; ctx.fillRect(cx - size, mid - size * 0.5, size * 2, size * 1.6); ctx.restore();
  }
}

// --------------------------------------------------------------------- dock

export interface DockPlan { box: Box; items: { item: LaunchItem; x: number; y: number; size: number }[] }

/** Dock layout with the magnified icons under the pointer pushing the rest. */
export function planDock(s: Scene): DockPlan | null {
  const d = s.theme.dock;
  if (!d.enabled) return null;
  const items = d.items.length ? d.items : SAMPLE_APPS.slice(0, 8);
  const side = d.edge === 'left' || d.edge === 'right';
  const across = d.iconSize + d.padding * 2;
  const floor = d.edge === 'bottom' && !d.replaceTaskbar ? taskbarHeight(s) : 0;
  const rest = items.length * d.iconSize + (items.length - 1) * d.spacing;
  const main = side ? s.h : s.w, start = (main - rest) / 2;
  const edge = d.edge === 'top' || d.edge === 'left' ? d.margin : (side ? s.w : s.h) - floor - d.margin - across;
  const p = s.mouse ? (side ? { along: s.mouse.y, off: s.mouse.x } : { along: s.mouse.x, off: s.mouse.y }) : null;
  const near = p && p.off > edge - 30 && p.off < edge + across + 40;
  const sizes = items.map((_, i) => {
    if (!near || d.magnify <= 1) return d.iconSize;
    const c = start + i * (d.iconSize + d.spacing) + d.iconSize / 2;
    const k = Math.max(0, 1 - Math.abs(p.along - c) / (d.iconSize * 2.4));
    return d.iconSize * (1 + (d.magnify - 1) * k * k * (3 - 2 * k));
  });
  const total = sizes.reduce((a, b) => a + b, 0) + (items.length - 1) * d.spacing;
  let at = (main - total) / 2;
  const box = side ? { x: edge, y: at - d.padding, w: across, h: total + d.padding * 2 } : { x: at - d.padding, y: edge, w: total + d.padding * 2, h: across };
  const placed = items.map((it, i) => {
    const size = sizes[i], grow = size - d.iconSize;
    const off = edge + d.padding - (d.edge === 'bottom' || d.edge === 'right' ? grow : 0);
    const spot = side ? { x: off, y: at } : { x: at, y: off };
    at += size + d.spacing;
    return { item: it, ...spot, size };
  });
  return { box, items: placed };
}

export function paintDock(ctx: Ctx, s: Scene, d: Dock, base: DOMMatrix) {
  const plan = planDock(s);
  if (!plan) return;
  surface(ctx, s, plan.box, d.background, d.border, d.radius, base, 22);
  let top: (typeof plan.items)[number] | undefined;
  plan.items.forEach((p, i) => {
    appIcon(ctx, s, p.item, p.x, p.y, p.size);
    if (d.showRunning && RUNNING.includes(i) && d.edge === 'bottom') indicator(ctx, s, d.indicator, '$accent', p.x + p.size / 2, plan.box.y + plan.box.h - d.padding * 0.42, i === 1, p.y + p.size / 2, p.size);
    if (s.mouse && s.mouse.x >= p.x && s.mouse.x < p.x + p.size && s.mouse.y >= p.y && s.mouse.y < p.y + p.size) top = p;
  });
  if (top && d.labels && d.edge === 'bottom') {
    ctx.font = fontOf({ font: 'Segoe UI Variable Text', size: 13, weight: 500, italic: false });
    const w = ctx.measureText(top.item.name).width + 20, x = top.x + top.size / 2;
    surface(ctx, s, { x: x - w / 2, y: top.y - 36, w, h: 26 }, { type: 'glass', blur: 20, tint: '$surface' }, null, 8, base);
    label(ctx, s, top.item.name, x, top.y - 23, 13, paint(s, '$text'), 'center', 500);
  }
}

// --------------------------------------------------------------------- Start

export function paintStart(ctx: Ctx, s: Scene, base: DOMMatrix) {
  const m = s.theme.start;
  const plain = stock(s), own = m.mode !== 'windows';
  const fg: Color = own ? m.text ?? '$text' : plain.text;
  const layout = m.mode === 'replacement' ? m.layout : 'grid';
  const free = workArea(s);
  if (layout === 'radial') { radial(ctx, s, m, fg, base); return; }
  if (layout === 'launchpad') {
    surface(ctx, s, { x: 0, y: 0, w: s.w, h: s.h }, m.background, null, 0, base);
    searchField(ctx, s, { x: s.w / 2 - 170, y: s.h * 0.09, w: 340, h: 38 }, fg, 19);
    const cols = Math.max(3, m.columns), size = m.iconSize * 1.7, cw = Math.min(190, (s.w * 0.86) / cols), rows = Math.ceil(SAMPLE_APPS.length / cols), ch = size + 62;
    grid(ctx, s, appsOf(m), { x: (s.w - cw * cols) / 2, y: s.h * 0.5 - (rows * ch) / 2 + 20, w: cw * cols, h: rows * ch }, cols, size, fg, 14);
    return;
  }
  const w = Math.min(free.w - 24, own ? m.width : 640), wanted = own ? m.height : 700;
  const spotlight = layout === 'spotlight', h = Math.min(free.h - 24, spotlight ? Math.min(wanted, 420) : wanted);
  const middle = { x: free.x + (free.w - w) / 2, y: free.y + (free.h - h) / 2 }, end = { x: free.x + free.w - w - 12, y: free.y + free.h - h - 12 };
  const x0 = s.theme.taskbar.alignment === 'left' ? free.x + 12 : middle.x;
  // It opens beside whatever holds the Start button.
  const edge = s.theme.dock.enabled && s.theme.dock.replaceTaskbar ? s.theme.dock.edge : 'bottom';
  const spot = spotlight ? { x: middle.x, y: free.y + free.h / 6 } : edge === 'top' ? { x: x0, y: free.y + 12 } : edge === 'left' ? { x: free.x + 12, y: middle.y } : edge === 'right' ? { x: end.x, y: middle.y } : { x: x0, y: end.y };
  const b: Box = { ...spot, w, h };
  surface(ctx, s, b, own ? m.background : plain.fill, own ? m.border : { color: plain.dark ? '#FFFFFF22' : '#00000018', width: 1 }, own ? m.radius : 9, base, 34);
  const pad = 28;
  let y = b.y + pad;
  if (spotlight) {
    paintIcon(ctx, 'search', b.x + pad, y, 24, paint(s, fg));
    label(ctx, s, 'What are you looking for?', b.x + pad + 40, y + 12, 20, paint(s, fg, 0.6));
    list(ctx, s, appsOf(m), { x: b.x + 16, y: y + 46, w: b.w - 32, h: b.y + b.h - y - 58 }, m.iconSize, fg);
    return;
  }
  if (!own || m.showSearch) { searchField(ctx, s, { x: b.x + pad, y, w: b.w - pad * 2, h: 36 }, fg, own ? Math.min(18, m.radius) : 5); y += 56; }
  const footer = !own || m.showUser || m.showPower ? 62 : 16;
  const area = { x: b.x + pad, y, w: b.w - pad * 2, h: b.y + b.h - y - footer };
  ctx.save(); ctx.beginPath(); ctx.rect(b.x, b.y, b.w, b.h - footer + 6); ctx.clip();
  if (layout === 'list') list(ctx, s, appsOf(m), area, m.iconSize, fg);
  else if (layout === 'tiles') {
    label(ctx, s, 'Pinned', area.x + 4, area.y + 6, 13, paint(s, fg), 'left', 600);
    tiles(ctx, s, appsOf(m), { ...area, y: area.y + 28, h: area.h - 28 }, Math.max(4, Math.min(8, m.columns)), m.radius);
  }
  else {
    const cols = own ? Math.max(3, m.columns) : 6, size = own ? m.iconSize : 32, ch = size + 44;
    const recent = !own || m.showRecent, rows = Math.max(1, Math.min(3, Math.floor((area.h - (recent ? 150 : 0)) / ch)));
    label(ctx, s, 'Pinned', area.x + 4, area.y + 6, 13, paint(s, fg), 'left', 600);
    grid(ctx, s, appsOf(m).slice(0, cols * rows), { ...area, y: area.y + 26, h: rows * ch }, cols, size, fg, 12);
    const ry = area.y + 26 + rows * ch + 18;
    if (recent && ry + 90 < area.y + area.h) {
      label(ctx, s, 'Recent', area.x + 4, ry, 13, paint(s, fg), 'left', 600);
      ['Holiday plans', 'Budget 2027', 'Cover sketch', 'Recipe ideas'].forEach((n, i) => {
        const x = area.x + (i % 2) * (area.w / 2), yy = ry + 24 + Math.floor(i / 2) * 46;
        if (yy + 34 > area.y + area.h + 8) return;
        paintIcon(ctx, 'file', x + 4, yy + 4, 24, paint(s, '$accent'));
        label(ctx, s, n, x + 40, yy + 9, 12, paint(s, fg), 'left', 500, area.w / 2 - 50); label(ctx, s, 'Yesterday', x + 40, yy + 26, 11, paint(s, fg, 0.6));
      });
    }
  }
  ctx.restore();
  if (footer > 20) {
    const fy = b.y + b.h - 31;
    ctx.fillStyle = paint(s, fg, 0.07); ctx.save(); ctx.clip(roundRect(b, own ? m.radius : 9)); ctx.fillRect(b.x, b.y + b.h - 62, b.w, 62); ctx.restore();
    if (!own || m.showUser) { ctx.fillStyle = paint(s, '$accent'); ctx.beginPath(); ctx.arc(b.x + pad + 16, fy, 16, 0, Math.PI * 2); ctx.fill(); label(ctx, s, 'S', b.x + pad + 16, fy, 14, '#fff', 'center', 600); label(ctx, s, 'Sam', b.x + pad + 44, fy, 13, paint(s, fg)); }
    if (!own || m.showPower) paintIcon(ctx, 'power', b.x + b.w - pad - 22, fy - 10, 20, paint(s, fg));
  }
}

const appsOf = (m: StartMenu) => [...m.pinned, ...SAMPLE_APPS.filter((a) => !m.pinned.some((p) => p.name === a.name))];

function searchField(ctx: Ctx, s: Scene, b: Box, fg: Color, radius: number) {
  ctx.fillStyle = paint(s, fg, 0.09); ctx.fill(roundRect(b, radius));
  paintIcon(ctx, 'search', b.x + 12, b.y + b.h / 2 - 8, 16, paint(s, fg, 0.75));
  label(ctx, s, 'Search', b.x + 38, b.y + b.h / 2, 13, paint(s, fg, 0.65));
}
function grid(ctx: Ctx, s: Scene, items: LaunchItem[], b: Box, cols: number, size: number, fg: Color, text: number) {
  const cw = b.w / cols, ch = size + 44;
  items.forEach((it, i) => {
    const x = b.x + cw * (i % cols), y = b.y + ch * Math.floor(i / cols);
    appIcon(ctx, s, it, x + (cw - size) / 2, y, size);
    label(ctx, s, it.name, x + cw / 2, y + size + 14, text, paint(s, fg), 'center', 400, cw - 8);
  });
}
function list(ctx: Ctx, s: Scene, items: LaunchItem[], b: Box, size: number, fg: Color) {
  const icon = Math.min(size, 36), rh = icon + 14;
  items.slice(0, Math.floor(b.h / rh)).forEach((it, i) => {
    const y = b.y + i * rh;
    if (i === 0) { ctx.fillStyle = paint(s, '$accent', 0.22); ctx.fill(roundRect({ x: b.x, y, w: b.w, h: rh }, 10)); }
    appIcon(ctx, s, it, b.x + 12, y + 7, icon); label(ctx, s, it.name, b.x + icon + 28, y + rh / 2, 14, paint(s, fg), 'left', i ? 400 : 600, b.w - icon - 40);
  });
}
/** Mixed sizes packed into the first free place, coloured between the two
 *  accents. The same pattern as the engine's `start/scene.rs`. */
function tiles(ctx: Ctx, s: Scene, items: LaunchItem[], b: Box, cols: number, radius: number) {
  const gap = 8, unit = (b.w + gap) / cols, taken = new Set<string>(), pal = s.theme.palette;
  const cells = (x: number, y: number, w: number, h: number) => Array.from({ length: w * h }, (_, i) => `${x + (i % w)},${y + Math.floor(i / w)}`);
  ctx.save(); ctx.beginPath(); ctx.rect(b.x, b.y, b.w, b.h); ctx.clip();
  items.forEach((it, n) => {
    const [tw, th] = n % 11 === 0 ? [2, 2] : n % 11 === 3 || n % 11 === 8 ? [2, 1] : [1, 1];
    let x = 0, y = 0;
    while (x + tw > cols || cells(x, y, tw, th).some((c) => taken.has(c))) { x++; if (x + tw > cols) { x = 0; y++; } }
    cells(x, y, tw, th).forEach((c) => taken.add(c));
    const t = { x: b.x + x * unit, y: b.y + y * unit, w: tw * unit - gap, h: th * unit - gap };
    if (t.y > b.y + b.h) return;
    const base = mix(resolve(pal, '$accent'), resolve(pal, '$accent2'), [0, 0.7, 0.35, 1, 0.15, 0.55, 0.85][n % 7]), deep = mix(base, resolve(pal, '$bg'), 0.35);
    const g = ctx.createLinearGradient(t.x + t.w * 0.33, t.y, t.x + t.w * 0.67, t.y + t.h);
    g.addColorStop(0, css(base)); g.addColorStop(1, css(deep));
    ctx.fillStyle = g; ctx.fill(roundRect(t, Math.min(radius * 0.6, t.h * 0.22)));
    const named = t.h > 90 || t.w > t.h * 1.5, icon = t.h * (t.h > 120 ? 0.4 : 0.46);
    appIcon(ctx, s, it, t.x + (t.w - icon) / 2, t.y + (t.h - icon) / 2 - (named ? 8 : 0), icon);
    const light = (0.2126 * deep.r + 0.7152 * deep.g + 0.0722 * deep.b) / 255 > 0.6;
    if (named) label(ctx, s, it.name, t.x + 10, t.y + t.h - 16, 12.5, light ? '#101018' : '#FFFFFF', 'left', 500, t.w - 20);
  });
  ctx.restore();
}
function radial(ctx: Ctx, s: Scene, m: StartMenu, fg: Color, base: DOMMatrix) {
  const cx = s.w / 2, cy = s.h / 2, items = appsOf(m).slice(0, 8), r = Math.min(s.h * 0.4, m.width / 2);
  const ring = new Path2D(); ring.arc(cx, cy, r, 0, Math.PI * 2); ring.arc(cx, cy, r * 0.36, 0, Math.PI * 2, true);
  fillPath(ctx, s, m.background, { x: cx - r, y: cy - r, w: r * 2, h: r * 2 }, ring, base);
  if (m.border) { ctx.strokeStyle = paint(s, m.border.color); ctx.lineWidth = m.border.width; ctx.stroke(ring); }
  items.forEach((it, i) => { const a = (i / items.length) * Math.PI * 2 - Math.PI / 2, x = cx + Math.cos(a) * r * 0.69, y = cy + Math.sin(a) * r * 0.69; appIcon(ctx, s, it, x - m.iconSize / 2, y - m.iconSize / 2 - 6, m.iconSize); label(ctx, s, it.name, x, y + m.iconSize / 2 + 8, 12, paint(s, fg), 'center'); });
}

// ------------------------------------------------------------- desktop icons

export function paintDesktopIcons(ctx: Ctx, s: Scene) {
  const size = s.theme.icons.desktopSize ?? 48, step = size + 44;
  const list: [IconName, string][] = [['monitor', 'This PC'], ['trash', 'Recycle Bin'], ['folder', 'Projects']];
  list.forEach(([icon, name], i) => {
    const x = 12, y = 14 + i * step;
    ctx.save(); ctx.shadowColor = 'rgba(0,0,0,.6)'; ctx.shadowBlur = 4 * s.px;
    paintIcon(ctx, icon, x + 38 - size * 0.4, y, size * 0.8, '#fff', 1.5);
    label(ctx, s, name, x + 38, y + size * 0.8 + 14, 12, '#fff', 'center', 400, 84);
    ctx.restore();
  });
}
