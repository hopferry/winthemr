// Colours that go with a picture. Everything is measured in OKLab, where equal
// steps look equally big, and nothing here knows where the pixels come from.
import { contrast, parseHex, resolve, toHex, type Rgba } from '$lib/render/color';
import { legible } from './mix';

export interface ColourSet { name: 'Closest' | 'Calm' | 'Bright' | 'Contrast'; dark: boolean; colors: Record<string, string> }
/** Lightness 0..1, colourfulness 0..0.32, hue in degrees. */
interface Lch { l: number; c: number; h: number }
/** Pixels that look alike, and how much of the picture they cover. */
interface Group { l: number; a: number; b: number; share: number }

const linear = (v: number) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const curved = (v: number) => 255 * (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);

function toLab(r: number, g: number, b: number): [number, number, number] {
  const R = linear(r), G = linear(g), B = linear(b);
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B), m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B), s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
function toRgb({ l, c, h }: Lch): Rgba {
  const a = c * Math.cos((h * Math.PI) / 180), b = c * Math.sin((h * Math.PI) / 180);
  const L = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3, M = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3, S = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return { r: curved(4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S), g: curved(-1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S), b: curved(-0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S), a: 1 };
}
/** What a screen can show: a colour that is too strong gets paler, and keeps its hue. */
function onScreen(x: Lch): Rgba {
  let c = x.c, rgb = toRgb(x);
  while (c > 0 && [rgb.r, rgb.g, rgb.b].some((v) => !(v >= -0.5 && v <= 255.5))) rgb = toRgb({ ...x, c: (c -= 0.004) });
  return rgb;
}
const lch = (g: { l: number; a: number; b: number }): Lch => ({ l: g.l, c: Math.hypot(g.a, g.b), h: ((Math.atan2(g.b, g.a) * 180) / Math.PI + 360) % 360 });
/** Degrees between two hues, 0..180. */
export const apart = (a: number, b: number) => Math.abs(((a - b + 540) % 360) - 180);
export const hueOf = (hex: string) => { const { r, g, b } = parseHex(hex)!, [l, a, bb] = toLab(r, g, b); return lch({ l, a, b: bb }); };

/** Alike enough to be one colour: shades of a hue count as one, other hues do not. */
const ALIKE = 0.075;
/** Below this nobody would call it a colour. */
const GREY = 0.03;
/** A spot must cover this much, or a few stray pixels would dress the whole PC. */
const LEAST = 0.0015;
/** Hues closer than this look like a mistake next to each other. */
const APART = 45;

function groups(pixels: ArrayLike<number>): Group[] {
  // Equal pixels first, which makes a picture of any kind cheap.
  const bins = new Map<number, [n: number, r: number, g: number, b: number]>();
  let all = 0;
  for (let i = 0; i + 3 < pixels.length; i += 4) {
    if (pixels[i + 3] < 128) continue; // What cannot be seen has no colour.
    const [r, g, b] = [pixels[i], pixels[i + 1], pixels[i + 2]], key = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3), bin = bins.get(key);
    if (bin) { bin[0]++; bin[1] += r; bin[2] += g; bin[3] += b; } else bins.set(key, [1, r, g, b]);
    all++;
  }
  const out: Group[] = [];
  for (const [n, r, g, b] of [...bins.values()].sort((x, y) => y[0] - x[0])) {
    const [l, a, bb] = toLab(r / n, g / n, b / n), share = n / all;
    const near = out.find((o) => Math.hypot((o.l - l) * 0.4, o.a - a, o.b - bb) < ALIKE);
    if (!near) { out.push({ l, a, b: bb, share }); continue; }
    const k = share / (near.share += share);
    near.l += (l - near.l) * k; near.a += (a - near.a) * k; near.b += (bb - near.b) * k;
  }
  return out;
}

/** Moves a colour away from what is behind it until it stands out enough. */
function standOut(x: Lch, behind: Rgba, ratio: number, dark: boolean): Lch {
  let l = x.l;
  while (contrast(onScreen({ ...x, l }), behind) < ratio && l > 0 && l < 1) l += dark ? 0.01 : -0.01;
  return { ...x, l: Math.min(1, Math.max(0, l)) };
}
const clamp = (v: number, least: number, most: number) => Math.min(most, Math.max(least, v));

function build(name: ColourSet['name'], dark: boolean, main: Lch, accent: Lch, second: Lch, stands = 3): ColourSet {
  const bg = onScreen(main), hex = (x: Lch) => toHex(onScreen(x)), faint = Math.min(main.c, 0.012);
  const colors: Record<string, string> = {
    accent: hex(standOut(accent, bg, stands, dark)), accent2: hex(standOut(second, bg, stands, dark)), bg: toHex(bg),
    surface: `${hex({ ...main, l: dark ? main.l + 0.06 : Math.min(0.99, main.l + 0.05) })}${dark ? 'CC' : 'D9'}`,
    text: hex({ l: dark ? 0.97 : 0.24, c: faint, h: main.h }),
  };
  // Quiet text has to work on both, so it is measured on the harder one.
  const text = resolve(colors, '$text'), harder = [bg, { ...resolve(colors, '$surface'), a: 1 }].sort((x, y) => contrast(x, text) - contrast(y, text))[0];
  colors.muted = hex(standOut({ l: dark ? 0.76 : 0.48, c: Math.min(main.c, 0.03), h: main.h }, harder, 4.6, dark));
  return { name, dark, colors: legible({ palette: colors }).palette };
}

