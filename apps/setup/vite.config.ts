import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [svelte()],
  // Samples for `npm run dev` are read from the repo's content folder.
  server: { port: 5173, strictPort: true, fs: { allow: ['../..'] } },
  build: { target: 'edge120', assetsInlineLimit: 0 },
})
