// Bundles the studio's renderer for use in a page. Needs `npm ci` in apps/studio.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { CONTENT } from './chrome.mjs';

const STUDIO = join(CONTENT, '../apps/studio/');
const { rolldown } = await import(pathToFileURL(createRequire(join(STUDIO, 'package.json')).resolve('rolldown')).href);

// The studio imports a few text files and one program the way Vite allows.
const raw = {
  name: 'raw',
  resolveId: (id, from) => (/\?(raw|url)$/.test(id) ? join(dirname(from), id) : null),
  load: (id) => (id.endsWith('?raw') ? `export default ${JSON.stringify(readFileSync(id.slice(0, -4), 'utf8'))}`
    : id.endsWith('.wasm?url') ? `export default "data:application/wasm;base64,${readFileSync(id.slice(0, -4)).toString('base64')}"` : null),
};

/** The engine's table of apps, as in the studio's vite.config.ts. */
const apps = {
  name: 'apps', resolveId: (id) => (id === 'virtual:apps' ? '\0apps' : null),
  load(id) {
    if (id !== '\0apps') return null;
    const all = readFileSync(join(CONTENT, '../crates/theme/src/iconpack.rs'), 'utf8'), from = all.indexOf('pub const APPS'), table = all.slice(from, all.indexOf('\n];', from));
    return `export default ${JSON.stringify([...table.matchAll(/\("(\w+)", &\[([^\]]*)\]\)/g)].map(([, role, names]) => [role, [...names.matchAll(/"([^"]*)"/g)].map((m) => m[1])]))}`;
  },
};

/** `used`: text that names the built-in files the page needs; without it, all are sent. */
export async function desktopScript(used) {
  const bundle = await rolldown({ input: fileURLToPath(new URL('desktop.ts', import.meta.url)), resolve: { alias: { $lib: join(STUDIO, 'src/lib') } }, transform: { define: { __MOCK__: 'true' } }, plugins: [raw, apps], logLevel: 'silent' });
  const { output } = await bundle.generate({ format: 'iife', name: 'desktop' });
  await bundle.close();
  return `window.files=${JSON.stringify(builtinFiles(used))};${output[0].code.replaceAll('</script', '<\\/script')}`;
}

function builtinFiles(used) {
  const wanted = (kind, id) => !used || kind === 'font' || new RegExp(`builtin:${kind}/${id}["}]`).test(used) || (kind === 'iconpack' && used.includes(id.split('/')[0])) || used.includes(`builtin:${kind}/${id.replace(/[^/]*$/, '')}{`);
  const all = {}, TYPES = { svg: 'image/svg+xml', jpg: 'image/jpeg', png: 'image/png', ttf: 'font/ttf', otf: 'font/otf' };
  const add = (folder, kind) => {
    const root = join(CONTENT, folder);
    if (!existsSync(root)) return;
    for (const f of readdirSync(root, { recursive: true }).map((f) => f.replaceAll('\\', '/'))) {
      const [, id, ext] = /^(.*)\.(\w+)$/.exec(f) ?? [];
      if (!id || id.startsWith('preview/') || !(ext === 'hlsl' || ext in TYPES) || !wanted(kind, id)) continue;
      const bytes = readFileSync(join(root, f));
      all[`builtin:${kind}/${id}`] = ext === 'hlsl' ? bytes.toString('utf8') : `data:${TYPES[ext]};base64,${bytes.toString('base64')}`;
    }
  };
  add('shaders', 'shader'); add('images', 'image'); add('icons', 'icon'); add('iconpacks', 'iconpack'); add('fonts', 'font');
  return all;
}