/** Up to four whole sets of colours, the one closest to the picture first. */
export function setsFrom(pixels: ArrayLike<number>): ColourSet[] {
  const found = groups(pixels);
  if (!found.length) return [];
  const dark = found.reduce((n, g) => n + g.l * g.share, 0) < 0.62;
  const most = found.reduce((a, b) => (b.share > a.share ? b : a)), main = lch(most);
  /** The background: the picture's main tone, light or dark enough for text. */
  const ground = (tint: number, deep = false): Lch => ({ l: deep ? (dark ? 0.15 : 0.97) : dark ? clamp(main.l, 0.17, 0.36) : clamp(main.l, 0.86, 0.96), c: Math.min(main.c * tint, dark ? 0.06 : 0.035), h: main.h });

  // Near-black and near-white have a hue too, but nobody sees it.
  const seen = found.map((g) => ({ ...lch(g), share: g.share })).filter((g) => g.c >= GREY && g.share >= LEAST && g.l > 0.2 && g.l < 0.96);
  const best = (score: (g: (typeof seen)[number]) => number, from = seen) => from.toSorted((a, b) => score(b) - score(a))[0];
  // A dull main tone is the background already; as the accent it would hide the
  // aurora in front of a night sky.
  const lively = main.c < 0.1 ? seen.filter((g) => g.h !== main.h) : seen;
  const colourful = best((g) => g.share * g.c, lively) ?? seen[0];
  const sets: ColourSet[] = [];
  if (!colourful) {
    // A grey picture stays grey, with no more tint than it has itself.
    const grey = (l: number): Lch => ({ l, c: Math.min(main.c, 0.012), h: main.h });
    const [a, b, c, d, e, f] = dark ? [0.86, 0.66, 0.74, 0.58, 0.97, 0.78] : [0.34, 0.54, 0.46, 0.6, 0.18, 0.42];
    sets.push(build('Closest', dark, ground(1), grey(a), grey(b)), build('Calm', dark, ground(1), grey(c), grey(d)), build('Bright', dark, ground(1), grey(e), grey(f)), build('Contrast', dark, ground(1, true), grey(e), grey(b), 5));
  } else {
    /** The next best colour that cannot be mistaken for the first, or a neighbour of it. */
    const partner = (first: Lch, score = (g: (typeof seen)[number]) => g.share * g.c): Lch => best(score, seen.filter((g) => apart(g.h, first.h) >= APART)) ?? { l: first.l, c: first.c * 0.85, h: (first.h + 48) % 360 };
    const strong = best((g) => Math.sqrt(g.share) * g.c * g.c)!, far = best((g) => apart(g.h, colourful.h) * Math.sqrt(g.share) * g.c, seen.filter((g) => apart(g.h, colourful.h) >= 75)) ?? { ...colourful, h: (colourful.h + 180) % 360 };
    const calm = (x: Lch): Lch => ({ ...x, c: clamp(x.c * 0.55, 0.025, 0.07) }), bright = (x: Lch): Lch => ({ l: dark ? clamp(x.l, 0.7, 0.84) : clamp(x.l, 0.5, 0.62), c: Math.max(0.17, x.c * 1.3), h: x.h });
    sets.push(
      build('Closest', dark, ground(1), colourful, partner(colourful)), build('Calm', dark, ground(0.5), calm(colourful), calm(partner(colourful))),
      build('Bright', dark, ground(1), bright(strong), bright(partner(strong, (g) => Math.sqrt(g.share) * g.c * g.c))), build('Contrast', dark, ground(0.8, true), { ...far, c: Math.max(far.c, 0.1) }, colourful, 5),
    );
  }
  // Four names for the same colours would be no choice.
  return sets.filter((s, i) => !sets.slice(0, i).some((o) => ['accent', 'accent2', 'bg'].every((k) => alike(s.colors[k], o.colors[k]))));
}
function alike(a: string, b: string) { const [x, y] = [a, b].map((c) => { const { r, g, b } = parseHex(c)!; return toLab(r, g, b); }); return Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2]) < 0.045; }

/** Names that cameras, phones and screenshot tools make up. */
const MACHINE = /^(?:(?:img|dsc[nf]?|pxl|p|wp|gopr|dji|mvimg)?[\W_]*\d[\d\W_a-f]*|(?:image|images|photo|picture|screenshot|screen shot|wallpaper|untitled|download|bild|foto)[\W_\d]*)$/i;
export function nameOf(file: string): string {
  const text = file.replace(/[_\s.-]+/g, ' ').trim();
  if (!text || MACHINE.test(file.trim())) return 'My picture';
  const short = text.length > 32 ? text.slice(0, 32).replace(/\s+\S*$/, '') : text;
  return short[0].toUpperCase() + short.slice(1);
}
