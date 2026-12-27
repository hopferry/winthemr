import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';

const here = (p: string) => fileURLToPath(new URL(p, import.meta.url));

export default defineConfig({
  plugins: [svelte()],
  resolve: { alias: { $lib: here('./src/lib') }, conditions: process.env.VITEST ? ['browser'] : undefined },
  // Tauri sets this variable; without it the app runs on its pretend backend.
  define: { __MOCK__: JSON.stringify(!process.env.TAURI_ENV_PLATFORM) },
  // The gallery reads the shared built-in content, which lives beside the app.
  server: { port: 5173, strictPort: true, fs: { allow: [here('../..')] } },
  build: { target: 'es2023', sourcemap: false, chunkSizeWarningLimit: 700 },
  test: { include: ['tests/unit/**/*.test.ts'] },
});
