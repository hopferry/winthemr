// Whole-theme moves: palettes, "Surprise me", and the Easy sliders.
import type { Content, LaunchPreset } from '$lib/backend';
import { clone, newSlot, type Fill, type Theme, type Wallpaper, type Widget } from '$lib/model';
import { contrast, mix as mixed, parseHex, paletteFrom, resolve, toHex, toHsv, fromHsv } from '$lib/render/color';

export const PALETTES: { name: string; dark: boolean; colors: Record<string, string> }[] = [
  ['Ember', true, '#FF6B3D', '#FFC24B', '#170D0B', '#2B1814CC', '#FFF3EA', '#C9A596'], ['Lagoon', true, '#1FD1C1', '#5AA9FF', '#071518', '#0F272BCC', '#E9FFFC', '#8FB8B8'],
  ['Moss', true, '#8FD14F', '#F2E85C', '#0E150C', '#1C2918CC', '#F4FBEA', '#A5B596'], ['Berry', true, '#FF4F8B', '#FFB199', '#190A13', '#301426CC', '#FFEFF5', '#CB9CB2'],
  ['Deep space', true, '#7C8CFF', '#4FE3FF', '#080A16', '#141934CC', '#F0F2FF', '#9AA3C9'], ['Graphite', true, '#F2F2F0', '#9BA3A8', '#101112', '#1F2123CC', '#F7F7F5', '#A3A7A8'],
  ['Paper', false, '#E5482D', '#F0A202', '#F6F1E7', '#FFFDF8D9', '#27211A', '#74695B'], ['Seaside', false, '#1277D3', '#00A896', '#E8F2F7', '#FFFFFFD9', '#10283A', '#4E6A7C'],
  ['Meadow', false, '#2E8B47', '#E2A400', '#EDF4E4', '#FFFFFFD9', '#17301D', '#566B57'], ['Sherbet', false, '#E0457B', '#FF8A3C', '#FFF0F0', '#FFFFFFD9', '#3A1526', '#80596A'],
  ['Cobalt', false, '#2F4BFF', '#FF5C39', '#ECEEF7', '#FFFFFFD9', '#121734', '#555C7D'], ['Slate', false, '#30363B', '#7A858C', '#E6E9EA', '#FFFFFFD9', '#15191C', '#59636A'],
].map(([name, dark, accent, accent2, bg, surface, text, muted]) => ({ name, dark, colors: { accent, accent2, bg, surface, text, muted } })) as never;

export const isDark = (t: Pick<Theme, 'palette'>) => toHsv(resolve(t.palette, '$bg')).v < 0.5;

export type Part = 'wallpaper' | 'colours' | 'widgets' | 'pointer' | 'launch';
export const PARTS: { id: Part; label: string }[] = [{ id: 'wallpaper', label: 'Wallpaper' }, { id: 'colours', label: 'Colours' }, { id: 'widgets', label: 'Widgets' }, { id: 'launch', label: 'Dock and taskbar' }, { id: 'pointer', label: 'Pointer' }];

const pickFrom = <T>(list: T[], rnd: () => number): T | undefined => list[Math.floor(rnd() * list.length)];
const isScene = (w: Wallpaper) => w.type === 'shader' || w.type === 'particles' || w.type === 'gradient';

export function setWallpaper(t: Theme, w: Wallpaper) { t.wallpapers = [newSlot(clone(w))]; }
export function setLaunch(t: Theme, p: LaunchPreset) { if (p.taskbar) t.taskbar = clone(p.taskbar); if (p.start) t.start = clone(p.start); if (p.dock) t.dock = clone(p.dock); }
export function setPalette(t: Theme, colors: Record<string, string>, dark: boolean) {
  Object.assign(t.palette, colors);
  if (t.windows.accent !== null) t.windows.accent = '$accent';
  // With two sides these would be for both, unless Windows goes along.
  if (!t.dayNight?.on || t.dayNight.windows) t.windows.darkApps = t.windows.darkSystem = dark;
}

/**
 * A new look from parts that were made to work: colours come as whole
 * palettes, widgets as whole arrangements, and the wallpaper always follows
 * the colours, so chance can only pick between good things.
 */
export function surprise(from: Theme, content: Content, locked: Set<Part>, rnd: () => number = Math.random): Theme {
  const t = clone(from);
  // Its night side belonged to what it was before.
  t.dayNight = null;
  if (!locked.has('colours')) {
    const theme = rnd() < 0.5 ? pickFrom(content.themes, rnd) : undefined;
    if (theme) setPalette(t, theme.palette, isDark(theme)); else { const p = pickFrom(PALETTES, rnd)!; setPalette(t, p.colors, p.dark); }
  }
  if (!locked.has('wallpaper')) {
    const scenes = content.wallpapers.filter((w) => isScene(w.wallpaper));
    const w = pickFrom(scenes.length ? scenes : content.wallpapers, rnd);
    if (w) setWallpaper(t, recoloured(w.wallpaper));
  }
  if (!locked.has('widgets')) { const donor = pickFrom(content.themes.filter((x) => x.widgets.length), rnd); if (donor) t.widgets = clone(donor.widgets); }
  if (!locked.has('launch')) { const p = pickFrom(content.launchers, rnd) ?? null; if (p) setLaunch(t, p); else { const d = pickFrom(content.themes, rnd); if (d) { t.dock = clone(d.dock); t.taskbar = clone(d.taskbar); t.start = clone(d.start); } } }
  if (!locked.has('pointer')) { const c = pickFrom(content.cursors, rnd); if (c) t.mouse.cursors = { builtin: c.id, fill: null, outline: null, files: {} }; const m = pickFrom(content.themes, rnd); if (m) { t.mouse.trail = clone(m.mouse.trail); t.mouse.click = clone(m.mouse.click); } }
  return legible(t);
}

