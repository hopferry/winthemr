import { describe, expect, it } from 'vitest';
import { defaultOf, newWidget, type Theme } from '$lib/model';
import { contrast, fromHsv, parseHex, paletteFrom, resolve, toHex, toHsv } from '$lib/render/color';
import { moveTo, nearestAnchor, place, reanchor, ANCHORS } from '$lib/render/place';
import { swell, workArea } from '$lib/render/shell';
import { paramValues, shaderParams, toGlsl } from '$lib/render/shader';
import { encodeCur } from '$lib/render/cursors';
import { align, angleTo, bounds, resize, snap, spread } from '$lib/canvas/geometry';
import { dress } from '$lib/theme/mix';
import { History } from '$lib/state/history';
import { restack } from '$lib/state/doc.svelte';

describe('colour', () => {
  it('resolves like the engine', () => {
    expect(toHex(resolve({ a: '$b', b: '#112233' }, '$a'))).toBe('#112233');
    expect(resolve({ x: '$y', y: '$x' }, '$x').a).toBe(0);
    expect(toHex(parseHex('#1b1d2ecc')!)).toBe('#1B1D2ECC');
    expect(contrast(parseHex('#000')!, parseHex('#fff')!)).toBeCloseTo(21, 1);
  });
  it('survives a trip through HSV', () => { for (const c of ['#7C5CFF', '#0A141E', '#FFC24B', '#808080']) expect(toHex(fromHsv(toHsv(parseHex(c)!)))).toBe(c); });
  it('makes readable palettes from any colour', () => {
    for (let h = 0; h < 360; h += 30) for (const dark of [true, false]) {
      const p = paletteFrom(toHex(fromHsv({ h, s: 0.8, v: 0.9 })), dark);
      expect(contrast(parseHex(p.text)!, parseHex(p.bg)!)).toBeGreaterThan(9);
      expect(contrast(parseHex(p.muted)!, parseHex(p.bg)!)).toBeGreaterThan(4.5);
    }
  });
});

describe('taskbar', () => {
  it('icons grow near the pointer, but never into each other or past the bar', () => {
    expect(swell(0, 24, 40, 48, 1)).toBe(1);
    expect(swell(0, 24, 40, 48, 1.4)).toBe(1.4);
    expect(swell(200, 24, 40, 48, 1.6)).toBe(1);
    for (const size of [16, 24, 36]) for (const bar of [32, 40, 48]) for (const gap of [4, 16]) {
      const big = size * swell(0, size, size + gap, bar, 1.6);
      expect(big).toBeLessThanOrEqual(Math.max(size, Math.min(size + gap - 2, bar - 6)) + 1e-9);
    }
  });
});

describe('widget placing', () => {
  const s = { w: 1280, h: 720 };
  it('matches the engine test', () => {
    const w = newWidget({ anchor: 'bottomRight', x: -20, y: -30, width: 200, height: 100 });
    expect(place(w, s)).toMatchObject({ x: 1060, y: 590 });
    moveTo(w, s, 1000, 500);
    expect([w.x, w.y]).toEqual([-80, -120]);
  });
  it('stays put when the anchor changes', () => {
    const w = newWidget({ x: 333, y: 222, scale: 1.5 }), before = place(w, s);
    for (const a of ANCHORS) { reanchor(w, s, a); const b = place(w, s); expect(b.x).toBeCloseTo(before.x, 0); expect(b.y).toBeCloseTo(before.y, 0); }
    expect(nearestAnchor({ x: 1100, y: 10, w: 100, h: 50 }, s)).toBe('topRight');
  });
});

describe('canvas geometry', () => {
  const box = { x: 100, y: 100, w: 200, h: 100 };
  it('keeps the far corner still when resizing, even turned', () => {
    expect(resize(box, 0, 'se', 50, 20)).toEqual({ x: 100, y: 100, w: 250, h: 120 });
    expect(resize(box, 0, 'nw', 50, 20)).toEqual({ x: 150, y: 120, w: 150, h: 80 });
    const far = (b: typeof box, a: number) => { const r = (a * Math.PI) / 180, x = -b.w / 2, y = -b.h / 2; return [b.x + b.w / 2 + x * Math.cos(r) - y * Math.sin(r), b.y + b.h / 2 + x * Math.sin(r) + y * Math.cos(r)]; };
    const turned = resize(box, 30, 'se', 40, 10);
    far(turned, 30).forEach((v, i) => expect(v).toBeCloseTo(far(box, 30)[i]));
    const kept = resize(box, 0, 'e', 100, 0, { ratio: true }); expect(kept.w / kept.h).toBeCloseTo(2);
  });
  it('snaps to neighbours and to the middle', () => {
    const area = { x: 0, y: 0, w: 1000, h: 600 };
    expect(snap({ x: 397, y: 40, w: 200, h: 50 }, [], area, 6).dx).toBe(3);
    const s = snap({ x: 304, y: 300, w: 80, h: 80 }, [box], area, 6); expect(s.dx).toBe(-4); expect(s.guides[0]).toMatchObject({ axis: 'x', at: 300 });
    expect(snap({ x: 333, y: 333, w: 20, h: 20 }, [box], area, 6)).toEqual({ dx: 0, dy: 0, guides: [] });
  });
  it('lines up and spreads out', () => {
    const items = [box, { x: 10, y: 0, w: 50, h: 50 }, { x: 500, y: 300, w: 100, h: 20 }].map((b, i) => ({ id: String(i), box: b, turn: 0 }));
    expect([...align(items, 'left', box).values()].map((p) => p.x)).toEqual([10, 10, 10]);
    const x = spread(items, 'x'); expect(x.get('0')!.x - 60).toBeCloseTo(500 - (x.get('0')!.x + 200));
    expect(bounds({ box, turn: 90 })).toMatchObject({ x: 150, y: 50 });
    expect(angleTo(box, 400, 150)).toBe(90);
  });
});

