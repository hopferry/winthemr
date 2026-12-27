/** Calls into the Rust side. In a plain browser (`npm run dev`) samples answer instead. */
import type { Choices, Folder, Info, Progress } from './types'

export interface Setup {
  info(): Promise<Info>
  ready(): Promise<void>
  pickFolder(): Promise<Folder | null>
  checkFolder(dir: string): Promise<Folder>
  install(choices: Choices, onProgress: (p: Progress) => void): Promise<string[]>
  uninstall(dir: string, removeData: boolean, onProgress: (p: Progress) => void): Promise<string[]>
  finish(open: string | null): Promise<void>
  minimize(): Promise<void>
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
    minimize: () => getCurrentWindow().minimize(),
  }
}

export const setup = connect()
