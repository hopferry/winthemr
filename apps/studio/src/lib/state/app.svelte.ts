// What the window shows, and everything that talks to the PC.
import { backend, connect, type Content, type EngineState, type Incoming, type Update } from '$lib/backend';
import { clone, completeTheme, slug, type Theme } from '$lib/model';
import { SampleData } from '$lib/render/data';
import { assets } from '$lib/render/images';
import { doc } from './doc.svelte';
import { knowPacks } from '$lib/render/packs';
import { files } from './files.svelte';
import { fromPicture } from './picture.svelte';

export type Screen = 'home' | 'edit' | 'incoming';
export type Level = 'easy' | 'studio' | 'code';
export type Mode = 'auto' | 'light' | 'dark';
export interface Toast { id: number; text: string; tone: 'plain' | 'good' | 'bad'; action?: { label: string; run: () => void } }

const remember = <T>(key: string, fallback: T): T => { try { return (JSON.parse(localStorage.getItem(`wt.${key}`) ?? 'null') as T) ?? fallback; } catch { return fallback; } };
const save = (key: string, value: unknown) => localStorage.setItem(`wt.${key}`, JSON.stringify(value));

// Tests freeze the clock so screenshots stay the same.
const frozen = new URLSearchParams(location.search).get('now');
export const sample = new SampleData(frozen ? new Date(frozen) : undefined);

class App {
  screen = $state<Screen>('home');
  level = $state<Level>(remember('level', 'easy'));
  mode = $state<Mode>(remember('mode', 'auto'));
  welcomed = $state(remember('welcomed', false));
  content = $state.raw<Content>({ themes: [], widgets: [], wallpapers: [], launchers: [], cursors: [], sounds: [], shaders: [], moves: [], images: [], icons: [], soundFiles: [], music: [], ruleSets: [], iconPacks: [] });
  library = $state.raw<Theme[]>([]);
  /** Id of the theme now on the real desktop. */
  applied = $state<string | null>(null);
  /** Id of the look that was put away when WinThemr stopped. */
  resting = $state<string | null>(null);
  engine = $state<EngineState>('off');
  working = $state<'apply' | 'restore' | 'repair' | 'export' | null>(null);
  incoming = $state.raw<Incoming | null>(null);
  dragging = $state(false);
  arranging = $state(false);
  maximized = $state(false);
  livePreview = $state(remember('live', true));
  toasts = $state<Toast[]>([]);
  systemDark = $state(matchMedia('(prefers-color-scheme: dark)').matches);
  calm = $state(matchMedia('(prefers-reduced-motion: reduce)').matches);
  dark = $derived(this.mode === 'auto' ? this.systemDark : this.mode === 'dark');
  private toastId = 0;
  private previewing = false;

