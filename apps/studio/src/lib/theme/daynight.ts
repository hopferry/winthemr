// One look with two sides. The theme itself is one of them; `dayNight.other`
// only holds what is different on the other one.
import { clone, defaultOf, type DayNight, type MainSide, type OtherSide, type Theme, type WallpaperSlot } from '$lib/model';
import { contrast, luminance, paletteFrom, parseHex, resolve, toHex, type Rgba } from '$lib/render/color';
import { isDark, legible } from './mix';

export const opposite = (s: MainSide): MainSide => (s === 'day' ? 'night' : 'day');
/** Two dark glasses in front of each other. */
const both = (a: number, b: number) => a + b - a * b;

/** The look as it is by day or by night, as `Theme::side` in crates/theme decides it. */
export function sideOf(theme: Theme, night: boolean): Theme {
  const t = clone(theme), d = t.dayNight;
  t.dayNight = null;
  if (!d?.on) return t;
  const other = night !== (d.main === 'night');
  if (other) {
    Object.assign(t.palette, d.other.palette);
    if (d.other.wallpapers.length) t.wallpapers = d.other.wallpapers;
    for (const s of t.wallpapers) s.dim = both(s.dim, d.other.dim);
  }
  if (d.windows) {
    const dark = isDark(t);
    t.windows.darkApps = other ? dark : (t.windows.darkApps ?? dark);
    t.windows.darkSystem = other ? dark : (t.windows.darkSystem ?? dark);
  }
  return t;
}

/** The other side of a look as a theme of its own, so that every panel can change it. */
export function openedAt(home: Theme): Theme {
  const d = home.dayNight!, main = opposite(d.main);
  return { ...sideOf(home, main === 'night'), dayNight: { ...clone(d), main } };
}
/** The whole look again, after its other side was changed. Colours and wallpapers belong to that side, the rest to both. */
export function closedAt(view: Theme, home: Theme): Theme {
  const t = clone(view), d = t.dayNight!, names = home.palette;
  const palette = Object.fromEntries(Object.entries(t.palette).filter(([k, v]) => k in names && names[k] !== v));
  // Colours by name are on both sides, so that whatever uses them finds them.
  t.palette = Object.fromEntries(Object.entries(t.palette).map(([k, v]) => [k, names[k] ?? v]));
  d.other = { palette, ...differs(home.wallpapers, t.wallpapers) };
  d.main = home.dayNight!.main;
  t.wallpapers = clone(home.wallpapers);
  if (d.windows) Object.assign(t.windows, { darkApps: home.windows.darkApps, darkSystem: home.windows.darkSystem });
  return t;
}

/** How the wallpapers of one side differ from the other's: not at all, only darker, or different ones. */
function differs(main: WallpaperSlot[], other: WallpaperSlot[]): Pick<OtherSide, 'wallpapers' | 'dim'> {
  const bare = (w: WallpaperSlot[]) => JSON.stringify(w.map((s) => ({ ...s, dim: 0 })));
  const dim = other[0]?.dim ?? 0, even = other.every((s) => s.dim === dim);
  if (!other.length) return { wallpapers: [], dim: 0 };
  if (bare(main) === bare(other)) {
    if (main.every((s, i) => s.dim === other[i].dim)) return { wallpapers: [], dim: 0 };
    if (even && main.every((s) => s.dim === 0)) return { wallpapers: [], dim };
  }
  return even ? { wallpapers: other.map((s) => ({ ...clone(s), dim: 0 })), dim } : { wallpapers: clone(other), dim: 0 };
}

const solid = (c: Rgba): Rgba => ({ ...c, a: 1 });
/**
 * A night side that suits the look: dark colours around the same accents, and
 * the wallpaper dark enough to read on. A look that is dark already keeps its colours.
 */
export function nightOf(t: Theme): OtherSide {
  if (isDark(t)) return { palette: {}, wallpapers: [], dim: DIM };
  const { accent, accent2 } = t.palette, night: Record<string, string> = legible({ palette: { ...paletteFrom(accent, true), accent2: accent2 ?? accent } as Record<string, string> }).palette;
  // The background of a light look has about the colour of its picture.
  const bg = solid(resolve(t.palette, '$bg')), text = parseHex(night.text)!;
  let dim = DIM;
  const shown = () => ({ r: bg.r * (1 - dim), g: bg.g * (1 - dim), b: bg.b * (1 - dim), a: 1 });
  while (dim < 0.7 && contrast(text, shown()) < 4.6) dim = Math.round((dim + 0.05) * 100) / 100;
  return { palette: Object.fromEntries(Object.entries(night).filter(([k, v]) => t.palette[k] !== v)), wallpapers: [], dim };
}
const DIM = 0.35;

/**
 * A light panel with a colour of its own would stay light behind the pale text
 * of the night. It gets a name in the palette, so that each side has its own.
 */
function namePanels(t: Theme, night: Record<string, string>) {
  const dark = parseHex(night.surface ?? '');
  if (!dark) return;
  for (const part of ['taskbar', 'start', 'dock'] as const) {
    const fill = t[part].background, own = fill.type === 'solid' ? parseHex(fill.color) : null;
    if (fill.type !== 'solid' || !own || luminance(own) < 0.3 || part in t.palette) continue;
    t.palette[part] = fill.color;
    night[part] = toHex({ ...dark, a: own.a });
    fill.color = `$${part}`;
  }
}

/** Switches the two sides on. The first time the new side is made up. */
export function giveSides(t: Theme) {
  if (!t.dayNight) {
    const other = nightOf(t);
    if (!isDark(t)) namePanels(t, other.palette);
    t.dayNight = { ...defaultOf<DayNight>('DayNight'), other };
  }
  t.dayNight.on = true;
}
