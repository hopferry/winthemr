/** Calls into the Rust side. In a plain browser (`npm run dev`) samples answer instead. */
import { assets } from '$lib/render/images'
import type { Choices, Folder, Info, Progress } from './types'

export interface Setup {
  info(): Promise<Info>
  ready(): Promise<void>
  pickFolder(): Promise<Folder | null>
  checkFolder(dir: string): Promise<Folder>
  install(choices: Choices, onProgress: (p: Progress) => void): Promise<string[]>
  uninstall(dir: string, removeData: boolean, onProgress: (p: Progress) => void): Promise<string[]>
  finish(open: string | null): Promise<void>
  setAutostart(dir: string, on: boolean): Promise<boolean>
  minimize(): Promise<void>
  /** Where the page can load `builtin:<kind>/<id>` from. */
  assetUrl(ref: string): string | null
}

async function connect(): Promise<Setup> {
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) return (await import('./samples')).samples
  const { invoke, Channel } = await import('@tauri-apps/api/core')
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const channel = (onProgress: (p: Progress) => void) => {
    const c = new Channel<Progress>()
    c.onmessage = onProgress
    return c
  }
  return {
    info: () => invoke('info'),
    ready: () => invoke('ready'),
    pickFolder: () => invoke('pick_folder'),
    checkFolder: (dir) => invoke('check_folder', { dir }),
    install: (choices, onProgress) => invoke('install', { choices, progress: channel(onProgress) }),
    uninstall: (dir, removeData, onProgress) => invoke('uninstall', { dir, removeData, progress: channel(onProgress) }),
    finish: (open) => invoke('finish', { open }),
    setAutostart: (dir, on) => invoke('set_autostart', { dir, on }),
    minimize: () => getCurrentWindow().minimize(),
    assetUrl: (ref) => (ref.startsWith('builtin:') ? `http://builtin.localhost/${ref.slice(8)}` : null),
  }
}

export const setup = connect().then((s) => {
  assets.use({
    url: s.assetUrl,
    text: async (ref) => {
      const answer = await fetch(s.assetUrl(ref) ?? '')
      if (!answer.ok) throw new Error(`${ref} is missing`)
      return answer.text()
    },
  })
  return s
})
