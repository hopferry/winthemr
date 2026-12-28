// What is chosen in the scene editor. The scene itself lives in the theme, so
// undo and saving work by themselves.
import { clone, complete, defaultOf, type Actor, type Look, type Move, type Rule, type Scene } from '$lib/model';
import { doc } from '$lib/state/doc.svelte';
import type { Player } from './runner';

export type Tab = 'cast' | 'reactions' | 'stage';
/** Points being edited on the stage: an area, or the path of an actor. */
export type Tool = { kind: 'zone'; id: string } | { kind: 'path'; actor: string } | { kind: 'draw'; then: (points: [number, number][]) => void; open: boolean } | null;

class SceneUi {
  selected = $state<string[]>([]);
  tab = $state<Tab>('cast');
  page = $state('');
  playing = $state(false);
  tool = $state<Tool>(null);
  player = $state.raw<Player | null>(null);
  /** The actor whose sheet is being cut. */
  sheet = $state<string | null>(null);

  get scene(): Extract<ReturnType<typeof wallpaper>, { type: 'scene' }> | null { const w = wallpaper(); return w.type === 'scene' ? w : null; }
  get actor(): Actor | undefined { return this.selected.length === 1 ? this.find(this.selected[0]) : undefined; }
  get openPage() { const s = this.scene; return s?.pages.includes(this.page) ? this.page : s?.pages[0] ?? ''; }
  find(id: string) { return this.scene?.actors.find((a) => a.id === id); }

  reset() { this.selected = []; this.tab = 'cast'; this.page = ''; this.playing = false; this.tool = null; this.sheet = null; }

  add(over: Partial<Actor>, name = 'Actor'): Actor | undefined {
    const s = this.scene;
    if (!s) return;
    const a: Actor = { ...defaultOf<Actor>('Actor'), x: Math.round(s.width / 2), y: Math.round(s.height * 0.72), ...over, id: freeId(s, name), name: over.name || name };
    s.actors.push(a);
    this.selected = [a.id]; this.tab = 'cast'; this.tool = null;
    return this.find(a.id);
  }
  remove(ids = this.selected) {
    const s = this.scene;
    if (!s) return;
    s.actors = s.actors.filter((a) => !ids.includes(a.id));
    // A rule about nobody would only confuse.
    s.rules = s.rules.filter((r) => !r.when.length || !r.when.every((w) => 'actor' in w && ids.includes(w.actor as string)));
    this.selected = []; this.tool = null;
  }
  duplicate() {
    const s = this.scene;
    if (!s) return;
    const made = this.selected.map((id) => this.find(id)).filter((a) => !!a).map((a) => {
      const c = clone($state.snapshot(a) as Actor), old = a.id;
      c.id = freeId(s, c.name || 'actor'); c.x += 40; c.y += 20;
      s.actors.push(c);
      for (const r of [...s.rules]) if (mentions(r, old)) s.rules.push(JSON.parse(JSON.stringify($state.snapshot(r)).replaceAll(`"${old}"`, `"${c.id}"`)) as Rule);
      return c.id;
    });
    this.selected = made;
  }

  /** Adding a behaviour switches on what it needs, so it is seen at once. */
  give(a: Actor, move: Move) {
    a.moves.push(move);
    const s = this.scene!;
    if (move.type === 'look' || ('target' in move && move.target === 'pointer')) s.interactive = true; else s.animated = true;
    if (move.type === 'path' && !move.points.length) { a.moves.at(-1)!.type = 'path'; (a.moves.at(-1) as Extract<Move, { type: 'path' }>).points = circle(a, s); this.tool = { kind: 'path', actor: a.id }; }
  }

  zone(points: [number, number][], id = 'area'): string {
    const s = this.scene!;
    let n = 1, name = id;
    while (s.zones.some((z) => z.id === name)) name = `${id} ${++n}`;
    s.zones.push({ id: name, points });
    this.tool = { kind: 'zone', id: name };
    return name;
  }
  renameZone(from: string, to: string) {
    const s = this.scene!;
    to = to.trim().slice(0, 40);
    if (!to || s.zones.some((z) => z.id === to)) return;
    s.zones.find((z) => z.id === from)!.id = to;
    for (const a of s.actors) { if (a.zone === from) a.zone = to; if (a.grab?.zone === from) a.grab.zone = to; for (const m of a.moves) if (m.type === 'wander' && m.zone === from) m.zone = to; }
    for (const r of s.rules) for (const w of r.when) { if (w.type === 'enters' && w.zone === from) w.zone = to; if (w.type === 'dropped' && w.on === from) w.on = to; }
    if (this.tool?.kind === 'zone' && this.tool.id === from) this.tool = { kind: 'zone', id: to };
  }
  renamePage(from: string, to: string) {
    const s = this.scene!;
    to = to.trim().slice(0, 40);
    if (!to || s.pages.includes(to)) return;
    s.pages[s.pages.indexOf(from)] = to;
    for (const a of s.actors) if (a.page === from) a.page = to;
    for (const r of s.rules) {
      for (const w of r.when) if (w.type === 'pageOpened' && w.page === from) w.page = to;
      for (const c of r.onlyIf) if (c.type === 'page' && c.page === from) c.page = to;
      for (const d of r.run) if (d.do.type === 'page' && d.do.page === from) d.do.page = to;
    }
    if (this.page === from) this.page = to;
  }

  /** Still, animated, interactive or both. */
  get mode() { const s = this.scene; return !s ? 'still' : s.animated ? (s.interactive ? 'both' : 'animated') : s.interactive ? 'interactive' : 'still'; }
  set mode(m: 'still' | 'animated' | 'interactive' | 'both') { const s = this.scene; if (s) { s.animated = m === 'animated' || m === 'both'; s.interactive = m === 'interactive' || m === 'both'; } }
}
function wallpaper() { return doc.wallpaper; }

export const mentions = (r: Rule, id: string) => JSON.stringify([r.when, r.onlyIf, r.run]).includes(`"${id}"`);

function freeId(s: Scene, name: string) {
  const base = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 30) || 'actor';
  let id = base, n = 1;
  while (s.actors.some((a) => a.id === id) || s.zones.some((z) => z.id === id)) id = `${base}-${++n}`;
  return id;
}
const circle = (a: Actor, s: Scene): [number, number][] => [[-1, 0], [0, -0.35], [1, 0], [0, 0.35]].map(([dx, dy]) => [Math.round(Math.max(0, Math.min(s.width, a.x + dx * s.width * 0.18))), Math.round(Math.max(0, Math.min(s.height, a.y + dy * s.height * 0.3)))]);

export const emptyScene = (over: Partial<Scene> = {}) => ({ type: 'scene' as const, ...complete<Scene>('Scene', over).value });
export const pictureLook = (asset: string): Look => ({ type: 'picture', asset });

/** Keeps the corners that matter of a line drawn by hand. */
export function simplify(p: [number, number][], slack: number): [number, number][] {
  if (p.length < 3) return p;
  const [a, b] = [p[0], p.at(-1)!], len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
  let far = 0, at = 0;
  for (let i = 1; i < p.length - 1; i++) {
    const d = len > 1 ? Math.abs((b[0] - a[0]) * (a[1] - p[i][1]) - (a[0] - p[i][0]) * (b[1] - a[1])) / len : Math.hypot(p[i][0] - a[0], p[i][1] - a[1]);
    if (d > far) { far = d; at = i; }
  }
  return far <= slack ? [a, b] : [...simplify(p.slice(0, at + 1), slack).slice(0, -1), ...simplify(p.slice(at), slack)];
}

export const ui = new SceneUi();
