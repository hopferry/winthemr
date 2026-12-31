// The theme being edited, what is selected in it, and undo.
import { clone, newSlot, uid, wallpaperFor, type Event as EngineEvent, type Layer, type MainSide, type Theme, type Wallpaper, type Widget } from '$lib/model';
import { place, moveTo, type Screen } from '$lib/render/place';
import { closedAt, openedAt, opposite } from '$lib/theme/daynight';
import { History } from './history';

export type Panel = 'look' | 'wallpaper' | 'scene' | 'widgets' | 'taskbar' | 'start' | 'dock' | 'mouse' | 'windows' | 'motion' | 'sounds' | 'icons' | 'hotkeys' | 'speed' | 'about';

const SETTLE = 350;

class Doc {
  /** Changed directly by controls; `watch` turns that into history and saves. */
  theme = $state<Theme | null>(null);
  selected = $state<string[]>([]);
  /** The widget whose layers are open, and the chosen layers in it. */
  inside = $state<string | null>(null);
  layers = $state<string[]>([]);
  panel = $state<Panel>('look');
  monitor = $state(0);
  screen = $state<Screen>({ w: 1920, h: 1080 });
  canUndo = $state(false);
  canRedo = $state(false);
  saving = $state(false);
  onSave: (t: Theme) => Promise<void> = async () => {};
  onChange: () => void = () => {};

  private history = new History('');
  private timer = 0;
  private stop: (() => void) | null = null;
  private lastSaved = '';
  /** A finger or button is down: one drag becomes one undo step. */
  private held = false;
  /**
   * Set while the other side of a look with a day and a night is open. `theme`
   * is then told from that side, so every panel changes it without knowing.
   * What is saved, applied and undone is always `whole()`.
   */
  private away: { view: string; home: Theme } | null = null;

  open(theme: Theme) {
    this.stop?.();
    const copy = clone(theme);
    // Hand-made files may leave ids out; selection and undo need them.
    for (const w of copy.widgets) { w.id ||= uid('widget'); for (const l of w.layers) l.id ||= uid('layer'); }
    this.theme = copy;
    this.away = null;
    this.selected = []; this.layers = []; this.inside = null; this.monitor = 0; this.panel = 'look';
    const first = JSON.stringify(this.theme);
    this.history = new History(first);
    this.lastSaved = first;
    this.flags();
    const hold = () => { this.held = true; }, release = (e: Event) => { if (e.type !== 'blur' || e.target === window) this.held = false; };
    addEventListener('pointerdown', hold, true);
    for (const e of ['pointerup', 'pointercancel', 'blur']) addEventListener(e, release, true);
    this.stop = $effect.root(() => {
      let seen = false;
      $effect(() => {
        JSON.stringify(this.theme); // Reads every field, so any change lands here.
        if (!seen) { seen = true; return; }
        this.onChange();
        this.saving = true;
        clearTimeout(this.timer);
        const later = () => { if (this.held) this.timer = window.setTimeout(later, 60); else void this.settle(); };
        this.timer = window.setTimeout(later, SETTLE);
      });
      return () => { removeEventListener('pointerdown', hold, true); for (const e of ['pointerup', 'pointercancel', 'blur']) removeEventListener(e, release, true); };
    });
  }

  private flags() { this.canUndo = this.history.canUndo; this.canRedo = this.history.canRedo; }

  /** Turns pending changes into one undo step and saves them. */
  async settle() {
    clearTimeout(this.timer);
    if (!this.theme) return;
    const now = JSON.stringify(this.whole());
    this.history.commit(now);
    this.flags();
    if (now !== this.lastSaved) { this.lastSaved = now; await this.onSave(JSON.parse(now) as Theme); }
    this.saving = false;
  }

  async close() { await this.settle(); this.stop?.(); this.stop = null; this.theme = null; }

  /** What is on screen: one side of it. */
  plain(): Theme { return JSON.parse(JSON.stringify(this.theme)) as Theme; }
  /** What belongs in the file, whichever side is open. */
  whole(): Theme {
    const t = this.plain(), away = this.away;
    if (!away) return t;
    // Untouched, it is exactly what it was.
    return JSON.stringify(t) === away.view ? clone(away.home) : closedAt(t, away.home);
  }

  /** The side that is open, and what a preview has to show. */
  get side(): MainSide { return this.theme?.dayNight?.main ?? 'day'; }
  get night(): boolean | null { return this.theme?.dayNight?.on ? this.side === 'night' : null; }
  /** The side that the theme itself is. */
  get home(): MainSide { return this.away ? opposite(this.side) : this.side; }
  openSide(side: MainSide) {
    if (!this.theme?.dayNight?.on || side === this.side) return;
    const home = this.whole();
    if (this.away) { this.away = null; this.theme = home; return; }
    const view = openedAt(home);
    this.away = { view: JSON.stringify(view), home };
    this.theme = view;
  }
  /** For changes to the two sides themselves. */
  atHome(change: (t: Theme) => void) {
    const side = this.side;
    this.openSide(this.home);
    if (this.theme) change(this.theme);
    this.openSide(side);
  }

