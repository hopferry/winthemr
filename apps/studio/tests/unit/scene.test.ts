import { describe, expect, it } from 'vitest';
import { defaultOf, type Actor, type IconPack, type LaunchItem, type Scene } from '$lib/model';
import { schema } from '$lib/model/generated';
import { CONDITIONS, DOES, listFor, make, MOVES, sentence, TRIGGERS, type Cast, type Part, type Said } from '$lib/rules/words';
import { clearColor, flatColor, guessCells } from '$lib/scene/sheet';
import { icons } from '$lib/ui/icons';
import { sayAction } from '$lib/rules/actions';
import type { Action } from '$lib/model';
import cabinet from '../../src/starters/cabinet/scene.json';
import pond from '../../src/starters/pond/scene.json';
import shelf from '../../src/starters/shelf/scene.json';
import roofs from '../../src/starters/window/scene.json';
import { complete } from '$lib/model';
import { appPicture, dressed, knowPacks, picture, roleOf, ROLES } from '$lib/render/packs';
import { PLACES } from '$lib/theme/places';
import { SampleData } from '$lib/render/data';
import { resting } from '$lib/render/stage';

const castOf = (s: Scene): Cast => ({ scene: true, actors: s.actors.map((a) => ({ id: a.id, name: a.name, tags: a.tags, animations: a.look.type === 'sprite' ? Object.keys(a.look.animations) : [] })), zones: s.zones.map((z) => z.id), pages: s.pages, playlists: [{ id: 'm', name: 'Music' }], names: ['eggs'] });