  autostart = $state(false);
  /** Setup and Task Manager can change it too, so it is read, not remembered. */
  async checkAutostart() { try { this.autostart = await backend.autostart(); } catch (e) { console.warn(e); } }
  async setAutostart(on: boolean) {
    this.autostart = on;
    try { await backend.setAutostart(on); } catch (e) { this.fail('Could not change that.', e); }
    await this.checkAutostart();
  }
  version = $state('');
  update = $state.raw<Update | null>(null);
  /** Percent of the download; null while nothing is being updated. */
  updating = $state<number | null>(null);
  checkingUpdate = $state(false);
  autoUpdate = $state(remember('updates', true));
  setAutoUpdate(on: boolean) { this.autoUpdate = on; save('updates', on); if (on) void this.checkUpdate(false); }
  /** Asks GitHub; by itself at most once a day, and then without a word if it does not work. */
  async checkUpdate(asked: boolean) {
    if (this.checkingUpdate || this.updating !== null) return;
    if (!asked && (!this.autoUpdate || Date.now() - remember('updateChecked', 0) < 864e5)) return;
    this.checkingUpdate = true;
    try {
      this.update = await backend.checkUpdate();
      // A version that is waiting is offered at every start, not once a day.
      save('updateChecked', this.update ? 0 : Date.now());
      if (asked && !this.update) this.toast(`WinThemr ${this.version} is the newest version`, 'good');
    } catch (e) { if (asked) this.fail('Could not look for updates.', e); else console.warn('Updates', e); }
    this.checkingUpdate = false;
  }
  async installUpdate() {
    if (!this.update || this.updating !== null || this.working) return;
    this.updating = 0;
    try {
      await doc.settle();
      save('updatingTo', this.update.version);
      await backend.installUpdate((p) => (this.updating = p));
      this.updating = 100;
      // Setup closes this window within seconds. If it could not, the button is there again.
      setTimeout(() => { if (this.updating === 100) { this.updating = null; this.toast('The update did not start. Please try again.', 'bad'); } }, 60_000);
    } catch (e) { this.updating = null; save('updatingTo', null); this.fail('Could not update.', e); }
  }
  /** After a restart by setup: says how it went. */
  async greetVersion() {
    this.version = await backend.version().catch(() => '');
    const wanted = remember<string | null>('updatingTo', null);
    if (!wanted) return;
    save('updatingTo', null);
    if (wanted === this.version) this.toast(`WinThemr is now version ${this.version}`, 'good'); else this.toast('The update did not work, so you still have the version from before. Nothing is lost.', 'bad');
  }
  setMode(m: Mode) { this.mode = m; save('mode', m); }
  setLevel(l: Level) { this.level = l; save('level', l); }
  setLive(on: boolean) { this.livePreview = on; save('live', on); if (on) this.previewSoon(); else void this.stopPreview(); }
  finishWelcome() { this.welcomed = true; save('welcomed', true); }

  toast(text: string, tone: Toast['tone'] = 'plain', action?: Toast['action']) {
    const id = ++this.toastId;
    this.toasts = [...this.toasts.slice(-2), { id, text, tone, action }];
    setTimeout(() => this.dismiss(id), tone === 'bad' ? 9000 : 5000);
  }
  dismiss(id: number) { this.toasts = this.toasts.filter((t) => t.id !== id); }
  private fail(what: string, e: unknown) { console.error(what, e); this.toast(`${what} ${e instanceof Error ? e.message : String(e)}`.trim(), 'bad'); }

  isMine(id: string) { return this.library.some((t) => t.meta.id === id); }
  find(id: string) { return this.library.find((t) => t.meta.id === id) ?? this.content.themes.find((t) => t.meta.id === id); }

  /** A free id and name for a new theme. */
  private fresh(name: string): { id: string; name: string } {
    const taken = new Set([...this.library, ...this.content.themes].map((t) => t.meta.id));
    let n = 1, id = slug(name), shown = name;
    while (taken.has(id)) { n++; shown = `${name} ${n}`; id = slug(shown); }
    return { id, name: shown };
  }

  /** Puts a copy into the library, with the files of the theme it came from. */
  private async copyOf(theme: Theme, name: string) {
    const copy = clone(theme);
    Object.assign(copy.meta, this.fresh(name || 'My theme'), { preview: null });
    // Yours now; a theme from someone else keeps its maker's name.
    if (!this.isMine(theme.meta.id)) copy.meta.author = '';
    await backend.duplicate(theme.meta.id, copy);
    this.library = [copy, ...this.library];
    return copy;
  }

  /** Keeps a mix, which carries the id of the theme it was mixed from. */
  async keep(mix: Theme) { try { return await this.copyOf(mix, mix.meta.name); } catch (e) { this.fail('Could not keep that mix.', e); return null; } }

  /** Shows a look made from a picture on the home screen. Nothing on the PC changes. */
  async fromPicture(pick: boolean) {
    try {
      const held = await fromPicture.make(pick);
      if (held?.others) this.toast(`Made from “${held.name}”. One picture at a time is enough.`);
    } catch (e) { this.toast(e instanceof Error ? e.message : String(e), 'bad'); }
  }

