import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { complete, completeTheme, defaultOf, schema, slug, variant, type Content, type Theme } from '$lib/model';
import { generate, generateApps } from '../../scripts/gen-types.mjs';

describe('the theme model', () => {
  it('has the same types as crates/theme (run `npm run types` if this fails)', () => {
    expect(readFileSync(new URL('../../src/lib/model/generated.ts', import.meta.url), 'utf8')).toBe(generate());
    expect(readFileSync(new URL('../../src/lib/model/apps.json', import.meta.url), 'utf8')).toBe(generateApps());
  });
  it('fills in every field of a partial file', () => {
    const { value, problems } = completeTheme({ meta: { name: 'Tiny' }, widgets: [{ layers: [{ content: { type: 'text', text: 'hi' } }] }] });
    expect(problems).toEqual([]);
    expect(value.widgets[0].width).toBe(240);
    expect(value.widgets[0].layers[0].content).toMatchObject({ type: 'text', text: 'hi', style: { size: 16, align: 'left' } });
    expect(completeTheme(JSON.parse(JSON.stringify(value))).value).toEqual(value);
  });
  it('says what is wrong, and where', () => {
    const { problems } = completeTheme({ widgets: [{ widht: 3, x: 'left', layers: [{ content: { type: 'txt' } }] }], dock: { iconSize: null } });
    const at = Object.fromEntries(problems.map((p) => [p.path, p.message]));
    expect(at['widgets[0].x']).toMatch('a number');
    expect(at['widgets[0].widht']).toMatch('Did you mean "width"');
    expect(at['widgets[0].layers[0].content.type']).toMatch('text, shape');
    expect(at['dock.iconSize']).toMatch('a number');
  });
  it('has a default for every struct and can build every variant', () => {
    for (const name of Object.keys(schema.structs)) expect(() => defaultOf(name), name).not.toThrow();
    for (const [name, u] of Object.entries(schema.unions)) for (const v of Object.keys(u.variants)) expect(complete<{ type: string }>(name, { type: v }).value.type).toBe(v);
    expect(variant<Content>('Content', 'gauge')).toMatchObject({ thickness: 8, fill: { type: 'solid' } });
    expect(defaultOf<Theme>('Theme').palette.accent).toBe('#7C5CFF');
  });
  it('makes safe ids', () => { expect(slug('  Rainy Wïndow!! ')).toBe('rainy-window'); expect(slug('雨')).toBe('theme'); });
});
