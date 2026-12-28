// Turns crates/theme/src/{model,audio,scene,ipc}.rs into TypeScript types plus a small
// runtime schema (used to check and complete hand-written JSON).
// `node scripts/gen-types.mjs` writes the file; a unit test calls `generate()`
// and fails when the committed output is out of date.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = new URL('../../../', import.meta.url);
const outFile = new URL('../src/lib/model/generated.ts', import.meta.url);

const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const lowerFirst = (s) => s[0].toLowerCase() + s.slice(1);

/** Splits on commas that are not nested in brackets, generics or quotes. */
function splitTop(src) {
  const out = [];
  let depth = 0, cur = '', quoted = false;
  for (let i = 0; i < src.length; i++) {
    const c = src[i];
    if (c === '"' && src[i - 1] !== '\\') quoted = !quoted;
    if (quoted) { cur += c; continue; }
    if ('<([{'.includes(c)) depth++;
    if ('>)]}'.includes(c)) depth--;
    if (c === ',' && depth === 0) { out.push(cur); cur = ''; } else cur += c;
  }
  out.push(cur);
  return out.map((s) => s.trim()).filter(Boolean);
}

/** Text between the bracket at `open` and its partner. */
function block(src, open) {
  let depth = 0;
  for (let i = open; i < src.length; i++) {
    if (src[i] === '{') depth++;
    if (src[i] === '}' && --depth === 0) return src.slice(open + 1, i);
  }
  throw new Error('Unbalanced braces in Rust source');
}

function parseType(rust, aliases) {
  rust = rust.trim().replace(/^(?:\w+::)+/, '');
  const array = rust.match(/^\[(\w+);\s*(\d+)\]$/);
  if (array) return { t: 'list', of: parseType(array[1], aliases), length: Number(array[2]) };
  const generic = rust.match(/^(\w+)<(.*)>$/s);
  if (generic) {
    const [, name, inner] = generic;
    if (name === 'Option') return { ...parseType(inner, aliases), nullable: true };
    if (name === 'Box') return parseType(inner, aliases);
    if (name === 'Vec') return { t: 'list', of: parseType(inner, aliases) };
    if (name === 'BTreeMap') return { t: 'map', of: parseType(splitTop(inner)[1], aliases) };
    throw new Error(`Unknown generic ${rust}`);
  }
  if (/^[ui]\d+$/.test(rust)) return { t: 'int' };
  if (/^f\d+$/.test(rust)) return { t: 'number' };
  if (rust === 'bool') return { t: 'bool' };
  if (rust === 'String') return { t: 'string' };
  if (rust === 'Value') return { t: 'any' };
  if (aliases[rust]) return { t: 'string', alias: rust };
  if (/^[A-Z]\w*$/.test(rust)) return { t: 'ref', name: rust };
  throw new Error(`Unknown Rust type ${rust}`);
}

