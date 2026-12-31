// The real thing: thin calls into src-tauri. Paths never reach this side; a
// theme's files are named by library id plus asset reference.
import { Channel, convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { Event as EngineEvent, SunTimes, Theme } from '$lib/model';
import type { Applied, Backend, Content, EngineState, Held, Incoming, InstalledApp, OwnFont, Update } from './types';

const win = getCurrentWindow();

export const backend: Backend = {
  content: () => invoke<Content>('content'),
  library: () => invoke<Theme[]>('library'),
  applied: () => invoke<Applied>('applied'),
  save: (theme) => invoke('save', { theme }),
  duplicate: (from, theme) => invoke('duplicate', { from, theme }),
  remove: (id) => invoke('remove', { id }),
  bringBack: (id) => invoke('bring_back', { id }),
  assetUrl: (ref, root) => (ref ? convertFileSrc(`${root || '-'}/${ref}`, 'wt') : null),
  assetText: (reference, root) => invoke<string>('asset_text', { reference, root }),
  addAsset: (root, name, bytes) => invoke<string>('add_asset', bytes, { headers: { root, name: encodeURIComponent(name) } }),
  pickAsset: (root, kind) => invoke<string | null>('pick_asset', { root, kind }),
  themeFonts: (root) => invoke<OwnFont[]>('theme_fonts', { root }),
  exportTheme: (theme, preview) => invoke<string | null>('export_theme', { theme, preview: preview && Array.from(preview) }),
  pickImport: () => invoke<Incoming | null>('pick_import'),
  acceptImport: (token) => invoke<Theme>('accept_import', { token }),
  dropImport: (token) => invoke('drop_import', { token }),
  onIncoming(got, failed, dragging) {
    void listen<Incoming>('incoming', (e) => got(e.payload));
    void listen<string>('incoming-failed', (e) => failed(e.payload));
    void listen<boolean>('dragging', (e) => dragging(e.payload));
    // Files that opened the app waited for this window to be ready.
    void invoke('take_launch_files');
  },
  onDropped: (fn) => void listen<[number, number]>('dropped', (e) => fn({ x: e.payload[0], y: e.payload[1] })),
  keepDropped: (root) => invoke<string[]>('keep_dropped', { root }),
  holdPicture: (pick) => invoke<Held | null>('hold_picture', { pick }),
  autostart: () => invoke<boolean>('autostart'),
  setAutostart: (on) => invoke('set_autostart', { on }),
  apps: () => invoke<InstalledApp[]>('installed_apps'),
  repairShell: () => invoke('repair_shell'),
  version: () => invoke<string>('version'),
  checkUpdate: () => invoke<Update | null>('check_update'),
  installUpdate(tell) { const progress = new Channel<number>(); progress.onmessage = tell; return invoke('install_update', { progress }); },
  engine: {
    state: () => invoke<EngineState>('engine_state'),
    wake: () => invoke('engine_wake'),
    preview: (theme, night) => invoke('engine_preview', { theme, night }),
    cancelPreview: () => invoke('engine_cancel_preview'),
    apply: (theme) => invoke<string[]>('engine_apply', { theme }),
    restore: () => invoke<string[]>('engine_restore'),
    editMode: (on) => invoke('engine_edit_mode', { on }),
    pause: (on) => invoke('engine_pause', { on }),
    sun: (city) => invoke<SunTimes>('engine_sun', { city }),
    stats: () => invoke('engine_stats'),
    onEvent: (fn) => void listen<EngineEvent>('engine-event', (e) => fn(e.payload)),
  },
  window: {
    minimize: () => void win.minimize(),
    toggleMaximize: () => void win.toggleMaximize(),
    close: () => win.close(),
    onMaximized: (fn) => { const tell = async () => fn(await win.isMaximized()); void tell(); void win.onResized(tell); },
    onClose: (fn) => void win.onCloseRequested(async (e) => { e.preventDefault(); try { await fn(); } finally { await win.destroy(); } }),
  },
};
