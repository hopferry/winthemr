/** Stands in for the Rust side while designing in a browser. Not part of the built app. */
import type { Setup } from './setup'
import type { Info, Look, Progress, Theme } from './types'

const themes = import.meta.glob<Theme>('../../../../content/themes/*.json', { eager: true, import: 'default' })
const shaders = import.meta.glob<string>('../../../../content/shaders/*.hlsl', { eager: true, import: 'default', query: '?raw' })

const defaults = {
  widgets: [],
  taskbar: { styled: false, mode: 'full', alignment: null, background: { type: 'glass', tint: '$surface' }, radius: 0 },
  dock: { enabled: false, edge: 'bottom', background: { type: 'glass', tint: '$surface' }, radius: 22, replaceTaskbar: false },
}

const invented: Theme[] = [
  ['Aurora', 'Northern lights over a quiet night.', '#6EE7B7', '#818CF8', '#07111F', 'aurora'],
  ['Peach fuzz', 'Warm, soft and a little silly.', '#FF9E7D', '#FF5C8A', '#2B1420', 'silk'],
  ['Deep sea', 'Slow blue water.', '#22D3EE', '#2563EB', '#051225', 'abyss'],
  ['Matcha', 'Calm greens for long days.', '#B5D99C', '#4D8B5A', '#101A12', 'pond'],
  ['Night shift', 'Neon signs after rain.', '#FF4FD8', '#22E6FF', '#0D0518', 'nightdrive'],
].map(([name, description, accent, accent2, bg, shader]) => ({
  meta: { id: name.toLowerCase().replace(' ', '-'), name, description },
  palette: { accent, accent2, bg, surface: '#1B1D2ECC', text: '#F4F5FF', muted: '#9AA0BF' },
  wallpapers: [{ source: { type: 'shader', asset: `builtin:shader/${shader}` } }],
}) as unknown as Theme)

const found = Object.values(themes)
const looks: Look[] = (found.length ? found : invented).slice(0, 5).map((t) => {
  const theme = { ...defaults, ...t, taskbar: { ...defaults.taskbar, ...t.taskbar }, dock: { ...defaults.dock, ...t.dock } } as Theme
  const source = theme.wallpapers?.[0]?.source
  const id = source?.type === 'shader' ? source.asset.replace('builtin:shader/', '') : ''
  return { theme, shader: Object.entries(shaders).find(([path]) => path.endsWith(`/${id}.hlsl`))?.[1] ?? null }
})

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
  minimize: async () => {},
}
