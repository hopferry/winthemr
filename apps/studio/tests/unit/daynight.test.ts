// One look with two sides: merging, turning over and back, and what the new side looks like.
import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, test } from 'vitest';
import { clone, completeTheme, defaultOf, newSlot, type DayNight, type Scene, type Theme } from '$lib/model';
import { contrast, resolve, type Rgba } from '$lib/render/color';
import { closedAt, giveSides, openedAt, sideOf } from '$lib/theme/daynight';
import { asks, changes } from '$lib/theme/explain';
import { isDark, PALETTES, setPalette, surprise } from '$lib/theme/mix';

const folder = new URL('../../../../content/themes/', import.meta.url);
const themes = readdirSync(folder).filter((f) => f.endsWith('.json')).map((f) => completeTheme(JSON.parse(readFileSync(new URL(f, folder), 'utf8'))).value);
const solid = (c: Rgba) => ({ ...c, a: 1 });

function two(over: Partial<DayNight> = {}): Theme {
  const t = defaultOf<Theme>('Theme');
  Object.assign(t.palette, { bg: '#F4F4F0', text: '#111111' });
  t.wallpapers = [newSlot({ type: 'color', color: '$bg' })];
  t.dayNight = { ...defaultOf<DayNight>('DayNight'), on: true, other: { palette: { bg: '#101010', text: '#EEEEEE' }, wallpapers: [], dim: 0.35 }, ...over };
  return t;
}

describe('sides', () => {
  test('the other side only changes what it names', () => {
    const t = two(), night = sideOf(t, true), day = sideOf(t, false);
    expect(day.palette).toEqual(t.palette);
    expect(night.palette).toEqual({ ...t.palette, bg: '#101010', text: '#EEEEEE' });
    expect([day.wallpapers[0].dim, night.wallpapers[0].dim]).toEqual([0, 0.35]);
    expect([day.windows.darkApps, night.windows.darkApps, day.dayNight]).toEqual([false, true, null]);
    // Told the other way round it is still the same two pictures.
    const back = two({ main: 'night' });
    expect(sideOf(back, true).palette).toEqual(back.palette);
    expect(sideOf(back, false).palette.bg).toBe('#101010');
    expect(sideOf(two({ on: false }), true).palette.bg).toBe('#F4F4F0');
  });

  test('opening the other side and closing it again changes nothing', () => {
    const own = [newSlot({ type: 'color', color: '#000000' }), { ...newSlot({ type: 'color', color: '#111111' }, 1), dim: 0.2 }];
    const bare = two(); bare.wallpapers = [];
    for (const t of [two(), two({ main: 'night' }), bare, two({ other: { palette: {}, wallpapers: own, dim: 0 } }), two({ other: { palette: { bg: '#000000' }, wallpapers: [], dim: 0 } })]) {
      const open = openedAt(t), night = t.dayNight!.main === 'day';
      expect(open.dayNight!.main).toBe(night ? 'night' : 'day');
      expect({ ...open, dayNight: null }).toEqual(sideOf(t, night));
      if (t !== bare) expect(closedAt(open, t)).toEqual(t);
      expect(sideOf(closedAt(open, t), !night)).toEqual(sideOf(t, !night));
    }
  });

  test('a change made on one side stays there', () => {
    for (const dim of [0, 0.35]) {
      const home = two({ other: { palette: {}, wallpapers: [], dim } }), night = openedAt(home);
      setPalette(night, { ...night.palette, accent: '#FF0000' }, true);
      night.wallpapers[0].source = { type: 'color', color: '#000022' };
      const t = closedAt(night, home);
      expect(sideOf(t, false)).toEqual(sideOf(home, false));
      expect(sideOf(t, true).palette.accent).toBe('#FF0000');
      expect(t.dayNight!.other).toMatchObject({ wallpapers: [{ source: { color: '#000022' }, dim: 0 }], dim });
    }
  });

  test('everything else is the same on both, names of colours too', () => {
    const home = two(), night = openedAt(home);
    night.meta.name = 'Night owl'; night.palette.warm = '#FFAA00'; night.dayNight!.when = 'times';
    const t = closedAt(night, home);
    expect([t.meta.name, t.palette.warm, t.dayNight!.when, t.dayNight!.main]).toEqual(['Night owl', '#FFAA00', 'times', 'day']);
    const again = openedAt(t);
    delete again.palette.warm;
    expect('warm' in closedAt(again, t).palette).toBe(false);
  });

  test('a first wallpaper for the night leaves the day without one', () => {
    const home = two(); home.wallpapers = [];
    const night = openedAt(home); night.wallpapers.push(newSlot({ type: 'color', color: '#000022' }));
    const t = closedAt(night, home);
    expect([t.wallpapers.length, t.dayNight!.other.wallpapers.length]).toEqual([0, 1]);
  });
});

