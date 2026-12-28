import { svelte } from '@sveltejs/vite-plugin-svelte'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vite'
import { apps } from '../studio/vite.apps'

export default defineConfig({
  plugins: [svelte(), apps],
  // Previews are drawn by the studio's renderer, so both show the same picture.
  resolve: { alias: { $lib: fileURLToPath(new URL('../studio/src/lib', import.meta.url)) } },
  server: { port: 5174, strictPort: true, fs: { allow: ['../..'] } },
  build: { target: 'edge120', assetsInlineLimit: 0 },
})
