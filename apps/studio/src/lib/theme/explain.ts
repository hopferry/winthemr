// What a shared theme would do, in plain words, for the import screen.
import type { Action, Rule, Scene, Theme, Widget, WindowMove } from '$lib/model';
import { LAYOUT_NAMES } from './feels';

export interface Change { icon: 'image' | 'moon' | 'widgets' | 'taskbar' | 'start' | 'dock' | 'mouse' | 'window' | 'bell' | 'lock' | 'terminal' | 'keyboard' | 'scene' | 'music' | 'star'; title: string; detail: string }
export interface Ask { title: string; detail: string }

const PERMISSION: Record<string, string> = { network: 'go online', media: 'control your music', launch: 'open apps and links', clipboard: 'read what you copy' };
const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const list = (items: string[]) => (items.length < 2 ? items.join('') : `${items.slice(0, -1).join(', ')} and ${items.at(-1)}`);

/** Also those of the other half of the day. While that is switched off it changes nothing yet, but one click shows it. */
const walls = (t: Theme, all = true) => [...t.wallpapers, ...(t.dayNight && (all || t.dayNight.on) ? t.dayNight.other.wallpapers : [])];
const scenes = (t: Theme, all = true): Scene[] => walls(t, all).flatMap((w) => (w.source.type === 'scene' ? [w.source] : []));
const plays = (r: Rule) => r.run.some((s) => s.do.type === 'sound');

export function changes(t: Theme): Change[] {
  const out: Change[] = [];
  const kinds: Record<string, string> = { color: 'a plain colour', gradient: 'a gradient', image: 'a picture', video: 'a video', shader: 'moving light', particles: 'moving particles', slideshow: 'a slideshow' };
  const shown = walls(t, false), d = t.dayNight;
  if (shown.some((w) => w.source.type !== 'scene')) out.push({ icon: 'image', title: 'Wallpaper', detail: list([...new Set(shown.filter((w) => w.source.type !== 'scene').map((w) => kinds[w.source.type] ?? 'something new'))]) });
  for (const s of scenes(t, false)) out.push({ icon: 'scene', title: 'Living wallpaper', detail: `${count(s.actors.length, 'actor')}${s.pages.length > 1 ? ` on ${s.pages.length} pages` : ''}, ${s.animated ? (s.interactive ? 'moves, and you can play with it' : 'moves by itself') : s.interactive ? 'waits for your clicks' : 'a still picture'}` });
  if (d?.on) out.push({ icon: 'moon', title: 'Day and night', detail: `${d.other.wallpapers.length ? 'other colours and wallpapers' : 'other colours'} ${d.main === 'day' ? 'at night' : 'by day'}, ${d.when === 'sun' ? 'with the sun where you are' : `from ${d.main === 'day' ? d.nightFrom : d.dayFrom}`}${d.windows ? '. Windows goes light and dark with it' : ''}` });
  if (t.widgets.length) out.push({ icon: 'widgets', title: count(t.widgets.length, 'widget'), detail: list(t.widgets.slice(0, 4).map((w) => w.name).concat(t.widgets.length > 4 ? [`${t.widgets.length - 4} more`] : [])) });
  const bar = t.taskbar;
  const answers = [bar.magnify > 1 && 'its icons grow under the pointer', bar.wheel === 'volume' && 'the wheel turns the volume'].filter((x) => !!x);
  if (bar.styled || answers.length || bar.alignment !== null || bar.autoHide !== null || bar.showSearch !== null || bar.showTaskView !== null || bar.showWidgetsButton !== null) out.push({ icon: 'taskbar', title: 'Taskbar', detail: bar.styled && bar.mode === 'hidden' ? 'hidden' : [bar.styled ? `new look, ${bar.mode}` : answers.length ? '' : 'a few settings', ...answers].filter(Boolean).join(', ') });
  if (t.start.mode !== 'windows') out.push({ icon: 'start', title: 'Start menu', detail: t.start.mode === 'styled' ? 'new colours' : `its own menu, ${t.start.layout} layout` });
  if (t.dock.enabled) out.push({ icon: 'dock', title: 'Dock', detail: `${t.dock.edge} of the screen${t.dock.replaceTaskbar ? ', instead of the taskbar' : ''}` });
  const m = t.mouse, mouse = [(m.cursors || m.size !== null) && 'new pointers', m.trail && 'a trail', m.click && 'click effects', (m.speed !== null || m.acceleration !== null || m.scrollLines !== null || m.doubleClickMs !== null) && 'speed settings', m.swapButtons !== null && 'swapped buttons'].filter(Boolean) as string[];
  if (mouse.length) out.push({ icon: 'mouse', title: 'Mouse', detail: list(mouse) });
  const w = t.windows, win = [(w.accent || w.darkApps !== null || w.darkSystem !== null || w.accentOnTaskbar !== null || w.accentOnTitleBars !== null) && 'colours', (w.borderColor || w.inactiveBorderColor || w.titleBarColor || w.titleTextColor) && 'borders', w.corners && 'corners', w.backdrop && 'backgrounds', (w.transparency !== null || w.animations !== null) && 'effects', w.inactiveOpacity !== null && 'see-through windows'].filter(Boolean) as string[];
  if (win.length) out.push({ icon: 'window', title: 'Windows', detail: list(win) });
  const a = t.arrange, films = [['open', a.open], ['close', a.close], ['minimise', a.minimise], ['come back', a.restore]].filter(([, m]) => (m as WindowMove).effect !== 'windows').map(([n]) => n as string);
  if (a.layout !== 'free') out.push({ icon: 'window', title: 'Window layout', detail: `puts your windows in order by itself (${LAYOUT_NAMES[a.layout]?.toLowerCase() ?? a.layout})` });
  if (films.length) out.push({ icon: 'window', title: 'Window motion', detail: `new ways for windows to ${list(films)}` });
  const pack = t.icons.pack;
  if (pack && (pack.builtin || Object.keys(pack.files).length)) out.push({ icon: 'star', title: 'Icons', detail: `new ones ${list([pack.taskbar && 'on the taskbar', pack.desktop && 'on the desktop', pack.dock && 'in the dock and Start'].filter((x) => x !== false)) || 'kept ready'}` });
  if (t.icons.showDesktopIcons !== null || t.icons.desktopSize !== null || t.icons.hideShortcutArrow !== null || Object.keys(t.icons.system).length) out.push({ icon: 'window', title: 'Desktop icons', detail: t.icons.showDesktopIcons === false ? 'hidden' : 'new look' });
  if (t.sounds.pack || Object.keys(t.sounds.events).length) out.push({ icon: 'bell', title: 'Sounds', detail: t.sounds.pack ? `${t.sounds.pack} set` : count(Object.keys(t.sounds.events).length, 'sound') });
  const noises = [...t.rules, ...scenes(t).flatMap((s) => s.rules)].filter(plays).length;
  if (noises) out.push({ icon: 'bell', title: 'Sound effects', detail: `for ${count(noises, 'thing')} that can happen` });
  const songs = t.audio.music.reduce((n, p) => n + p.tracks.length, 0);
  if (songs) out.push({ icon: 'music', title: 'Music', detail: `${count(songs, 'track')}${t.audio.music.some((p) => p.auto) ? ', starts by itself' : ''}` });
  if (t.lockScreen.image) out.push({ icon: 'lock', title: 'Lock screen', detail: 'a new picture' });
  if (t.terminal) out.push({ icon: 'terminal', title: 'Terminal', detail: 'a colour scheme' });
  if (t.hotkeys.length) out.push({ icon: 'keyboard', title: count(t.hotkeys.length, 'shortcut'), detail: list(t.hotkeys.slice(0, 3).map((h) => h.keys)) });
  return out;
}