describe('shaders', () => {
  it('reads and clamps parameters', () => {
    const src = '// @param speed 0.5 0.0 2.0\n// @param bad x\n//@param zoom 3 1 8';
    expect(shaderParams(src).map((p) => p.name)).toEqual(['speed', 'zoom']);
    expect(paramValues(src, { speed: 9 }).slice(0, 3)).toEqual([2, 3, 0]);
  });
  it('turns HLSL into GLSL and keeps line numbers', () => {
    const g = toGlsl('float a = 1.0f;\nfloat4 main(float2 uv : TEXCOORD0) : SV_Target {\n return C0; }');
    expect(g).toContain('#line 1\nfloat a = 1.0;\nfloat4 wt_main(float2 uv) {');
  });
});

it('writes a cursor file Windows can read', () => {
  const pixels = new Uint8ClampedArray(4 * 4 * 4); pixels.set([10, 20, 30, 255], 0);
  const b = encodeCur([{ size: 4, pixels }], [16, 8]), v = new DataView(b.buffer);
  expect([v.getUint16(2, true), v.getUint16(4, true), b[6], v.getUint16(10, true), v.getUint16(12, true)]).toEqual([2, 1, 4, 2, 1]);
  const at = v.getUint32(18, true); expect(v.getInt32(at + 8, true)).toBe(8);
  expect([...b.slice(at + 40 + 3 * 16, at + 40 + 3 * 16 + 4)]).toEqual([30, 20, 10, 255]); // top row is stored last
  expect(b.length).toBe(at + v.getUint32(14, true));
});

it('undoes and redoes', () => {
  const h = new History('a');
  expect(h.commit('a')).toBe(false); h.commit('b'); h.commit('c');
  expect([h.undo(), h.undo(), h.undo()]).toEqual(['b', 'a', null]); expect(h.redo()).toBe('b');
  h.commit('d'); expect(h.canRedo).toBe(false);
});

it('moves things up and down a stack', () => {
  const go = (ids: string[], how: Parameters<typeof restack>[2]) => { const l = 'abcd'.split('').map((id) => ({ id })); restack(l, ids, how); return l.map((x) => x.id).join(''); };
  expect([go(['b'], 'up'), go(['b', 'c'], 'up'), go(['d'], 'up'), go(['c'], 'back'), go(['a', 'b'], 'front')]).toEqual(['acbd', 'adbc', 'abcd', 'cabd', 'cdab']);
});

describe('what Start may cover', () => {
  const area = (dock: object, taskbar: object = {}) => { const theme = defaultOf<Theme>('Theme'); Object.assign(theme.dock, { enabled: true, autoHide: false, margin: 10, padding: 8, iconSize: 48, replaceTaskbar: true, ...dock }); Object.assign(theme.taskbar, taskbar); return workArea({ theme, w: 1366, h: 768 }); };
  it('leaves out a dock that stays, on any edge', () => {
    expect(area({ edge: 'bottom' })).toEqual({ x: 0, y: 0, w: 1366, h: 768 - 74 });
    expect(area({ edge: 'top' })).toEqual({ x: 0, y: 74, w: 1366, h: 694 });
    expect(area({ edge: 'left' })).toEqual({ x: 74, y: 0, w: 1292, h: 768 });
    expect(area({ edge: 'bottom', replaceTaskbar: false }).h).toBe(768 - 48 - 74);
  });
  it('ignores a dock that hides', () => expect(area({ autoHide: true }).h).toBe(768));
});

describe('a page dressed like any palette', () => {
  it('always has readable buttons and text', () => {
    const theme = defaultOf<Theme>('Theme');
    for (let h = 0; h < 360; h += 7) for (const v of [0.35, 0.55, 0.75, 0.95]) for (const dark of [true, false]) {
      theme.palette = paletteFrom(toHex(fromHsv({ h, s: 0.67, v })), dark);
      const look = dress(theme), read = (a: string, b: string) => contrast(parseHex(a)!, parseHex(b)!);
      expect(read(look.onKey, look.key), `${h} ${v} ${dark}`).toBeGreaterThan(4.5);
      expect(read(look.ink, look.bg)).toBeGreaterThan(4.5);
      expect(read(look.soft, look.bg)).toBeGreaterThan(4.5);
    }
  });
});
