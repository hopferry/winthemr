/** Stands in for the Rust side while designing in a browser. Not part of the built app. */
import { completeTheme } from '$lib/model'
import type { Setup } from './setup'
import type { Info, Progress } from './types'

const themes = import.meta.glob('../../../../content/themes/*.json', { eager: true, import: 'default' })
const files = import.meta.glob<string>('../../../../content/{shaders,images,iconpacks}/**/*.{hlsl,jpg,png}', { eager: true, import: 'default', query: '?url' })

/** The first ones that `FAVOURITES` in core/src/looks.rs names. */
const looks = ['pocket-harbour', 'northern-lights', 'grand-hotel', 'slow-train', 'linen']
  .map((id) => Object.entries(themes).find(([path]) => path.endsWith(`/${id}.json`))?.[1])
  .filter((theme) => theme).map((theme) => completeTheme(theme).value)

const query = new URLSearchParams(location.search)
const info: Info = {
  uninstall: query.has('uninstall'), version: '0.1.0', installed: query.get('installed'), newer: query.has('newer'),
  dir: 'C:\\Users\\Sam\\AppData\\Local\\Programs\\WinThemr', sizeMb: 48, autostart: false, desktopShortcut: false,
  looks, notice: query.get('notice'), demo: query.get('screen'),
}

async function pretend(onProgress: (p: Progress) => void, labels: string[]) {
  for (let percent = 0; percent <= 100; percent += 4) {
    onProgress({ percent, label: labels[Math.min(labels.length - 1, Math.floor((percent / 100) * labels.length))] })
    await new Promise((r) => setTimeout(r, 90))
  }
  return []
}

export const samples: Setup = {
  info: async () => info,
  ready: async () => {},
  pickFolder: async () => ({ dir: 'D:\\Apps\\WinThemr', problem: null }),
  checkFolder: async (dir) => ({ dir, problem: null }),
  install: (_, onProgress) => pretend(onProgress, ['Unpacking', 'Moving in', 'Telling Windows']),
  uninstall: (_, __, onProgress) => pretend(onProgress, ['Putting your desktop back', 'Removing WinThemr']),
  finish: async () => {},
  setAutostart: async () => true,
  minimize: async () => {},
  assetUrl: (ref) => Object.entries(files).find(([path]) => path.includes(`/${ref.replace(/^builtin:(\w+)\//, '$1s/')}.`))?.[1] ?? null,
}