/** Fixed colours in a preset would clash with a new palette; follow it instead. */
function recoloured(w: Wallpaper): Wallpaper {
  const c = clone(w);
  if (c.type === 'shader') c.colors = [];
  if (c.type === 'particles') { c.colors = ['$accent', '$accent2']; c.background = ['$bg']; }
  if (c.type === 'gradient') c.stops = ['$bg', '$accent', '$accent2'];
  return c;
}

/** Text must stay readable on the palette's own surfaces. */
export function legible<T extends Pick<Theme, 'palette'>>(t: T): T {
  const text = resolve(t.palette, '$text');
  if (Math.min(contrast(text, resolve(t.palette, '$bg')), contrast(text, { ...resolve(t.palette, '$surface'), a: 1 })) < 4.5) t.palette.text = isDark(t) ? '#FFFFFF' : '#14171A';
  return t;
}

export function recolour(t: Theme, accent: string, dark: boolean) { setPalette(t, paletteFrom(accent, dark), dark); }

// ------------------------------------------------------------- Easy sliders
// Each works on every part at once, scaled from the look as it was opened, so
// going back to 100% gives exactly what was there.

export interface Feel { round: number; glass: number; size: number; motion: number; quiet: number }
export const NEUTRAL: Feel = { round: 1, glass: 1, size: 1, motion: 1, quiet: 1 };

const eachFill = (w: Widget, fn: (f: Fill) => void) => w.layers.forEach((l) => { const c = l.content; if ('fill' in c) fn(c.fill); if ('face' in c) fn(c.face); });
const r1 = (n: number) => Math.round(n * 10) / 10;

export function applyFeel(t: Theme, base: Theme, f: Feel) {
  const round = (now: { radius: number }, was: number, grow = 16) => { now.radius = r1(f.round <= 1 ? was * f.round : was + (f.round - 1) * grow); };
  const glass = (now: Fill, was: Fill) => { if (now.type === 'glass' && was.type === 'glass') now.blur = r1(Math.min(100, was.blur * f.glass)); };
  round(t.taskbar, base.taskbar.radius); round(t.start, base.start.radius); round(t.dock, base.dock.radius);
  glass(t.taskbar.background, base.taskbar.background); glass(t.start.background, base.start.background); glass(t.dock.background, base.dock.background);
  t.dock.iconSize = r1(base.dock.iconSize * f.size);
  for (const w of t.widgets) {
    const was = base.widgets.find((b) => b.id === w.id);
    if (!was) continue;
    w.scale = Math.round(was.scale * f.size * 100) / 100;
    w.opacity = Math.round(Math.min(1, was.opacity * f.quiet) * 100) / 100;
    const fills: Fill[] = []; eachFill(was, (x) => fills.push(x));
    let i = 0; eachFill(w, (x) => { const b = fills[i++]; if (b) glass(x, b); });
    w.layers.forEach((l, n) => {
      const b = was.layers[n];
      if (!b) return;
      if (l.content.type === 'shape' && b.content.type === 'shape' && l.content.shape === 'rect') round(l.content, b.content.radius);
      if (l.animation && b.animation) l.animation.seconds = r1(b.animation.seconds / Math.max(0.1, f.motion));
    });
  }
  const now = t.wallpapers, then = base.wallpapers;
  now.forEach((s, i) => {
    const a = s.source, b = then[i]?.source;
    if (!b || a.type !== b.type) return;
    if (a.type === 'particles' && b.type === 'particles') a.speed = r1(b.speed * f.motion);
    if (a.type === 'video' && b.type === 'video') a.speed = r1(Math.max(0.1, b.speed * f.motion));
    if (a.type === 'shader' && b.type === 'shader' && 'speed' in b.params) a.params.speed = Math.round(b.params.speed * f.motion * 100) / 100;
  });
}

/** Colours for a page that dresses like the theme, always readable. */
export function dress(t: Theme): { bg: string; ink: string; soft: string; key: string; onKey: string } {
  const bg = { ...resolve(t.palette, '$bg'), a: 1 }, dark = toHsv(bg).v < 0.5;
  const white = parseHex('#FFFFFF')!, black = parseHex('#14171A')!;
  let ink = { ...resolve(t.palette, '$text'), a: 1 };
  if (contrast(ink, bg) < 7) ink = contrast(white, bg) > contrast(black, bg) ? white : black;
  let soft = { ...resolve(t.palette, '$muted'), a: 1 };
  if (contrast(soft, bg) < 4.6) soft = ink;
  let key = { ...resolve(t.palette, '$accent'), a: 1 };
  // A button must stand out from the page it sits on.
  if (contrast(key, bg) < 2.2) { const h = toHsv(key); key = fromHsv({ ...h, v: dark ? Math.max(0.85, h.v) : Math.min(0.5, h.v) }); }
  if (contrast(key, bg) < 2.2) key = ink;
  // A middling colour suits neither label, so it moves until one can be read.
  const on = contrast(white, key) >= 4.5 || contrast(white, key) > contrast(black, key) ? white : black;
  for (let i = 0; i < 40 && contrast(on, key) < 4.6; i++) key = { ...mixed(key, on === white ? black : white, 0.03), a: 1 };
  return { bg: toHex(bg), ink: toHex(ink), soft: toHex(soft), key: toHex(key), onKey: toHex(on) };
}