  /** Opens a theme for editing. Built-in ones are copied first. */
  async edit(theme: Theme) {
    try {
      doc.open(this.isMine(theme.meta.id) ? theme : await this.copyOf(theme, `My ${theme.meta.name}`));
      this.screen = 'edit';
    } catch (e) { this.fail('Could not open that theme.', e); }
  }

  async duplicate(theme: Theme) {
    try {
      this.toast(`Made ${(await this.copyOf(theme, theme.meta.name)).meta.name}`, 'good');
    } catch (e) { this.fail('Could not copy that theme.', e); }
  }

  async remove(theme: Theme) {
    try {
      await backend.remove(theme.meta.id);
      this.library = this.library.filter((t) => t.meta.id !== theme.meta.id);
      this.toast(`${theme.meta.name} is gone`, 'plain', { label: 'Undo', run: () => void backend.bringBack(theme.meta.id).then(() => (this.library = [theme, ...this.library]), (e) => this.fail('Could not bring it back.', e)) });
    } catch (e) { this.fail('Could not delete that theme.', e); }
  }

  /** Autosave: called by the open document a moment after each change. */
  async saved(theme: Theme) {
    try {
      await backend.save(theme);
      this.library = this.library.some((t) => t.meta.id === theme.meta.id) ? this.library.map((t) => (t.meta.id === theme.meta.id ? theme : t)) : [theme, ...this.library];
    } catch (e) { this.fail('Could not save.', e); }
  }

  private previewTimer = 0;
  previewSoon() {
    if (!this.livePreview || this.screen !== 'edit' || !doc.theme) return;
    clearTimeout(this.previewTimer);
    this.previewTimer = window.setTimeout(() => {
      if (!doc.theme) return;
      this.previewing = true;
      backend.engine.preview(doc.whole(), doc.night).then(() => this.checkEngine(), (e) => { console.warn('Live preview', e); void this.checkEngine(); });
    }, 180);
  }
  /** Widgets are being dragged on the real desktop. Moves come back as events. */
  async arrange(on: boolean) {
    try {
      if (on) { this.previewing = true; await backend.engine.preview(doc.whole(), doc.night); }
      await backend.engine.editMode(on);
      this.arranging = on;
      if (on) this.toast('Drag widgets on your desktop. Moves show up here too.');
    } catch (e) { this.arranging = false; this.fail('Could not do that.', e); }
    void this.checkEngine();
  }

  async stopPreview() {
    if (this.arranging) { this.arranging = false; await backend.engine.editMode(false).catch((e) => console.warn(e)); }
    clearTimeout(this.previewTimer);
    if (!this.previewing) return;
    this.previewing = false;
    await backend.engine.cancelPreview().catch((e) => console.warn(e));
  }

  async apply(theme: Theme) {
    if (this.working) return;
    this.working = 'apply';
    try {
      const warnings = await backend.engine.apply(theme);
      this.applied = theme.meta.id;
      this.resting = null;
      this.previewing = false;
      await this.checkAutostart();
      if (warnings.length) this.toast(`On, except: ${warnings.join(' ')}`, 'bad');
      else this.toast(`${theme.meta.name} is on your desktop`, 'good', { label: 'Back to normal', run: () => void this.restore() });
    } catch (e) { this.fail('Could not apply it.', e); }
    this.working = null;
    void this.checkEngine();
  }

  /** For when Start or the taskbar does not react, whoever is to blame. */
  async repair() {
    if (this.working) return;
    this.working = 'repair';
    try { await backend.repairShell(); this.toast('Start and the taskbar have been restarted', 'good'); } catch (e) { this.fail('Could not restart them.', e); }
    this.working = null;
  }
  async restore() {
    if (this.working) return;
    this.working = 'restore';
    try {
      const warnings = await backend.engine.restore();
      this.applied = this.resting = null;
      this.previewing = false;
      await this.checkAutostart();
      if (warnings.length) this.toast(`Almost everything is back. ${warnings.join(' ')}`, 'bad'); else this.toast('Windows looks like it did before WinThemr', 'good');
    } catch (e) { this.fail('Could not put everything back.', e); }
    this.working = null;
  }

