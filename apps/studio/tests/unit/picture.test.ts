import { describe, expect, it } from 'vitest';
import { contrast, resolve } from '$lib/render/color';
import { apart, hueOf, nameOf, setsFrom, type ColourSet } from '$lib/theme/picture';

/** A made-up picture: colours and how many pixels each of them gets. */
const picture = (...parts: [string, number][]) => parts.flatMap(([hex, n]) => Array.from({ length: n }, () => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).concat(255)).flat());
const first = (...parts: [string, number][]) => setsFrom(picture(...parts))[0];
const readable = (s: ColourSet) => {
  const c = (k: string) => ({ ...resolve(s.colors, `$${k}`), a: 1 });
  for (const on of ['bg', 'surface']) { expect(contrast(c('text'), c(on)), `${s.name}: text on ${on}`).toBeGreaterThanOrEqual(4.5); expect(contrast(c('muted'), c(on)), `${s.name}: muted on ${on}`).toBeGreaterThanOrEqual(4.5); }
  expect(contrast(c('accent'), c('bg')), `${s.name}: accent`).toBeGreaterThanOrEqual(2.95);
};

describe('colours from a picture', () => {
  it('takes both colours of a picture with two', () => {
    const s = first(['#0B3D91', 700], ['#F28C28', 300]);
    expect(s.dark).toBe(true);
    const hues = [hueOf(s.colors.accent).h, hueOf(s.colors.accent2).h];
    for (const want of ['#0B3D91', '#F28C28']) expect(Math.min(...hues.map((h) => apart(h, hueOf(want).h)))).toBeLessThan(12);
    expect(apart(hueOf(s.colors.bg).h, hueOf('#0B3D91').h)).toBeLessThan(15);
  });
  it('keeps a grey picture grey', () => {
    for (const s of setsFrom(picture(['#202020', 400], ['#7A7A7A', 300], ['#D0D0D0', 200]))) for (const [k, c] of Object.entries(s.colors)) expect(hueOf(c.slice(0, 7)).c, `${s.name} ${k}`).toBeLessThan(0.02);
  });
  it('finds one small bright spot, but not a few stray pixels', () => {
    expect(apart(hueOf(first(['#8C8C8C', 9900], ['#E3202B', 100]).colors.accent).h, hueOf('#E3202B').h)).toBeLessThan(10);
    expect(hueOf(first(['#8C8C8C', 9995], ['#E3202B', 5]).colors.accent).c).toBeLessThan(0.02);
  });
  it('makes a light set for a light picture, and looks past near-black and near-white', () => {
    const s = first(['#FDFDF8', 800], ['#050308', 100], ['#3FA34D', 100]);
    expect(s.dark).toBe(false);
    expect(apart(hueOf(s.colors.accent).h, hueOf('#3FA34D').h)).toBeLessThan(10);
  });
  it('gives whole, different sets that can be read, whatever the picture', () => {
    const pictures = [picture(['#0B3D91', 1]), picture(['#FFFFFF', 9]), picture(['#000000', 9]), picture(['#FFE600', 9]), picture(['#C3CBD0', 60], ['#BAC4CC', 40]), picture(['#808080', 5]), picture(['#FF00FF', 5], ['#00FF00', 5], ['#0000FF', 5]), picture(['#6E7B4B', 50], ['#9A6F3F', 30], ['#2B2A1F', 20])];
    for (const p of pictures) {
      const sets = setsFrom(p);
      expect(sets.length).toBeGreaterThan(0);
      expect(sets[0].name).toBe('Closest');
      expect(new Set(sets.map((s) => JSON.stringify(s.colors))).size).toBe(sets.length);
      for (const s of sets) {
        expect(Object.keys(s.colors).sort()).toEqual(['accent', 'accent2', 'bg', 'muted', 'surface', 'text']);
        readable(s);
        const [a, b] = [hueOf(s.colors.accent), hueOf(s.colors.accent2)];
        if (a.c > 0.02) expect(apart(a.h, b.h), `${s.name} ${s.colors.accent} ${s.colors.accent2}`).toBeGreaterThanOrEqual(40);
      }
    }
  });
  it('ignores what cannot be seen', () => {
    expect(setsFrom([255, 0, 0, 0, 0, 255, 0, 20])).toEqual([]);
    expect(setsFrom([])).toEqual([]);
    const half = [...picture(['#1277D3', 10]), ...Array.from({ length: 90 }, () => [255, 0, 0, 0]).flat()];
    expect(apart(hueOf(setsFrom(half)[0].colors.accent).h, hueOf('#1277D3').h)).toBeLessThan(10);
  });
});

it('names a look after its file, unless a machine named it', () => {
  expect(['lake_in-autumn', 'IMG_2034', 'DSC00012', '20240611_184512', '3f2a77c0-11de-4a', 'Screenshot (4)', '', 'Cafe 5', 'a very long name of a picture that somebody found'].map(nameOf))
    .toEqual(['Lake in autumn', 'My picture', 'My picture', 'My picture', 'My picture', 'My picture', 'My picture', 'Cafe 5', 'A very long name of a picture']);
});
