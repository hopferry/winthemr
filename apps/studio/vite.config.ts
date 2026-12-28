import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import tauri from './src-tauri/tauri.conf.json' with { type: 'json' };

const here = (p: string) => fileURLToPath(new URL(p, import.meta.url));

/** `virtual:apps`: which app is what, straight from the engine's table. */
const APPS = here('../../crates/theme/src/iconpack.rs');
const apps = {
  name: 'apps', resolveId: (id: string) => (id === 'virtual:apps' ? '\0apps' : undefined),
  load(id: string) {
    if (id !== '\0apps') return;
    const text = readFileSync(APPS, 'utf8'), from = text.indexOf('pub const APPS'), table = text.slice(from, text.indexOf('\n];', from));
    const all = [...table.matchAll(/\("(\w+)", &\[([^\]]*)\]\)/g)].map(([, role, names]) => [role, [...names.matchAll(/"([^"]*)"/g)].map((m) => m[1])]);
    if (all.length < 20) throw new Error('The table of apps in iconpack.rs has a new shape');
    return `export default ${JSON.stringify(all)}`;
  },
};

export default defineConfig({
  plugins: [svelte(), apps],
  resolve: { alias: { $lib: here('./src/lib') }, conditions: process.env.VITEST ? ['browser'] : undefined },
  // Tauri sets this variable; without it the app runs on its pretend backend.
  define: { __MOCK__: JSON.stringify(!process.env.TAURI_ENV_PLATFORM) },
  // The gallery reads the shared built-in content, which lives beside the app.
  server: { port: 5173, strictPort: true, fs: { allow: [here('../..')] } },
  // Browser tests run under the same rules as the real window.
  preview: { port: 4173, strictPort: true, headers: { 'Content-Security-Policy': tauri.app.security.csp } },
  build: { target: 'es2023', sourcemap: false, chunkSizeWarningLimit: 700 },
  test: { include: ['tests/unit/**/*.test.ts'] },
});