const wants = (w: Widget) => list(w.permissions.map((p) => PERMISSION[p] ?? p));

/** Things worth a second look before saying yes. */
export function asks(t: Theme): Ask[] {
  const out: Ask[] = t.widgets.filter((w) => w.script || w.permissions.length).map((w) => ({ title: w.name, detail: w.permissions.length ? `runs a small script that wants to ${wants(w)}` : 'runs a small script, with no special access' }));
  for (const s of scenes(t)) if (s.script || s.permissions.length) out.push({ title: 'The scene', detail: s.permissions.length ? `runs a small script that wants to ${list(s.permissions.map((p) => PERMISSION[p] ?? p))}` : 'runs a small script, with no special access' });
  const targets = new Set<string>();
  const look = (a: Action | null) => { if (a?.type === 'open' && a.target) targets.add(a.target); };
  for (const w of t.widgets) for (const l of w.layers) { look(l.onClick); if (l.content.type === 'launcher') l.content.items.forEach((i) => look(i.action)); }
  t.dock.items.forEach((i) => look(i.action)); t.start.pinned.forEach((i) => look(i.action)); t.hotkeys.forEach((h) => look(h.action));
  for (const r of [...t.rules, ...scenes(t).flatMap((s) => s.rules)]) for (const s of r.run) if (s.do.type === 'act') look(s.do.action);
  for (const s of scenes(t)) for (const a of s.actors) if (a.look.type === 'layers') for (const l of a.look.layers) look(l.onClick);
  if (targets.size) out.push({ title: count(targets.size, 'shortcut'), detail: `can open ${list([...targets].slice(0, 3).concat(targets.size > 3 ? [`${targets.size - 3} more`] : []))}. WinThemr asks you the first time.` });
  return out;
}

const FILES: Record<string, [string, string?]> = { picture: ['picture'], sound: ['sound'], font: ['font'], video: ['video'], pointer: ['pointer'], shader: ['shader'], other: ['other file'] };
/** "5 pictures, 2 sounds and a font" */
export const inside = (files: Record<string, number>) => list(Object.entries(FILES).filter(([k]) => files[k]).map(([k, [one, many]]) => count(files[k], one, many)));

export const size = (bytes: number) => (bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`);
