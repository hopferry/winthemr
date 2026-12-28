// Bundles the studio's renderer for use in a page. Needs `npm ci` in apps/studio.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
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
  const all = {}, TYPES = { svg: 'image/svg+xml', jpg: 'image/jpeg', png: 'image/png', ttf: 'font/ttf', otf: 'font/otf' };
  const add = (folder, kind) => {
    const root = join(CONTENT, folder);
    if (!existsSync(root)) return;
    for (const f of readdirSync(root, { recursive: true }).map((f) => f.replaceAll('\\', '/'))) {
      const [, id, ext] = /^(.*)\.(\w+)$/.exec(f) ?? [];
      if (!id || id.startsWith('preview/') || !(ext === 'hlsl' || ext in TYPES)) continue;
      const bytes = readFileSync(join(root, f));
      all[`builtin:${kind}/${id}`] = ext === 'hlsl' ? bytes.toString('utf8') : `data:${TYPES[ext]};base64,${bytes.toString('base64')}`;
    }
  };
  add('shaders', 'shader'); add('images', 'image'); add('icons', 'icon'); add('iconpacks', 'iconpack'); add('fonts', 'font');
  return all;
}
