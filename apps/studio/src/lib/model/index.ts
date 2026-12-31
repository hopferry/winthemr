import defaultsJson from './defaults.json';
import { schema, type FieldSchema, type Theme, type Widget, type Layer, type Content, type Fill, type Wallpaper, type WallpaperSlot } from './generated';

export * from './generated';
export type { Problem };

const defaults = defaultsJson as Record<string, unknown>;

export const clone = <T>(v: T): T => (v === undefined ? v : (JSON.parse(JSON.stringify(v)) as T));

/** A fresh copy of a struct's or union's default, straight from the Rust model. */
export function defaultOf<T>(name: string): T {
  if (!(name in defaults)) throw new Error(`No default for ${name}`);
  return clone(defaults[name]) as T;
}

interface Problem { path: string; message: string }

const kindWord: Record<string, string> = {
  int: 'a whole number', number: 'a number', bool: 'true or false', string: 'text', list: 'a list [ ]', map: 'an object { }', ref: 'an object { }',
};
const isObj = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);

function zero(f: FieldSchema): unknown {
  if (f.nullable) return null;
  if (typeof f.default === 'number') return f.default;
  switch (f.t) {
    case 'int': case 'number': return 0;
    case 'bool': return false;
    case 'string': return '';
    case 'list': return [];
    case 'map': return {};
    case 'any': return null;
  }
  const name = f.name!;
  if (schema.enums[name]) return schema.enums[name][0];
  if (name in defaults) return defaultOf(name);
  // Not every choice has a natural first one (`Trigger`, `Move`...).
  const u = schema.unions[name];
  return typed(name, { [u.tag]: Object.keys(u.variants)[0] }, '', []);
}

function fields(spec: Record<string, FieldSchema>, value: Record<string, unknown>, base: Record<string, unknown> | null, path: string, out: Problem[], skip?: string) {
  const res: Record<string, unknown> = {};
  for (const [key, f] of Object.entries(spec)) {
    const at = path ? `${path}.${key}` : key;
    if (value[key] === undefined) {
      if (!base && f.default === undefined && !f.nullable) out.push({ path: at, message: 'is missing' });
      res[key] = base ? clone(base[key]) : zero(f);
    } else res[key] = field(f, value[key], at, out);
  }
  for (const key of Object.keys(value)) {
    if (!(key in spec) && key !== skip) out.push({ path: path ? `${path}.${key}` : key, message: `isn't something a theme has${suggest(key, Object.keys(spec))}` });
  }
  return res;
}

function suggest(word: string, options: string[]): string {
  const w = word.toLowerCase();
  const hit = options.find((o) => o.toLowerCase() === w) ?? options.find((o) => o.toLowerCase().startsWith(w.slice(0, 3)));
  return hit ? `. Did you mean "${hit}"?` : '';
}

function field(f: FieldSchema, value: unknown, path: string, out: Problem[]): unknown {
  if (value === null) {
    if (f.nullable || f.t === 'any') return null;
    out.push({ path, message: `should be ${kindWord[f.t]}` });
    return zero(f);
  }
  const ok = {
    int: typeof value === 'number' && Number.isInteger(value) && value >= 0,
    number: typeof value === 'number' && Number.isFinite(value),
    bool: typeof value === 'boolean',
    string: typeof value === 'string',
    list: Array.isArray(value),
    map: isObj(value),
    any: true,
    ref: true,
  }[f.t];
  if (!ok) {
    out.push({ path, message: `should be ${kindWord[f.t]}` });
    return zero(f);
  }
  if (f.t === 'list') return (value as unknown[]).map((v, i) => field(f.of!, v, `${path}[${i}]`, out));
  if (f.t === 'map') return Object.fromEntries(Object.entries(value as object).map(([k, v]) => [k, field(f.of!, v, `${path}.${k}`, out)]));
  if (f.t === 'ref') return typed(f.name!, value, path, out);
  return f.t === 'any' ? clone(value) : value;
}

function typed(name: string, value: unknown, path: string, out: Problem[]): unknown {
  const options = schema.enums[name];
  if (options) {
    if (options.includes(value as string)) return value;
    out.push({ path, message: `should be one of: ${options.join(', ')}` });
    return options[0];
  }
  if (!isObj(value)) {
    out.push({ path, message: 'should be an object { }' });
    return defaultOf(name);
  }
  const union = schema.unions[name];
  if (!union) return fields(schema.structs[name], value, defaults[name] as Record<string, unknown>, path, out);
  const kind = value[union.tag] as string;
  const variant = union.variants[kind];
  if (!variant) {
    out.push({ path: path ? `${path}.${union.tag}` : union.tag, message: `should be one of: ${Object.keys(union.variants).join(', ')}` });
    return zero({ t: 'ref', name });
  }
  const spec = variant.fields ?? schema.structs[variant.flatten!];
  const base = variant.flatten ? (defaults[variant.flatten] as Record<string, unknown>) : null;
  return { [union.tag]: kind, ...fields(spec, value, base, path, out, union.tag) };
}

/** Fills in everything a partial file leaves out, and lists what looks wrong. */
export function complete<T>(name: string, value: unknown): { value: T; problems: Problem[] } {
  const problems: Problem[] = [];
  return { value: typed(name, value, '', problems) as T, problems };
}

export const completeTheme = (v: unknown) => complete<Theme>('Theme', v);

/** A default variant of a tagged union, e.g. `variant('Content', 'gauge')`. */
export function variant<T extends { type: string }>(union: 'Content' | 'Fill' | 'Wallpaper' | 'Action' | 'Look' | 'Move' | 'Trigger' | 'Condition' | 'Do', type: T['type'], over: object = {}): T {
  const { value } = complete<T>(union, { type, ...over });
  return value;
}

let counter = 0;
/** Short id, unique within one editing session and unlikely to clash with a file's own ids. */
export const uid = (prefix: string) => `${prefix}-${(++counter).toString(36)}${Math.random().toString(36).slice(2, 6)}`;

export const newWidget = (over: Partial<Widget> = {}): Widget => ({ ...defaultOf<Widget>('Widget'), id: uid('widget'), ...over });
export const newLayer = (content: Content, over: Partial<Layer> = {}): Layer => ({ ...defaultOf<Layer>('Layer'), id: uid('layer'), content, ...over });
export const solid = (color: string): Fill => ({ type: 'solid', color });

export function slug(name: string): string {
  return name.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 48) || 'theme';
}

export const newSlot = (source: Wallpaper, monitor: number | null = null): WallpaperSlot => ({ monitor, source, dim: 0 });
/** The wallpaper a given monitor shows, and how dark. */
export const slotFor = (theme: Theme, monitor: number): WallpaperSlot => theme.wallpapers.find((w) => w.monitor === monitor) ?? theme.wallpapers.find((w) => w.monitor === null) ?? theme.wallpapers[0] ?? newSlot({ type: 'color', color: '$bg' });
export const wallpaperFor = (theme: Theme, monitor: number): Wallpaper => slotFor(theme, monitor).source;
