// What a shared theme would do, in plain words, for the import screen.
import type { Action, Theme, Widget } from '$lib/model';

export interface Change { icon: 'image' | 'widgets' | 'taskbar' | 'start' | 'dock' | 'mouse' | 'window' | 'bell' | 'lock' | 'terminal' | 'keyboard'; title: string; detail: string }
export interface Ask { title: string; detail: string }

const PERMISSION: Record<string, string> = { network: 'go online', media: 'control your music', launch: 'open apps and links', clipboard: 'read what you copy' };
const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const list = (items: string[]) => (items.length < 2 ? items.join('') : `${items.slice(0, -1).join(', ')} and ${items.at(-1)}`);

export function changes(t: Theme): Change[] {
  const out: Change[] = [];
  const kinds: Record<string, string> = { color: 'a plain colour', gradient: 'a gradient', image: 'a picture', video: 'a video', shader: 'a living scene', particles: 'moving particles', slideshow: 'a slideshow' };
  if (t.wallpapers.length) out.push({ icon: 'image', title: 'Wallpaper', detail: list([...new Set(t.wallpapers.map((w) => kinds[w.source.type]))]) });
  if (t.widgets.length) out.push({ icon: 'widgets', title: count(t.widgets.length, 'widget'), detail: list(t.widgets.slice(0, 4).map((w) => w.name).concat(t.widgets.length > 4 ? [`${t.widgets.length - 4} more`] : [])) });
  const bar = t.taskbar;
  if (bar.styled || bar.alignment !== null || bar.autoHide !== null || bar.showSearch !== null || bar.showTaskView !== null || bar.showWidgetsButton !== null) out.push({ icon: 'taskbar', title: 'Taskbar', detail: bar.styled ? (bar.mode === 'hidden' ? 'hidden' : `new look, ${bar.mode}`) : 'a few settings' });
  if (t.start.mode !== 'windows') out.push({ icon: 'start', title: 'Start menu', detail: t.start.mode === 'styled' ? 'new colours' : `its own menu, ${t.start.layout} layout` });
  if (t.dock.enabled) out.push({ icon: 'dock', title: 'Dock', detail: `${t.dock.edge} of the screen${t.dock.replaceTaskbar ? ', instead of the taskbar' : ''}` });
  const m = t.mouse, mouse = [(m.cursors || m.size !== null) && 'new pointers', m.trail && 'a trail', m.click && 'click effects', (m.speed !== null || m.acceleration !== null || m.scrollLines !== null || m.doubleClickMs !== null) && 'speed settings', m.swapButtons !== null && 'swapped buttons'].filter(Boolean) as string[];
  if (mouse.length) out.push({ icon: 'mouse', title: 'Mouse', detail: list(mouse) });
  const w = t.windows, win = [(w.accent || w.darkApps !== null || w.darkSystem !== null || w.accentOnTaskbar !== null || w.accentOnTitleBars !== null) && 'colours', (w.borderColor || w.titleBarColor || w.titleTextColor) && 'borders', w.corners && 'corners', w.backdrop && 'backgrounds', (w.transparency !== null || w.animations !== null) && 'effects', w.inactiveOpacity !== null && 'see-through windows'].filter(Boolean) as string[];
  if (win.length) out.push({ icon: 'window', title: 'Windows', detail: list(win) });
  if (t.icons.showDesktopIcons !== null || t.icons.desktopSize !== null || t.icons.hideShortcutArrow !== null || Object.keys(t.icons.system).length) out.push({ icon: 'window', title: 'Desktop icons', detail: t.icons.showDesktopIcons === false ? 'hidden' : 'new look' });
  if (t.sounds.pack || Object.keys(t.sounds.events).length) out.push({ icon: 'bell', title: 'Sounds', detail: t.sounds.pack ? `${t.sounds.pack} set` : count(Object.keys(t.sounds.events).length, 'sound') });
  if (t.lockScreen.image) out.push({ icon: 'lock', title: 'Lock screen', detail: 'a new picture' });
  if (t.terminal) out.push({ icon: 'terminal', title: 'Terminal', detail: 'a colour scheme' });
  if (t.hotkeys.length) out.push({ icon: 'keyboard', title: count(t.hotkeys.length, 'shortcut'), detail: list(t.hotkeys.slice(0, 3).map((h) => h.keys)) });
  return out;
}

const wants = (w: Widget) => list(w.permissions.map((p) => PERMISSION[p] ?? p));

/** Things worth a second look before saying yes. */
export function asks(t: Theme): Ask[] {
  const out: Ask[] = t.widgets.filter((w) => w.script || w.permissions.length).map((w) => ({ title: w.name, detail: w.permissions.length ? `runs a small script that wants to ${wants(w)}` : 'runs a small script, with no special access' }));
  const targets = new Set<string>();
  const look = (a: Action | null) => { if (a?.type === 'open' && a.target) targets.add(a.target); };
  for (const w of t.widgets) for (const l of w.layers) { look(l.onClick); if (l.content.type === 'launcher') l.content.items.forEach((i) => look(i.action)); }
  t.dock.items.forEach((i) => look(i.action)); t.start.pinned.forEach((i) => look(i.action)); t.hotkeys.forEach((h) => look(h.action));
  if (targets.size) out.push({ title: count(targets.size, 'shortcut'), detail: `can open ${list([...targets].slice(0, 3).concat(targets.size > 3 ? [`${targets.size - 3} more`] : []))}. WinThemr asks you the first time.` });
  return out;
}

export const size = (bytes: number) => (bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`);
