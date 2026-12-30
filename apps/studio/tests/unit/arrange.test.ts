import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { completeTheme } from '$lib/model';
import { ease, LAYOUTS, places } from '$lib/render/arrange';
import { HEAD, readEffect } from '$lib/render/moves';
import { addShortcuts, FEELS, hasFeel, LAYOUT_NAMES, setFeel, SHORTCUTS, surpriseFeel } from '$lib/theme/feels';

const repo = new URL('../../../../', import.meta.url);
const read = (path: string) => readFileSync(new URL(path, repo), 'utf8');
const effects = readdirSync(new URL('content/moves/', repo)).filter((f) => f.endsWith('.hlsl')).map((f) => readEffect({ id: f.slice(0, -5), source: read(`content/moves/${f}`) }));

describe('window layouts', () => {
  const cases = JSON.parse(read('crates/theme/tests/arrange-cases.json'));
  it('puts windows where the engine does', () => {
    const [x, y, w, h] = Array.isArray(cases.room) ? cases.room : [cases.room.x, cases.room.y, cases.room.w, cases.room.h];
    expect(cases.layouts.length).toBeGreaterThan(20);
    for (const c of cases.layouts) {
      const a = { ...completeTheme({}).value.arrange, layout: c.layout, mainSide: c.mainSide, mainShare: 60, gap: 10, margin: 16, marginWhenAlone: c.marginWhenAlone };
      const got = places(a, { x, y, w, h }, c.count, c.scale).flatMap((p) => [p.x, p.y, p.w, p.h]);
      const want = c.places.flatMap((p: number[] | { x: number; y: number; w: number; h: number }) => (Array.isArray(p) ? p : [p.x, p.y, p.w, p.h])) as number[];
      expect(got.length, JSON.stringify(c)).toBe(want.length);
      got.forEach((v, i) => expect(Math.abs(v - want[i]), `${c.layout} × ${c.count}`).toBeLessThan(0.1));
    }
  });
  it('moves as the engine does', () => {
    for (const c of cases.curves) c.values.forEach((v: number, i: number) => expect(ease(c.curve, i / 10), `${c.curve} at ${i / 10}`).toBeCloseTo(v, 2));
  });
  it('has a name for every layout', () => expect(LAYOUTS.filter((l) => !LAYOUT_NAMES[l])).toEqual([]));
});

describe('window motion', () => {
  it('shares its tools with the engine', () => {
    const tools = /TOOLS: &str = "\\\n(.*?)";/s.exec(read('crates/theme/src/moves.rs'))![1];
    expect(HEAD).toContain(tools);
  });
  it('only offers effects that exist', () => {
    const ids = new Set([...effects.map((e) => e.id), 'snap']);
    for (const f of FEELS) for (const m of Object.values(f.moves)) expect(ids, f.name).toContain(m.effect);
  });
  it('sets a feel without touching the layout', () => {
    const t = completeTheme({ arrange: { layout: 'grid' } }).value;
    for (const f of FEELS) { setFeel(t, f); expect(FEELS.filter((g) => hasFeel(t, g)).map((g) => g.name)).toEqual([f.name]); }
    expect(t.arrange.layout).toBe('grid');
  });
  it('surprises within limits', () => {
    const t = completeTheme({}).value;
    for (let i = 0; i < 40; i++) { surpriseFeel(t, effects); expect(t.arrange.restore).toEqual(t.arrange.minimise); expect(t.arrange.open.strength).toBeLessThanOrEqual(1); }
  });
  it('adds window keys once', () => {
    const t = completeTheme({ hotkeys: [{ keys: 'ctrl+alt+j', action: { type: 'none' } }] }).value;
    addShortcuts(t); addShortcuts(t);
    expect(t.hotkeys.length).toBe(SHORTCUTS.length);
  });
});