  async goHome() {
    await doc.close();
    await this.stopPreview();
    this.screen = 'home';
  }

  show(incoming: Incoming) {
    if (this.incoming) void backend.dropImport(this.incoming.token);
    this.incoming = { ...incoming, theme: completeTheme(incoming.theme).value };
    this.screen = 'incoming';
  }
  async pickImport() { try { const got = await backend.pickImport(); if (got) this.show(got); } catch (e) { this.fail('Could not open that file.', e); } }
  async accept(then: 'keep' | 'apply' | 'edit') {
    if (!this.incoming) return;
    try {
      const theme = await backend.acceptImport(this.incoming.token);
      this.library = [theme, ...this.library.filter((t) => t.meta.id !== theme.meta.id)];
      this.incoming = null;
      this.screen = 'home';
      if (then === 'apply') await this.apply(theme); else if (then === 'edit') await this.edit(theme); else this.toast(`${theme.meta.name} is in your library`, 'good');
    } catch (e) { this.fail('Could not add it.', e); }
  }
  async refuse() {
    if (this.incoming) await backend.dropImport(this.incoming.token).catch(() => {});
    this.incoming = null;
    this.screen = 'home';
  }

  async checkEngine() {
    this.engine = await backend.engine.state().catch(() => 'off' as const);
    // It can also be quit from its icon by the clock.
    if (!this.working) try { ({ on: this.applied, resting: this.resting } = await backend.applied()); } catch (e) { console.warn(e); }
  }
  /** Colours and pointers without wallpaper and widgets are half a look. */
  async makeWhole() {
    await this.checkEngine();
    if (!this.applied || this.engine !== 'off') return;
    await backend.engine.wake().catch((e) => console.warn(e));
    await this.checkEngine();
  }
}
export const app = new App();
doc.onSave = (t) => app.saved(t);
doc.onChange = () => app.previewSoon();

export async function start() {
  await connect();
  assets.use({ url: (r, root) => backend.assetUrl(r, root), text: (r, root) => backend.assetText(r, root) });
  const watch = (q: string, set: (on: boolean) => void) => matchMedia(q).addEventListener('change', (e) => set(e.matches));
  watch('(prefers-color-scheme: dark)', (on) => (app.systemDark = on));
  watch('(prefers-reduced-motion: reduce)', (on) => (app.calm = on));
  try {
    let now;
    [app.content, app.library, now] = await Promise.all([backend.content(), backend.library(), backend.applied(), app.checkAutostart()]);
    app.applied = now.on; app.resting = now.resting;
    knowPacks(app.content.iconPacks);
  } catch (e) { console.error(e); app.toast('Could not read your themes.', 'bad'); }
  void app.makeWhole();
  window.addEventListener('focus', () => { void app.checkEngine(); void app.checkAutostart(); });
  void app.greetVersion().then(() => app.checkUpdate(false));
  backend.onIncoming((i) => app.show(i), (m) => app.toast(m, 'bad'), (on) => { app.dragging = on; files.over(on); });
  backend.onDropped((at) => {
    if (app.screen === 'home') { void app.fromPicture(false); return; }
    if (!files.wanted || !doc.theme) { app.toast(doc.theme ? 'This page has no place for that. Icons, Sounds and Scene do.' : 'Decide about this theme first, then drop your file.', 'bad'); return; }
    files.drop(doc.theme.meta.id, at).catch((e) => app.toast(String(e instanceof Error ? e.message : e), 'bad'));
  });
  backend.window.onMaximized((on) => (app.maximized = on));
  // Leaving must not leave a half-made look on the desktop.
  backend.window.onClose(async () => { await doc.close(); await app.stopPreview(); });
  backend.engine.onEvent((e) => {
    if (e.event === 'hookDisabled') app.toast(`The taskbar is back to normal: ${e.reason}`, 'bad'); else if (e.event === 'notice') app.toast(e.message); else doc.engineEvent(e);
  });
}