function parseFields(body, ctx) {
  const doc = [];
  const clean = body
    .replace(/\/\*\*([\s\S]*?)\*\//g, (_, d) => `\n///${d.trim()}\n`)
    .split('\n').map((l) => l.trim())
    .map((l) => (l.startsWith('///') ? `#[doc=${JSON.stringify(l.slice(3).trim())}]` : l.replace(/\/\/(?!\/).*$/, '')))
    .join(' ');
  const fields = {};
  for (let part of splitTop(clean)) {
    doc.length = 0;
    let dflt;
    let attr, renamed;
    while ((attr = part.match(/^#\[doc=("(?:[^"\\]|\\.)*")\]\s*|^#\[([^\]]*)\]\s*/))) {
      if (attr[1]) doc.push(JSON.parse(attr[1]));
      else {
        renamed ??= attr[2].match(/rename\s*=\s*"(\w+)"/)?.[1];
        const named = attr[2].match(/default\s*=\s*"(\w+)"/);
        if (named) dflt = ctx.fns[named[1]];
        else if (/\bdefault\b/.test(attr[2])) dflt = null; // the type's own default
        if (named && dflt === undefined) throw new Error(`No literal for default fn ${named[1]}`);
      }
      part = part.slice(attr[0].length);
    }
    const m = part.match(/^(?:pub\s+)?(\w+)\s*:\s*([\s\S]+)$/);
    if (!m) throw new Error(`Cannot read field: ${part}`);
    const f = parseType(m[2], ctx.aliases);
    if (doc.length) f.doc = doc.join(' ');
    if (dflt !== undefined) f.default = dflt; // null means "zero value"
    fields[renamed ?? camel(m[1])] = f;
  }
  return fields;
}

export function parseRust(src) {
  src = src.split('#[cfg(test)]')[0];
  const ctx = { aliases: { Color: true, AssetRef: true }, fns: {} };
  for (const m of src.matchAll(/pub type (\w+) = String;/g)) ctx.aliases[m[1]] = true;
  for (const m of src.matchAll(/^fn (\w+)\(\) -> \w+ \{ ([\d.]+) \}/gm)) ctx.fns[m[1]] = Number(m[2]);
  const structs = {}, enums = {}, unions = {};
  for (const m of src.matchAll(/pub (struct|enum) (\w+) \{/g)) {
    const [, kind, name] = m;
    const body = block(src, m.index + m[0].length - 1);
    const attrs = src.slice(0, m.index).split(/\n\s*\n/).pop();
    if (kind === 'struct') { structs[name] = parseFields(body, ctx); continue; }
    const tag = attrs.match(/tag\s*=\s*"(\w+)"/)?.[1];
    const plain = body.replace(/^\s*\/\/.*$/gm, '');
    if (!tag) { enums[name] = splitTop(plain.replace(/#\[[^\]]*\]/g, '')).map(lowerFirst); continue; }
    const variants = {};
    const docs = {};
    for (const line of body.split('\n')) { // remember the comment above each variant
      const d = line.match(/^\s*\/\/\/\s*(.*)$/);
      if (d) { docs._ = `${docs._ ? docs._ + ' ' : ''}${d[1]}`; continue; }
      const v = line.match(/^\s*(?:#\[\w+\]\s*)?([A-Z]\w*)/);
      if (v) { if (docs._) docs[v[1]] = docs._; delete docs._; }
    }
    for (const v of splitTop(plain.trim())) {
      const vm = v.match(/^(?:#\[\w+\]\s*)?(\w+)\s*(?:\{([\s\S]*)\}|\(([\w:<>]+)\))?$/);
      if (!vm) throw new Error(`Cannot read variant: ${v}`);
      const entry = vm[3] ? { flatten: parseType(vm[3], ctx.aliases).name } : { fields: vm[2] ? parseFields(vm[2], ctx) : {} };
      if (docs[vm[1]]) entry.doc = docs[vm[1]];
      variants[lowerFirst(vm[1])] = entry;
    }
    unions[name] = { tag, variants };
  }
  return { structs, enums, unions };
}

function tsType(f) {
  const base = { int: 'number', number: 'number', bool: 'boolean', string: f.alias ?? 'string', any: 'unknown' }[f.t]
    ?? (f.length ? `[${Array(f.length).fill(tsType(f.of)).join(', ')}]` : f.t === 'list' ? `${wrap(tsType(f.of))}[]` : f.t === 'map' ? `Record<string, ${tsType(f.of)}>` : f.name);
  return f.nullable ? `${base} | null` : base;
}
const wrap = (s) => (s.includes('|') ? `(${s})` : s);

function tsFields(fields, indent) {
  return Object.entries(fields).map(([k, f]) =>
    `${f.doc ? `${indent}/** ${f.doc} */\n` : ''}${indent}${k}: ${tsType(f)};`).join('\n');
}

export function generate() {
  const read = (n) => readFileSync(new URL(`crates/theme/src/${n}.rs`, root), 'utf8');
  const parts = ['model', 'audio', 'scene', 'ipc'].map((n) => parseRust(read(n)));
  const model = { structs: {}, enums: {}, unions: {} };
  for (const p of parts.slice(0, 3)) for (const k of Object.keys(model)) Object.assign(model[k], p[k]);
  let out = '// Generated by scripts/gen-types.mjs from crates/theme. Do not edit.\n\n';
  out += 'export type Color = string;\nexport type AssetRef = string;\n\n';
  for (const part of parts) {
    for (const [n, f] of Object.entries(part.structs)) out += `export interface ${n} {\n${tsFields(f, '  ')}\n}\n\n`;
    for (const [n, v] of Object.entries(part.enums)) out += `export type ${n} = ${v.map((x) => `'${x}'`).join(' | ')};\n\n`;
    for (const [n, u] of Object.entries(part.unions)) {
      out += `export type ${n} =\n${Object.entries(u.variants).map(([v, e]) =>
        e.flatten ? `  | ({ ${u.tag}: '${v}' } & ${e.flatten})`
          : `  | { ${u.tag}: '${v}'${Object.entries(e.fields).map(([k, f]) => `; ${k}: ${tsType(f)}`).join('')} }`).join('\n')};\n\n`;
    }
  }
  out += `export interface FieldSchema { t: string; nullable?: boolean; of?: FieldSchema; name?: string; alias?: string; length?: number; doc?: string; default?: number | null }\n`;
  out += `export interface UnionSchema { tag: string; variants: Record<string, { fields?: Record<string, FieldSchema>; flatten?: string; doc?: string }> }\n`;
  out += `export const schema: { structs: Record<string, Record<string, FieldSchema>>; enums: Record<string, string[]>; unions: Record<string, UnionSchema> } = ${JSON.stringify(model, null, 1)};\n`;
  return out;
}

/** Which app is what, for icon packs in the previews. */
export function generateApps() {
  const text = readFileSync(new URL('crates/theme/src/iconpack.rs', root), 'utf8'), table = text.slice(text.indexOf('pub const APPS'), text.indexOf('\n];', text.indexOf('pub const APPS')));
  return `${JSON.stringify(Object.fromEntries([...table.matchAll(/\("(\w+)", &\[([^\]]*)\]\)/g)].map(([, role, apps]) => [role, [...apps.matchAll(/"([^"]*)"/g)].map((m) => m[1])])))}\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  writeFileSync(outFile, generate());
  writeFileSync(new URL('apps.json', outFile), generateApps());
  console.log(`Wrote ${fileURLToPath(outFile)}`);
}