describe('a new night side', () => {
  const looks = [...themes, ...PALETTES.map((p) => { const t = defaultOf<Theme>('Theme'); t.meta.id = p.name; setPalette(t, p.colors, p.dark); return t; })];
  test.each(looks.map((t) => [t.meta.id, t] as const))('%s can be read on both sides', (_, look) => {
    const t = clone(look);
    giveSides(t);
    expect(sideOf(t, false).palette).toMatchObject(look.palette);
    // The panels keep their colour by day, and can be read at night.
    for (const part of ['taskbar', 'start', 'dock'] as const) {
      const fill = (x: Theme) => { const f = x[part].background; return f.type === 'solid' ? resolve(x.palette, f.color) : null; }, at = fill(sideOf(t, true));
      expect(fill(sideOf(t, false))).toEqual(fill(look));
      if (at) expect(contrast(resolve(sideOf(t, true).palette, '$text'), solid(at))).toBeGreaterThan(4.4);
    }
    const night = sideOf(t, true), text = resolve(night.palette, '$text'), bg = solid(resolve(look.palette, '$bg')), k = 1 - t.dayNight!.other.dim;
    expect(isDark(night)).toBe(true);
    expect(night.windows.darkSystem).toBe(true);
    // On its own surfaces, and on the picture of the day made darker.
    for (const under of [resolve(night.palette, '$bg'), solid(resolve(night.palette, '$surface')), { r: bg.r * k, g: bg.g * k, b: bg.b * k, a: 1 }]) expect(contrast(text, under)).toBeGreaterThan(isDark(look) ? 4 : 4.5);
    expect(t.dayNight!.other.dim).toBeGreaterThanOrEqual(0.35);
  });
  test('switching off and on again keeps what was made', () => {
    const t = two({ on: false });
    giveSides(t);
    expect(t.dayNight).toEqual(two().dayNight);
  });
  test('a surprise starts with one side again', () => {
    expect(surprise(two(), { themes, widgets: [], wallpapers: [], launchers: [], cursors: [] } as never, new Set()).dayNight).toBeNull();
  });
});

describe('the import screen', () => {
  const hidden = (on: boolean) => { const scene = { ...defaultOf<Scene>('Scene'), type: 'scene' as const, script: 'fn start() {}', permissions: ['network'] }; return two({ on, other: { palette: {}, wallpapers: [newSlot(scene as never)], dim: 0 } }); };
  test('says that a look changes, and what is on its other side', () => {
    expect(changes(two()).find((c) => c.title === 'Day and night')?.detail).toBe('other colours at night, with the sun where you are. Windows goes light and dark with it');
    expect(changes(two({ when: 'times', main: 'night', windows: false })).find((c) => c.title === 'Day and night')?.detail).toBe('other colours by day, from 07:00');
    expect(changes(hidden(true)).some((c) => c.title === 'Living wallpaper')).toBe(true);
    expect(changes(defaultOf<Theme>('Theme')).some((c) => c.title === 'Day and night')).toBe(false);
  });
  // One click would switch it on.
  test.each([true, false])('asks about scripts there, switched on: %s', (on) => expect(asks(hidden(on))[0].detail).toContain('go online'));
});
