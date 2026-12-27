// Bundles the studio's renderer for use in a page. Needs `npm ci` in apps/studio.
import { readFileSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { CONTENT } from './chrome.mjs';

const STUDIO = join(CONTENT, '../apps/studio/');
const { rolldown } = await import(pathToFileURL(createRequire(join(STUDIO, 'package.json')).resolve('rolldown')).href);

// The studio imports a few text files the way Vite allows.
const raw = { name: 'raw', resolveId: (id, from) => (id.endsWith('?raw') ? join(dirname(from), id) : null), load: (id) => (id.endsWith('?raw') ? `export default ${JSON.stringify(readFileSync(id.slice(0, -4), 'utf8'))}` : null) };

export async function desktopScript() {
  const bundle = await rolldown({ input: fileURLToPath(new URL('desktop.ts', import.meta.url)), resolve: { alias: { $lib: join(STUDIO, 'src/lib') } }, transform: { define: { __MOCK__: 'true' } }, plugins: [raw], logLevel: 'silent' });
  const { output } = await bundle.generate({ format: 'iife', name: 'desktop' });
  await bundle.close();
  return `window.files=${JSON.stringify(builtinFiles())};${output[0].code.replaceAll('</script', '<\\/script')}`;
}

function builtinFiles() {
  const all = {};
  const add = (folder, kind, make) => { for (const f of readdirSync(join(CONTENT, folder))) { const [, id, ext] = /^(.*)\.(\w+)$/.exec(f) ?? []; if (id && ext !== 'md') all[`builtin:${kind}/${id}`] = make(readFileSync(join(CONTENT, folder, f)), ext); } };
  const data = (bytes, ext) => `data:image/${{ svg: 'svg+xml', jpg: 'jpeg' }[ext] ?? ext};base64,${bytes.toString('base64')}`;
  add('shaders', 'shader', (b) => b.toString('utf8'));
  add('images', 'image', data);
  add('icons', 'icon', data);
  return all;
}