describe('sentences', () => {
  it('has words for every trigger, condition, action and behaviour', () => {
    const lists = { Trigger: TRIGGERS, Condition: CONDITIONS, Do: DOES, Move: MOVES };
    for (const [part, words] of Object.entries(lists)) {
      const known = new Set<string>(words.map((w) => w.first.type)), all = Object.keys(schema.unions[part].variants);
      expect(all.filter((t) => !known.has(t) && !['not', 'any', 'nothing'].includes(t)), part).toEqual([]);
    }
  });
  it('makes complete values that read as sentences', () => {
    const cast: Cast = { scene: true, actors: [{ id: 'duck', name: 'Duck', tags: ['bird'], animations: ['idle'] }, { id: 'cat', name: 'Cat', tags: [], animations: [] }], zones: ['grass'], pages: ['Home', 'More'], playlists: [{ id: 'm', name: 'Music' }], names: ['eggs'] };
    for (const part of ['Trigger', 'Condition', 'Do', 'Move'] as Part[]) for (const w of listFor(part, true)) {
      const v = make(part, w, cast) as Said, s = sentence(part, v, cast, (a) => sayAction(a as Action) || 'x');
      expect(s, w.id).not.toMatch(/undefined|NaN|\{|\[object/);
      if (!['sound', 'act', 'appRunning', 'page'].includes(w.id)) expect(s, w.id).not.toContain('…');
    }
  });
  it('says what a tag means', () => expect(sentence('Trigger', { type: 'click', actor: 'bird' }, { scene: true, actors: [{ id: 'd', name: 'Duck', tags: ['bird'], animations: [] }], zones: [], pages: [], playlists: [], names: [] })).toBe('any bird is clicked'));
});

it('has words for what has no name of its own', () => { const c: Cast = { scene: true, actors: [], zones: [], pages: ['A'], playlists: [], names: [] }; expect(sentence('Do', { type: 'hide', actor: 'this' }, c)).toBe('the same one disappears'); expect(sentence('Do', { type: 'page', page: 'next' }, c)).toBe('open the next page'); });

it('has a picture for every word', () => { for (const w of [...TRIGGERS, ...CONDITIONS, ...DOES, ...MOVES]) expect(w.icon in icons, `${w.id}: ${w.icon}`).toBe(true); });

describe('starters', () => {
  for (const [name, raw] of Object.entries({ pond, shelf, roofs, cabinet })) it(`${name} is complete and reads well`, () => {
    const { value: s, problems } = complete<Scene>('Scene', raw);
    expect(problems).toEqual([]);
    const cast = castOf(s), act = (a: unknown) => sayAction(a as Action);
    for (const r of s.rules) for (const line of [...r.when.map((w) => sentence('Trigger', w as unknown as Said, cast, act)), ...r.run.map((d) => sentence('Do', d.do as unknown as Said, cast, act))]) expect(line).not.toContain('…');
    for (const a of s.actors) { expect(a.x - a.width / 2).toBeGreaterThanOrEqual(-1); expect(a.x + a.width / 2).toBeLessThanOrEqual(s.width + 1); }
  });
});

describe('sheets', () => {
  const sheet = (cols: number, rows: number, cell = 40) => {
    const w = cols * cell, h = rows * cell, d = new Uint8ClampedArray(w * h * 4);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const inside = Math.hypot((x % cell) - cell / 2, (y % cell) - cell / 2) < cell * 0.35; d.set(inside ? [240, 240, 230, 255] : [255, 0, 255, 255], (y * w + x) * 4); }
    return { width: w, height: h, data: d };
  };
  it('counts the pictures', () => { expect(guessCells(sheet(4, 2))).toEqual({ columns: 4, rows: 2 }); expect(guessCells(sheet(1, 1))).toEqual({ columns: 1, rows: 1 }); });
  it('counts pictures that touch', () => {
    const p = sheet(4, 2), touch = (x: number, y: number) => p.data.set([240, 240, 230, 255], (y * p.width + x) * 4);
    for (let y = 33; y < 47; y++) for (let x = 18; x < 23; x++) touch(x, y);
    expect(guessCells(p)).toEqual({ columns: 4, rows: 2 });
  });
  it('removes a flat colour and nothing else', () => {
    const p = sheet(2, 1), c = flatColor(p)!;
    expect(c).toEqual([255, 0, 255]);
    clearColor(p, c);
    expect(p.data[3]).toBe(0);
    expect([...p.data.slice((20 * 80 + 20) * 4, (20 * 80 + 20) * 4 + 4)]).toEqual([240, 240, 230, 255]);
    expect(flatColor(p)).toBeNull();
  });
});

it('draws lower actors in front and hides other pages', () => {
  const a = (id: string, y: number, page: string | null = null): Actor => ({ ...defaultOf<Actor>('Actor'), id, y, page });
  const s = { ...defaultOf<Scene>('Scene'), pages: ['Home', 'More'], actors: [a('front', 900), a('back', 300), a('other', 500, 'More')] };
  expect(resting(s, new SampleData(new Date()).at(0, {})).map((v) => s.actors[v.actor].id)).toEqual(['back', 'front']);
});

describe('icon packs', () => {
  // The same cases as in crates/theme/src/iconpack.rs.
  it('knows what an app is', () => {
    for (const [app, role] of [['C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe', 'browser'], ['Chrome.Profile 1', 'browser'], ['OUTLOOK.EXE', 'mail'], ['Microsoft.Office.WINWORD.EXE.15', 'documents'], ['SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify', 'music'], ['ms-settings:display', 'settings'], ['https://example.org/a.exe', 'browser'], ['Browser', 'browser'], ['trashFull', 'trashFull'], ['', null], ['steam://rungameid/400', null], ['my-tool.exe', null]] as const) expect(roleOf(app), app).toBe(role);
  });
  it('has a place for every picture, once', () => {
    const all = PLACES.flatMap((g) => g.places);
    expect(all.map((p) => p.role).sort()).toEqual([...ROLES].sort());
    expect(new Set(all.map((p) => p.name)).size).toBe(all.length);
  });
  it('gives one app its own picture, or that of its kind', () => {
    knowPacks([{ id: 'y', roles: ['music', 'files', 'other', 'weather'] }]);
    const pack = { ...defaultOf<IconPack>('IconPack'), builtin: 'builtin:iconpack/y', files: { 'spotify.exe': 'assets/s.png' } };
    expect(appPicture(pack, 'spotify.exe', 'music')).toBe('assets/s.png');
    expect(appPicture(pack, 'vlc.exe', 'music')).toBe('builtin:iconpack/y/music');
    expect(appPicture(pack, 'my-tool.exe', null)).toBeNull();
    expect(appPicture({ ...pack, keepUnknown: false }, 'my-tool.exe', null)).toBe('builtin:iconpack/y/other');
    // Older packs borrow the nearest picture they have.
    expect(picture(pack, 'widgets')).toBe('builtin:iconpack/y/weather');
    expect(picture(pack, 'computer')).toBe('builtin:iconpack/y/files');
  });
  it('dresses apps, but not pictures the theme chose', () => {
    knowPacks([{ id: 'x', roles: ['files', 'mail'] }]);
    const pack = { ...defaultOf<IconPack>('IconPack'), builtin: 'builtin:iconpack/x', files: { 'spotify.exe': 'assets/s.png' } }, item = (icon: string | null, target = ''): LaunchItem => ({ name: '', icon, action: target ? { type: 'open', target, args: null } as LaunchItem['action'] : { type: 'none' } });
    expect(dressed(pack, item('builtin:icon/mail')).icon).toBe('builtin:iconpack/x/mail');
    expect(dressed(pack, item(null, 'C:\\a\\Spotify.exe')).icon).toBe('assets/s.png');
    expect(dressed(pack, item('assets/own.png', 'spotify.exe')).icon).toBe('assets/own.png');
    expect(dressed(pack, item(null, 'winword.exe')).icon).toBe('builtin:iconpack/x/files');
    expect(dressed(pack, item(null, 'my-tool.exe')).icon).toBeNull();
  });
});
