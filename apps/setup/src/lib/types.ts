/** The parts of a theme that setup's preview uses. The full model is in crates/theme. */
export type Fill =
  | { type: 'none' }
  | { type: 'solid'; color: string }
  | { type: 'linear'; stops: string[]; angle?: number }
  | { type: 'radial'; stops: string[] }
  | { type: 'glass'; blur?: number; tint?: string }

export type Wallpaper =
  | { type: 'color'; color: string }
  | { type: 'gradient'; stops: string[]; angle?: number; animate?: boolean }
  | { type: 'shader'; asset: string; params?: Record<string, number>; colors?: string[] }
  | ({ type: 'particles' } & Particles)
  | { type: 'image' | 'video' | 'slideshow' }

export interface Particles { style: string; count: number; speed: number; size: number; colors: string[]; background: string[] }

export interface TextStyle { font: string; size: number; weight: number; italic: boolean; fill: Fill; align: string; valign: string; letterSpacing: number; glow: number }

export type Content =
  | { type: 'text'; text: string; style?: Partial<TextStyle> }
  | { type: 'shape'; shape: string; fill?: Fill; radius?: number; stroke?: { color: string; width: number } | null }
  | { type: 'gauge'; style?: string; fill?: Fill; track?: string | null; thickness?: number }
  | { type: 'graph' | 'visualizer'; fill?: Fill }
  | { type: 'analogClock'; face?: Fill; hands?: string | null; seconds?: string | null }
  | { type: 'image' | 'icon' | 'calendar' | 'note' | 'launcher' | 'pet' }

export interface Layer { x: number; y: number; width: number; height: number; opacity: number; content: Content }
export interface Widget { anchor: string; x: number; y: number; width: number; height: number; scale: number; opacity: number; layers: Layer[]; props: Record<string, unknown> }

export interface Theme {
  meta: { id: string; name: string; description: string }
  palette: Record<string, string>
  wallpapers: { source: Wallpaper }[]
  widgets: Widget[]
  taskbar: { styled: boolean; mode: string; alignment: string | null; background: Fill; radius: number }
  dock: { enabled: boolean; edge: string; background: Fill; radius: number; replaceTaskbar: boolean }
}

export interface Look { theme: Theme; shader: string | null }

export interface Info {
  uninstall: boolean
  version: string
  installed: string | null
  newer: boolean
  dir: string
  sizeMb: number
  autostart: boolean
  desktopShortcut: boolean
  looks: Look[]
  notice: string | null
  demo: string | null
}

export interface Progress { percent: number; label: string }
export interface Choices { dir: string; theme: string | null; autostart: boolean; desktopShortcut: boolean; allowDowngrade: boolean }
export interface Folder { dir: string; problem: string | null }
export interface Problem { message: string; log: string | null }
