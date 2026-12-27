import type { Dock, Event as EngineEvent, StartMenu, Stats, Taskbar, Theme, Wallpaper, Widget, Problem } from '$lib/model';
import type { CursorArt } from '$lib/render/cursors';

export interface WidgetPreset { id: string; name: string; category: string; description: string; widget: Widget }
export interface WallpaperPreset { id: string; name: string; description: string; tags: string[]; wallpaper: Wallpaper }
export interface LaunchPreset { id: string; name: string; description: string; taskbar: Taskbar | null; start: StartMenu | null; dock: Dock | null }
export interface SoundPack { id: string; name: string; description: string; silent: boolean; events: Record<string, string> }
export interface ShaderPreset { id: string; source: string }

/** Everything that ships inside WinThemr. */
export interface Content {
  themes: Theme[]; widgets: WidgetPreset[]; wallpapers: WallpaperPreset[]; launchers: LaunchPreset[];
  cursors: CursorArt[]; sounds: SoundPack[]; shaders: ShaderPreset[]; images: string[]; icons: string[];
}

/** A shared file that has been looked at but not added yet. */
export interface Incoming { token: string; file: string; bytes: number; assets: number; theme: Theme; problems: Problem[]; replaces: boolean }

export type AssetKind = 'image' | 'video' | 'shader' | 'cursor' | 'icon' | 'sound' | 'font';
export type EngineState = 'off' | 'starting' | 'on' | 'missing';

export interface Engine {
  state(): Promise<EngineState>;
  preview(theme: Theme): Promise<void>;
  cancelPreview(): Promise<void>;
  /** Returns what could not be applied, in plain words. */
  apply(theme: Theme): Promise<string[]>;
  restore(): Promise<string[]>;
  editMode(on: boolean): Promise<void>;
  pause(on: boolean): Promise<void>;
  stats(): Promise<Stats | null>;
  onEvent(fn: (e: EngineEvent) => void): void;
}

export interface Backend {
  content(): Promise<Content>;
  library(): Promise<Theme[]>;
  /** Id of the theme now on the desktop. */
  applied(): Promise<string | null>;
  save(theme: Theme): Promise<void>;
  /** Copies a theme and its files under a new id. */
  duplicate(from: string, theme: Theme): Promise<void>;
  remove(id: string): Promise<void>;
  /** Undoes `remove`, until the app closes. */
  bringBack(id: string): Promise<void>;
  assetUrl(ref: string, root: string): string | null;
  assetText(ref: string, root: string): Promise<string>;
  /** Stores a file in the theme and returns its reference. */
  addAsset(root: string, name: string, bytes: Uint8Array): Promise<string>;
  pickAsset(root: string, kind: AssetKind): Promise<string | null>;
  /** Null when the user changed their mind. */
  exportTheme(theme: Theme, preview: Uint8Array | null): Promise<string | null>;
  pickImport(): Promise<Incoming | null>;
  acceptImport(token: string): Promise<Theme>;
  dropImport(token: string): Promise<void>;
  /** Files dropped on the window or double-clicked in Explorer. */
  onIncoming(got: (i: Incoming) => void, failed: (message: string) => void, dragging: (over: boolean) => void): void;
  /** Whether the look comes back by itself after signing in to Windows. */
  autostart(): Promise<boolean>;
  setAutostart(on: boolean): Promise<void>;
  engine: Engine;
  window: { minimize(): void; toggleMaximize(): void; close(): Promise<void>; onMaximized(fn: (on: boolean) => void): void; onClose(fn: () => Promise<void>): void };
}