  undo() { void this.settle().then(() => this.restoreTo(this.history.undo())); }
  redo() { void this.settle().then(() => this.restoreTo(this.history.redo())); }
  private restoreTo(state: string | null) {
    if (state === null) return;
    const side = this.side;
    this.away = null;
    this.theme = JSON.parse(state) as Theme;
    this.openSide(side);
    this.selected = this.selected.filter((id) => this.widget(id));
    if (this.inside && !this.widget(this.inside)) this.inside = null;
    this.flags();
  }

  widget(id: string | null): Widget | undefined { return id ? this.theme?.widgets.find((w) => w.id === id) : undefined; }
  get one(): Widget | undefined { return this.selected.length === 1 ? this.widget(this.selected[0]) : undefined; }
  get open_(): Widget | undefined { return this.widget(this.inside); }
  get chosen(): Widget[] { return this.selected.map((id) => this.widget(id)!).filter(Boolean); }
  get layer(): Layer | undefined { return this.layers.length === 1 ? this.open_?.layers.find((l) => l.id === this.layers[0]) : undefined; }

  get wallpaper(): Wallpaper { return this.theme ? wallpaperFor(this.theme, this.monitor) : { type: 'color', color: '$bg' }; }
  setWallpaper(w: Wallpaper) {
    const t = this.theme;
    if (!t) return;
    const own = t.wallpapers.find((s) => s.monitor === this.monitor);
    const all = t.wallpapers.find((s) => s.monitor === null);
    // How dark it is was meant for the one before.
    if (own ?? all) Object.assign((own ?? all)!, { source: w, dim: 0 }); else t.wallpapers.push(newSlot(w));
  }

  add(w: Widget) {
    if (!this.theme) return;
    const copy = clone(w);
    copy.id = uid(w.name.toLowerCase().replace(/[^a-z0-9]+/g, '-') || 'widget');
    copy.monitor = this.monitor;
    copy.layers.forEach((l) => { l.id ||= uid('layer'); });
    this.theme.widgets.push(copy);
    this.selected = [copy.id];
  }

  duplicate() {
    if (!this.theme) return;
    const copies = this.chosen.map((w) => { const c = clone(w); c.id = uid('widget'); const at = place(c, this.screen); moveTo(c, this.screen, at.x + 24, at.y + 24); return c; });
    this.theme.widgets.push(...copies);
    this.selected = copies.map((c) => c.id);
  }
  removeSelected() {
    if (!this.theme) return;
    this.theme.widgets = this.theme.widgets.filter((w) => !this.selected.includes(w.id));
    this.selected = [];
  }
  /** Moves the selection up or down the stack. */
  stack(where: 'front' | 'back' | 'up' | 'down') { if (this.theme) restack(this.theme.widgets, this.selected, where); }
  stackLayers(where: 'front' | 'back' | 'up' | 'down') { if (this.open_) restack(this.open_.layers, this.layers, where); }

  enter(id: string) { this.inside = id; this.selected = [id]; this.layers = []; this.panel = 'widgets'; for (const l of this.widget(id)?.layers ?? []) l.id ||= uid('layer'); }
  leave() { this.inside = null; this.layers = []; }

  engineEvent(e: EngineEvent) {
    if (e.event === 'widgetSelected' && this.widget(e.id)) { this.selected = [e.id]; this.panel = 'widgets'; }
    if (e.event === 'widgetMoved') { const w = this.widget(e.id); if (w) Object.assign(w, { x: e.x, y: e.y, width: e.width, height: e.height, scale: e.scale, monitor: e.monitor }); }
  }
}

export function restack<T extends { id: string }>(list: T[], ids: string[], where: 'front' | 'back' | 'up' | 'down') {
  const chosen = new Set(ids);
  if (where === 'front' || where === 'back') {
    const mine = list.filter((x) => chosen.has(x.id)), rest = list.filter((x) => !chosen.has(x.id));
    list.splice(0, list.length, ...(where === 'front' ? [...rest, ...mine] : [...mine, ...rest]));
    return;
  }
  const step = where === 'up' ? 1 : -1;
  const order = list.map((_, i) => i);
  if (step > 0) order.reverse();
  for (const i of order) {
    const j = i + step;
    if (chosen.has(list[i].id) && j >= 0 && j < list.length && !chosen.has(list[j].id)) [list[i], list[j]] = [list[j], list[i]];
  }
}

export const doc = new Doc();
