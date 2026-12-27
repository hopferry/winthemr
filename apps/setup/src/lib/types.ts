import type { Theme } from '$lib/model'

export interface Info {
  uninstall: boolean
  version: string
  installed: string | null
  newer: boolean
  dir: string
  sizeMb: number
  autostart: boolean
  desktopShortcut: boolean
  looks: Theme[]
  notice: string | null
  demo: string | null
}

export interface Progress { percent: number; label: string }
export interface Choices { dir: string; theme: string | null; autostart: boolean; desktopShortcut: boolean; allowDowngrade: boolean }
export interface Folder { dir: string; problem: string | null }
export interface Problem { message: string; log: string | null }
