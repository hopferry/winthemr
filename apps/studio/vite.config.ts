import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';
import { apps } from './vite.apps';
import tauri from './src-tauri/tauri.conf.json' with { type: 'json' };

const here = (p: string) => fileURLToPath(new URL(p, import.meta.url));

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
