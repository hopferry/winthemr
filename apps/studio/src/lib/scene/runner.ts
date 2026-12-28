// Runs a scene with the engine's own code, as WebAssembly: crates/stage-wasm.
import type { Do, Rule, Scene } from '$lib/model';
import type { DataSource } from '$lib/render/data';
import { assets, sizeOf } from '$lib/render/images';
import type { Frame, Spark, View } from '$lib/render/stage';
import file from '../../../../../crates/stage-wasm/stage.wasm?url';

/** Left for the page to do: sounds, music, actions. */
export interface Happened { do: Do; pitch: number }
interface Shown { page: string; time: number; actors: View[]; sparks: Spark[]; quietFor: number | null; state: Record<string, unknown>; events: Happened[] }
interface Exports { memory: WebAssembly.Memory; alloc(len: number): number; free(ptr: number, len: number): void; call(ptr: number, len: number): bigint }

let module: WebAssembly.Module | null = null, loading: Promise<void> | null = null;
/** Fetches the code once; `true` when it is there. */
export function ready(): boolean {
  loading ??= fetch(file).then((r) => r.arrayBuffer()).then((b) => WebAssembly.compile(b)).then((m) => { module = m; assets.touch(); }, (e: unknown) => console.error('Scenes cannot move', e));
  return module !== null;
}
export const loaded = () => { ready(); return loading!; };

const text = new TextEncoder(), back = new TextDecoder();
export class Player {
  events: Happened[] = [];
  private x: Exports;
  private wants: string[];
  private told = -1;
  private over: number | null = null;
  held = false;

  constructor(private scene: Scene, private root: string, private data: DataSource, seed = 7) {
    if (!module) throw new Error('Not loaded yet');
    this.x = new WebAssembly.Instance(module, {}).exports as unknown as Exports;
    // Only the live values this scene really asks for.
    this.wants = [...new Set([...JSON.stringify([scene.actors.map((a) => [a.visible, a.look]), scene.rules]).matchAll(/\{([a-z][\w.]*)[:@}]|"value":"([a-z][\w.]*)"/gi)].map((m) => m[1] ?? m[2]))].filter((n) => !n.startsWith('state.'));
    this.world(0);
    this.frame = this.shown({ call: 'create', scene, seed });
    this.world(0);
  }
  frame: Frame;

  private call<T>(request: object): T {
    const bytes = text.encode(JSON.stringify(request)), at = this.x.alloc(bytes.length);
    new Uint8Array(this.x.memory.buffer, at, bytes.length).set(bytes);
    const r = BigInt.asUintN(64, this.x.call(at, bytes.length)), ptr = Number(r >> 32n), len = Number(r & 0xffffffffn);
    this.x.free(at, bytes.length);
    const said = JSON.parse(back.decode(new Uint8Array(this.x.memory.buffer, ptr, len))) as T;
    this.x.free(ptr, len);
    const wrong = (said as { error?: string } | null)?.error;
    if (typeof wrong === 'string') throw new Error(wrong);
    return said;
  }
  private shown(request: object): Frame {
    const v = this.call<Shown>(request);
    if (v.events.length) this.events.push(...v.events);
    return { views: v.actors, sparks: v.sparks, page: v.page, state: v.state, time: v.time };
  }
  private world(time: number) {
    if (Math.floor(time) === this.told) return;
    this.told = Math.floor(time);
    const look = this.data.at(time, {}), c = look.now();
    const values = Object.fromEntries(this.wants.map((n) => [n, look.get(n)] as const).filter(([, v]) => v && v.kind !== 'time').map(([n, v]) => [n, v!.v]));
    this.call({ call: 'world', values, clock: [c.year, c.month, c.day, c.hour, c.minute, c.second] });
  }

