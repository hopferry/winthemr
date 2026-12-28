// The ready-made scenes, played by the engine's own code.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it, vi } from 'vitest';
import { complete, type Scene } from '$lib/model';
import { SampleData } from '$lib/render/data';
import { resting } from '$lib/render/stage';
import cabinet from '../../src/starters/cabinet/scene.json';
import pond from '../../src/starters/pond/scene.json';
import shelf from '../../src/starters/shelf/scene.json';
import roofs from '../../src/starters/window/scene.json';

vi.mock('$lib/render/images', () => ({ assets: { touch() {}, image: () => null }, sizeOf: () => ({ w: 1, h: 1 }) }));
const { loaded, Player } = await import('$lib/scene/runner');

beforeAll(async () => {
  const wasm = readFileSync(new URL('../../../../crates/stage-wasm/stage.wasm', import.meta.url));
  vi.stubGlobal('fetch', async () => new Response(wasm));
  await loaded();
});
const start = (raw: unknown, now = '2026-10-14T10:09:36') => {
  const p = new Player(complete<Scene>('Scene', raw).value, 'x', new SampleData(new Date(now)));
  let time = 0;
  const run = (seconds: number, at: [number, number] | null = null, each = () => {}) => { for (const end = time + seconds; time < end; time += 1 / 30) { p.advance(1 / 30, time, at); each(); } };
  const see = (i = 0) => p.frame.views.find((v) => v.actor === i)!;
  const click = (x: number, y: number) => { p.move(x, y); p.press(x, y); p.release(x, y); run(0.2, [x, y]); };
  return { p, run, see, click };
};

describe('ready-made scenes', () => {
  it('the duck walks, likes a click, and can be thrown', () => {
    const { p, run, see, click } = start(pond), xs = new Set<number>(), seen = new Set<string>();
    run(40, null, () => { xs.add(Math.round(see().x)); seen.add(see().animation); });
    expect(xs.size).toBeGreaterThan(50);
    expect(seen).toContain('walk');
    const d = see();
    click(d.x, d.y);
    expect(p.frame.sparks.length).toBeGreaterThan(0);
    const held = see();
    p.move(held.x, held.y); p.press(held.x, held.y);
    run(0.1, [held.x, held.y]); run(0.3, [held.x + 80, held.y - 300]);
    expect(see().y).toBeLessThan(held.y - 200);
    p.release(held.x + 80, held.y - 300);
    run(4);
    expect(see().y).toBeGreaterThan(held.y - 200);
  });
  it('sleeps at night', () => { const { run, see } = start(pond, '2026-10-14T23:30:00'), seen = new Set<string>(); run(60, null, () => seen.add(see().animation)); expect(seen).toContain('sleep'); });
  it('toys fall back onto the shelf', () => {
    const { p, run, see } = start(shelf), t = see(1);
    p.move(t.x, t.y); p.press(t.x, t.y); run(0.1, [t.x, t.y]); run(0.3, [t.x + 60, t.y - 150]);
    expect(see(1).y).toBeLessThan(t.y - 100);
    p.release(t.x + 60, t.y - 150); run(6);
    expect(Math.abs(see(1).y - t.y)).toBeLessThan(60);
  });
  it('the roofs only move', () => { const { p, run, click } = start(roofs); run(5); click(900, 500); expect(p.take()).toEqual([]); });
  it('every object in the cabinet does something', () => {
    const s = complete<Scene>('Scene', cabinet).value;
    for (const [i, a] of s.actors.entries()) if (a.look.type === 'area' && s.rules.some((r) => r.when.some((w) => w.type === 'click' && w.actor === a.id))) {
      const { p, run, click } = start(cabinet);
      run(0.5);
      const v = p.frame.views.find((x) => x.actor === i)!;
      click(v.x, v.y); run(2);
      expect(p.take().map((e) => e.do.type), a.id).toContain('act');
    }
  });
  it('previews hide the same actors as the player', () => {
    const conditions = ['{state.on}', '{state.off}', '{state.none}', '{state.zero}', '{state.word}', '{cpu.percent}', '{media.present}', 'yes', '0', ' ', null];
    const s = complete<Scene>('Scene', { state: { on: true, off: false, zero: 0, word: 'hi' }, actors: conditions.map((visible, i) => ({ id: `a${i}`, visible })) }).value;
    const look = new SampleData(new Date('2026-10-14T10:09:36')).at(0, {}), who = (v: { actor: number }[]) => v.map((x) => x.actor).toSorted((a, b) => a - b);
    const { p } = start(s);
    expect(who(p.frame.views)).toEqual(who(resting(s, look)));
    expect(who(p.frame.views)).toEqual(expect.arrayContaining([0, 4, 7]));
    for (const hidden of [1, 2, 3, 8]) expect(who(p.frame.views)).not.toContain(hidden);
    expect(resting(s, look, '', 0.3)).toHaveLength(conditions.length);
  });
});
