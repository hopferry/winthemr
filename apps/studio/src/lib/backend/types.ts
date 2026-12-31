import type { Playlist, Rule, Dock, Event as EngineEvent, StartMenu, Stats, SunTimes, Taskbar, Theme, Wallpaper, Widget, Problem } from '$lib/model';
import type { CursorArt } from '$lib/render/cursors';

export interface WidgetPreset { id: string; name: string; category: string; description: string; widget: Widget }
export interface WallpaperPreset { id: string; name: string; description: string; tags: string[]; wallpaper: Wallpaper }
export interface LaunchPreset { id: string; name: string; description: string; taskbar: Taskbar | null; start: StartMenu | null; dock: Dock | null }
export interface SoundPack { id: string; name: string; description: string; silent: boolean; events: Record<string, string> }
/** Rules that are switched on together. */
export interface RuleSet { id: string; name: string; description: string; category: string; rules: Rule[]; music: Playlist[] }
export interface ShaderPreset { id: string; source: string }

/** Everything that ships inside WinThemr. */
export interface Content {
  themes: Theme[]; widgets: WidgetPreset[]; wallpapers: WallpaperPreset[]; launchers: LaunchPreset[];
  cursors: CursorArt[]; sounds: SoundPack[]; shaders: ShaderPreset[]; /** Ways for windows to open and close. */ moves: ShaderPreset[]; images: string[]; icons: string[];
  /** Every built-in sound, such as `wood/ask`. */
  soundFiles: string[]; music: string[]; ruleSets: RuleSet[];
  iconPacks: { id: string; roles: string[] }[];
}

/** A shared file that has been looked at but not added yet. */
export interface Incoming { token: string; file: string; bytes: number; /** How many of each kind: picture, sound, font… */ files: Record<string, number>; theme: Theme; problems: Problem[]; /** What it wanted to open but may not. */ leftOut: string[]; replaces: boolean }

/** A picture that a look is being made from. `root` stands in for the id of that look until it is kept. */
export interface Held { root: string; asset: string; name: string; /** How many files came along and were left alone. */ others: number }

/** A font file inside a theme, and the name texts use for it. */
export interface OwnFont { family: string; asset: string }
/** One app on this PC, as the engine's catalog lists it. `key` is what an icon pack calls it. */
export interface InstalledApp { key: string; name: string; role: string | null; icon: string | null }
export type AssetKind = 'tile' | 'image' | 'video' | 'shader' | 'cursor' | 'icon' | 'sound' | 'font';
export type EngineState = 'off' | 'starting' | 'on' | 'missing';

/** Ids of the look that is on, and of one that was put away when the engine ended. */
export interface Applied { on: string | null; resting: string | null }

export interface Update { version: string; bytes: number }

export interface Engine {
  state(): Promise<EngineState>;
  /** Starts it, so a look that is on is whole again. */
  wake(): Promise<void>;
  /** `night` is the side to show of a look that has two. */
  preview(theme: Theme, night: boolean | null): Promise<void>;
  cancelPreview(): Promise<void>;
  /** Returns what could not be applied, in plain words. */
  apply(theme: Theme): Promise<string[]>;
  restore(): Promise<string[]>;
  editMode(on: boolean): Promise<void>;
  pause(on: boolean): Promise<void>;
  /** What the sun does here today. A city is looked up and kept, an empty one forgotten. */
  sun(city: string | null): Promise<SunTimes>;
  stats(): Promise<Stats | null>;
  onEvent(fn: (e: EngineEvent) => void): void;
}

export interface Backend {
  content(): Promise<Content>;
  library(): Promise<Theme[]>;
  /** Id of the theme now on the desktop. */
  applied(): Promise<Applied>;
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
  themeFonts(root: string): Promise<OwnFont[]>;
  /** Null when the user changed their mind. */
  exportTheme(theme: Theme, preview: Uint8Array | null): Promise<string | null>;
  pickImport(): Promise<Incoming | null>;
  acceptImport(token: string): Promise<Theme>;
  dropImport(token: string): Promise<void>;
  /** Files dropped on the window or double-clicked in Explorer. */
  onIncoming(got: (i: Incoming) => void, failed: (message: string) => void, dragging: (over: boolean) => void): void;
  /** Any other files dropped on the window, and where. They stay on the PC's side until `keepDropped`. */
  onDropped(fn: (at: { x: number; y: number }) => void): void;
  /** Stores the files of the last drop in a theme; returns their references. */
  keepDropped(root: string): Promise<string[]>;
  /** Looks at the first picture of the last drop, or at one the person picks, without adding it to anything. `duplicate` takes it along. */
  holdPicture(pick: boolean): Promise<Held | null>;
  /** Whether the look comes back by itself after signing in to Windows. Applying a look switches it on, unless the person said no. */
  autostart(): Promise<boolean>;
  setAutostart(on: boolean): Promise<void>;
  /** The version of WinThemr that is running. */
  version(): Promise<string>;
  /** A newer version on GitHub, if there is one. */
  checkUpdate(): Promise<Update | null>;
  /** Fetches it and starts its setup, which closes this window and opens the new one. */
  installUpdate(progress: (percent: number) => void): Promise<void>;
  /** Every app on this PC, by name. Takes a moment. */
  apps(): Promise<InstalledApp[]>;
  /** Starts Windows' own Start, search and taskbar afresh. */
  repairShell(): Promise<void>;
  engine: Engine;
  window: { minimize(): void; toggleMaximize(): void; close(): Promise<void>; onMaximized(fn: (on: boolean) => void): void; onClose(fn: () => Promise<void>): void };
}