  advance(seconds: number, time: number, pointer: [number, number] | null) {
    this.world(time);
    if (this.held && pointer) this.call({ call: 'drag', x: pointer[0], y: pointer[1] });
    this.frame = this.shown({ call: 'advance', seconds, pointer, loudness: this.data.loudness(time) });
  }
  /** The actor under the pointer; empty pixels of pictures do not count. */
  private at(x: number, y: number): number | null {
    const hits = this.call<{ uid: number; actor: number; cell: number | null; u: number; v: number }[]>({ call: 'at', x, y });
    return hits.find((h) => { const l = this.scene.actors[h.actor].look; return l.type === 'picture' ? isSolid(l.asset, this.root, 1, 1, 0, h.u, h.v) : l.type === 'sprite' ? isSolid(l.asset, this.root, l.columns, l.rows, h.cell ?? 0, h.u, h.v) : true; })?.uid ?? null;
  }
  /** Returns whether there is something to click or pick up. */
  move(x: number, y: number): boolean {
    if (this.held) return true;
    const uid = this.at(x, y);
    if (uid !== this.over) { this.over = uid; this.call({ call: 'hover', uid }); }
    return uid !== null;
  }
  press(x: number, y: number) { const uid = this.at(x, y); if (uid === null) return; this.held = true; this.call({ call: 'press', uid, x, y }); }
  release(x: number, y: number) { if (!this.held) return; this.held = false; this.call({ call: 'release', x, y }); }
  leave() { if (this.over !== null) { this.over = null; this.call({ call: 'hover', uid: null }); } }
  /** "Try it": does what the rule does, whatever its "when" says. */
  run(rule: Rule): void {
    const steps = rule.pickOne && rule.run.length ? [rule.run[Math.floor(Math.random() * rule.run.length)]] : rule.run;
    for (const s of steps) setTimeout(() => { try { this.call({ call: 'do', what: s.do }); } catch (e) { console.warn(e); } }, s.after * 1000);
  }
  take(): Happened[] { const e = this.events; this.events = []; return e; }
}

const seen = new Map<string, { w: number; h: number; alpha: Uint8ClampedArray } | null>();
function isSolid(ref: string, root: string, columns: number, rows: number, cell: number, u: number, v: number): boolean {
  const key = `${root}\n${ref}`;
  let m = seen.get(key);
  if (m === undefined) {
    const img = assets.image(ref, root);
    if (!img) return true;
    const { w, h } = sizeOf(img), k = Math.min(1, 1024 / Math.max(w, h)), c = new OffscreenCanvas(Math.max(1, Math.round(w * k)), Math.max(1, Math.round(h * k))), ctx = c.getContext('2d', { willReadFrequently: true })!;
    ctx.drawImage(img, 0, 0, c.width, c.height);
    try { m = { w: c.width, h: c.height, alpha: ctx.getImageData(0, 0, c.width, c.height).data }; } catch { m = null; }
    seen.set(key, m);
  }
  if (!m) return true;
  const x = Math.min(m.w - 1, Math.floor((((cell % columns) + u) / columns) * m.w)), y = Math.min(m.h - 1, Math.floor(((Math.floor(cell / columns) + v) / rows) * m.h));
  const on = (px: number, py: number) => m.alpha[(py * m.w + px) * 4 + 3] > 24;
  if (on(x, y)) return true;
  // Like the engine: a gap with something visible on all four sides belongs to the thing.
  const cw = m.w / columns, ch = m.h / rows, left = Math.floor((cell % columns) * cw), top = Math.floor(Math.floor(cell / columns) * ch);
  const any = (from: number, to: number, at: (n: number) => boolean) => { for (let n = from; n < to; n++) if (at(n)) return true; return false; };
  return any(left, x, (n) => on(n, y)) && any(x + 1, Math.min(m.w, Math.floor(left + cw)), (n) => on(n, y))
    && any(top, y, (n) => on(x, n)) && any(y + 1, Math.min(m.h, Math.floor(top + ch)), (n) => on(x, n));
}
