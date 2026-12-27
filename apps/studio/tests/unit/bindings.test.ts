import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { bindingError, bool, Clock, duration, isOn, num, number, render, SOURCES, text, type Lookup, type Value } from '$lib/render/bindings';
import { SampleData } from '$lib/render/data';

const rust = (p: string) => readFileSync(new URL(`../../../../crates/theme/${p}`, import.meta.url), 'utf8');

// The same pretend PC as crates/theme/src/binding/tests.rs.
const values: Record<string, Value> = {
  'cpu.percent': num(7.26), 'weather.temp': num(-0.4), 'ram.used': num(9.5 * 1024 ** 3), 'net.down': num(1536), 'media.title': text('A Very Long Song Name'), 'media.playing': bool(true),
  'media.position': duration(4505), uptime: duration(93_784), 'prop.city': text('Oslo'), 'prop.zone': num(9), 'prop.day': text('2027-01-01'), 'media.artist': text(''), 'battery.charging': bool(false),
};
const look: Lookup = { get: (s) => values[s] ?? null, now: () => Clock.parse('2026-12-27T15:04:05', 60)! };

for (const c of JSON.parse(rust('tests/binding-cases.json')) as { template: string; shows: string }[]) {
  it(`shows ${c.template}`, () => { expect(bindingError(c.template)).toBeNull(); expect(render(c.template, look)).toBe(c.shows); });
}

it('knows exactly the sources the Rust side knows', () => {
  const list = rust('src/binding/sources.rs').split('pub const SOURCES')[1].split('\n    ]')[0];
  const theirs = [...list.matchAll(/\("([\w.]+)", (?:Kind::)?(\w+), \w+\)/g)].map((m) => `${m[1]} ${m[2]}`);
  expect(theirs.length).toBeGreaterThan(50);
  expect(SOURCES.map((s) => `${s.name} ${s.kind}`).sort()).toEqual(theirs.sort());
});

it('reports mistakes', () => {
  for (const bad of ['{time', 'a } b', '{}', '{cpu.magic}', '{cpu.percent:HH}', '{time:QQ}', '{a{b}', '{weather.day9.high}', '{cpu.percent@4}', '{time@+99}', '{until@2026-02-30}']) expect(bindingError(bad), bad).toBeTruthy();
  expect(render('{oops', look)).toBe('{oops');
});

it('gives numbers and visibility', () => {
  expect([number('{cpu.percent:0}', look), number('{media.playing}', look), number('40', look), number('{gpu.percent}', look)]).toEqual([7.26, 100, 40, null]);
  expect(['{media.playing}', '{!battery.charging}', '{!gpu.percent}'].every((t) => isOn(t, look))).toBe(true);
  expect(['{!media.playing}', '{media.artist}', '{battery.charging}', '', '0'].some((t) => isOn(t, look))).toBe(false);
});

it('has sample data for every source', () => {
  const at = new SampleData(new Date('2026-12-27T10:09:00')).at(20, {});
  for (const s of SOURCES) if (s.name !== 'media.art' && s.name !== 'until' && s.name !== 'since') expect(render(`{${s.name}}`, at), s.name).not.toBe('');
});
