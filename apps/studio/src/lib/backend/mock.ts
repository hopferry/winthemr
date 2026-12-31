// A pretend PC, so the whole studio runs in a plain browser with `npm run dev`
// and in the browser tests. Reads the real built-in content from disk.
import { clone, completeTheme, complete, defaultOf, slug, type Stats, type Theme, type Event as EngineEvent, type Widget, type Wallpaper, type Dock, type StartMenu, type Taskbar, type Playlist, type Rule } from '$lib/model';
import { sideOf } from '$lib/theme/daynight';
import type { CursorArt } from '$lib/render/cursors';
import { noise } from '$lib/render/rand';
import { APPS } from './mockApps';
import type { AssetKind, Backend, Content, Incoming, LaunchPreset, RuleSet, SoundPack, WallpaperPreset, WidgetPreset } from './types';

const json = <T>(files: Record<string, unknown>) => Object.values(files) as T[];
const themes = import.meta.glob('../../../../../content/themes/*.json', { eager: true, import: 'default' });
const widgets = import.meta.glob('../../../../../content/widgets/*.json', { eager: true, import: 'default' });
const wallpapers = import.meta.glob('../../../../../content/wallpapers/*.json', { eager: true, import: 'default' });
const docks = import.meta.glob('../../../../../content/docks/*.json', { eager: true, import: 'default' });
const cursors = import.meta.glob('../../../../../content/cursors/*.json', { eager: true, import: 'default' });
const sounds = import.meta.glob('../../../../../content/sounds/*.json', { eager: true, import: 'default' });
const ruleSets = import.meta.glob('../../../../../content/rules/*.json', { eager: true, import: 'default' }) as Record<string, unknown>;
const shaders = import.meta.glob('../../../../../content/shaders/*.hlsl', { eager: true, query: '?raw', import: 'default' }) as Record<string, string>;
const moveFiles = import.meta.glob('../../../../../content/moves/*.hlsl', { eager: true, query: '?raw', import: 'default' }) as Record<string, string>;
const files = import.meta.glob('../../../../../content/{images,sounds,music,iconpacks}/**/*.{jpg,png,svg,wav,ogg}', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;

const fontFiles = import.meta.glob('../../../../../content/fonts/**/*.{ttf,otf}', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;

const idOf = (path: string) => path.split('/').pop()!.replace(/\.\w+$/, '');
const names = (folder: string) => Object.keys(files).filter((p) => new RegExp(`content/${folder}/[^/]+$`).test(p)).map(idOf);
const byRef = new Map<string, string>();
for (const [path, url] of Object.entries(files)) {
  const [folder, ...rest] = path.split('content/')[1].replace(/\.\w+$/, '').split('/');
  const kind = { images: 'image', sounds: 'sound', music: 'music', iconpacks: 'iconpack' }[folder]!;
  byRef.set(rest[0] === 'preview' ? `builtin:preview/${rest.slice(1).join('/')}` : `builtin:${kind}/${rest.join('/')}`, url);
}
for (const [path, url] of Object.entries(fontFiles)) byRef.set(`builtin:font/${path.split('content/fonts/')[1].replace(/\.\w+$/, '')}`, url);
// `builtin:icon/<role>` is a picture of the plain pack, as in crates/theme/src/builtin.rs.
for (const [ref, url] of [...byRef]) if (ref.startsWith('builtin:iconpack/linen/')) byRef.set(ref.replace('iconpack/linen', 'icon'), url);
function packs() {
  const all = new Map<string, string[]>();
  for (const ref of byRef.keys()) { const m = /^builtin:iconpack\/([^/]+)\/(.+)$/.exec(ref); if (m) all.set(m[1], [...(all.get(m[1]) ?? []), m[2]]); }
  return [...all].map(([id, roles]) => ({ id, roles }));
}
const shaderById = new Map(Object.entries(shaders).map(([p, s]) => [idOf(p), s]));

const STORE = 'winthemr.mock';
interface Store { library: Theme[]; applied: string | null; resting?: string | null; autostart?: 'on' | 'refused'; city?: string; assets: Record<string, string> }
const store: Store = { library: [], applied: null, assets: {}, ...JSON.parse(localStorage.getItem(STORE) ?? '{}') };
let held: File[] = [];
let droppedHere: ((at: { x: number; y: number }) => void) | null = null;
const keep = () => { try { localStorage.setItem(STORE, JSON.stringify(store)); } catch { /* Big pictures may not fit; fine for a pretend PC. */ } };
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

async function choose(accept: string) {
  const input = Object.assign(document.createElement('input'), { type: 'file', accept });
  return new Promise<File | null>((r) => { input.onchange = () => r(input.files?.[0] ?? null); input.oncancel = () => r(null); input.click(); });
}

/** A theme "from a friend" with everything the import screen has to explain. */
function sample(file: string): Incoming {
  const base = clone(allThemes()[2 % Math.max(1, allThemes().length)] ?? defaultOf<Theme>('Theme'));
  base.meta = { ...base.meta, id: 'rainy-window', name: 'Rainy Window', author: 'Mika', description: 'For slow Sundays. Turn the lights down.', tags: ['cosy', 'dark'], preview: null };
  base.widgets.push({ ...defaultOf<Widget>('Widget'), id: 'rain-radar', name: 'Rain radar', script: 'fn tick() { set("dry", 20); }', permissions: ['network', 'launch'], x: 60, y: 420 });
  base.hotkeys = [{ keys: 'Ctrl+Alt+R', action: { type: 'open', target: 'https://example.org/radar' } }];
  return { token: `t${Date.now()}`, file, bytes: 4_310_000, files: { picture: 5, sound: 2, font: 1 }, theme: base, problems: [], leftOut: ['C:\\Users\\Mika\\Games\\rain.exe', '\\\\mika-pc\\music'], replaces: store.library.some((t) => t.meta.id === 'rainy-window') };
}

let cachedThemes: Theme[] | undefined;
const allThemes = () => (cachedThemes ??= json(themes).map((t) => completeTheme(t).value));
const listeners: ((e: EngineEvent) => void)[] = [];
let paused = false, current: Theme | null = null;
const gone: Theme[] = [];

export const backend: Backend = {
  async content(): Promise<Content> {
    return {
      themes: allThemes(),
      widgets: json<WidgetPreset>(widgets).map((w) => ({ ...w, widget: complete<Widget>('Widget', w.widget).value })),
      wallpapers: json<WallpaperPreset>(wallpapers).map((w) => ({ ...w, tags: w.tags ?? [], wallpaper: complete<Wallpaper>('Wallpaper', w.wallpaper).value })),
      launchers: json<LaunchPreset>(docks).map((d) => ({ ...d, taskbar: d.taskbar ? complete<Taskbar>('Taskbar', d.taskbar).value : null, start: d.start ? complete<StartMenu>('StartMenu', d.start).value : null, dock: d.dock ? complete<Dock>('Dock', d.dock).value : null })),
      cursors: json<CursorArt>(cursors), sounds: json<SoundPack>(sounds).map((s) => ({ ...s, silent: !!s.silent })),
      shaders: [...shaderById].map(([id, source]) => ({ id, source })), moves: Object.entries(moveFiles).map(([p, source]) => ({ id: idOf(p), source })), images: names('images'), icons: [...byRef.keys()].filter((r) => r.startsWith('builtin:icon/')).map((r) => r.slice(13)),
      soundFiles: [...byRef.keys()].filter((r) => r.startsWith('builtin:sound/')).map((r) => r.slice(14)), iconPacks: packs(), music: names('music'),
      ruleSets: json<RuleSet>(ruleSets).map((r) => ({ ...r, description: r.description ?? '', category: r.category ?? '', rules: (r.rules ?? []).map((x) => complete<Rule>('Rule', x).value), music: (r.music ?? []).map((x) => complete<Playlist>('Playlist', x).value) })),
    };
  },
  library: async () => store.library.map((t) => completeTheme(t).value),
  applied: async () => ({ on: store.applied, resting: store.resting ?? null }),
  async save(theme) {
    const at = store.library.findIndex((t) => t.meta.id === theme.meta.id);
    if (at < 0) store.library.unshift(clone(theme)); else store.library[at] = clone(theme);
    keep();
  },
  async duplicate(from, theme) {
    for (const [k, v] of Object.entries(store.assets)) if (k.startsWith(`${from}/`)) store.assets[theme.meta.id + k.slice(from.length)] = v;
    await this.save(theme);
  },
  async remove(id) { gone.push(...store.library.filter((t) => t.meta.id === id)); store.library = store.library.filter((t) => t.meta.id !== id); keep(); },
  async bringBack(id) { const t = gone.findLast((g) => g.meta.id === id); if (t) await this.save(t); },
  assetUrl: (ref, root) => byRef.get(ref) ?? store.assets[`${root}/${ref}`] ?? null,
  async assetText(ref, root) {
    const text = ref.startsWith('builtin:shader/') ? shaderById.get(ref.slice(15)) : decode(store.assets[`${root}/${ref}`]);
    if (text === undefined) throw new Error(`${ref} is missing`);
    return text;
  },
  async addAsset(root, name, bytes) {
    // Like the real one: the name says what is inside, so undo works for files.
    const [, stem, end] = /^(.*?)(?:-[0-9a-f]{8})?(\.\w+)$/.exec(name) ?? ['', name, ''];
    const ref = `assets/${stem}-${(bytes.reduce((h, b) => Math.imul(h ^ b, 16777619), 2166136261) >>> 0).toString(16).padStart(8, '0')}${end}`;
    store.assets[`${root}/${ref}`] = `data:${mime(name)};base64,${btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(''))}`;
    keep();
    return ref;
  },
  async pickAsset(root, kind: AssetKind) {
    const file = await choose({ image: 'image/*', tile: 'image/*,.ico', video: 'video/*', shader: '.hlsl', cursor: '.cur,.ani', icon: '.ico', sound: '.wav,.ogg,.mp3,.m4a,.flac', font: '.ttf,.otf' }[kind]);
    return file && this.addAsset(root, file.name.replace(/[^\w.-]+/g, '-'), new Uint8Array(await file.arrayBuffer()));
  },
  themeFonts: async (root) => Object.keys(store.assets).filter((k) => k.startsWith(`${root}/`) && /\.(ttf|otf|woff2)$/.test(k)).map((k) => { const asset = k.slice(root.length + 1); return { asset, family: asset.slice(7).replace(/(-[0-9a-f]{8})?\.\w+$/, '').replace(/-/g, ' ') }; }),
  async exportTheme(theme, preview) { await wait(500); void preview; return `Documents\\${slug(theme.meta.name)}.winthemr`; },
  async pickImport() { await wait(150); return sample('rainy-window.winthemr'); },
  async acceptImport() { const t = sample('').theme; await this.save(t); return t; },
  async dropImport() {},
  onIncoming(got, failed, dragging) {
    let depth = 0;
    addEventListener('dragenter', (e) => { if (e.dataTransfer?.types.includes('Files')) { depth++; dragging(true); } });
    addEventListener('dragleave', () => { if (depth && !--depth) dragging(false); });
    addEventListener('dragover', (e) => e.preventDefault());
    addEventListener('drop', (e) => {
      e.preventDefault(); depth = 0; dragging(false);
      const f = e.dataTransfer?.files[0];
      if (!f) return;
      if (f.name.endsWith('.winthemr')) got(sample(f.name));
      else if (droppedHere) { held = [...e.dataTransfer!.files]; droppedHere({ x: e.clientX, y: e.clientY }); }
      else failed('That isn’t a .winthemr file.');
    });
  },
  onDropped(fn) { droppedHere = fn; },
  async keepDropped(root) { const list = held; held = []; return Promise.all(list.map(async (f) => this.addAsset(root, f.name.replace(/[^\w.-]+/g, '-'), new Uint8Array(await f.arrayBuffer())))); },
  async holdPicture(pick) {
    const picked = pick ? await choose('image/*') : null, list = pick ? (picked ? [picked] : []) : held;
    held = [];
    if (pick && !picked) return null;
    const file = list.find((f) => /\.(png|jpe?g|webp|gif|bmp|svg)$/i.test(f.name));
    if (!file) throw new Error('WinThemr makes looks from JPG, PNG, WebP, GIF, BMP and SVG pictures.');
    const root = `held.${Date.now()}`;
    return { root, asset: await this.addAsset(root, file.name.replace(/[^\w.-]+/g, '-'), new Uint8Array(await file.arrayBuffer())), name: file.name.replace(/\.\w+$/, ''), others: list.length - 1 };
  },
  autostart: async () => store.autostart === 'on',
  async setAutostart(on) { store.autostart = on ? 'on' : 'refused'; keep(); },
  async apps() { await wait(120); return APPS.map(([name, key, role]) => ({ key, name, role: role || null, icon: byRef.get(`builtin:iconpack/basalt/${role || 'other'}`) ?? null })); },
  async repairShell() { await wait(600); },
  async version() { return '0.3.0'; },
  // `?update` in the address shows how a new version is offered.
  async checkUpdate() { await wait(200); return location.search.includes('update') ? { version: '0.4.0', bytes: 150e6 } : null; },
  async installUpdate(tell) { for (let p = 0; p <= 100; p += 20) { tell(p); await wait(60); } },
  engine: {
    state: async () => 'on',
    async wake() {},
    async preview(theme, night) { current = sideOf(theme, night ?? false); },
    async cancelPreview() { current = null; },
    async apply(theme) { await wait(650); store.applied = theme.meta.id; store.resting = null; store.autostart ??= 'on'; current = theme; keep(); return []; },
    async restore() { await wait(500); store.applied = store.resting = null; if (store.autostart === 'on') delete store.autostart; keep(); return []; },
    async editMode() {},
    async pause(on) { paused = on; },
    // Knows two places; `?nowhere` in the address is a PC without a region.
    async sun(city) {
      await wait(150);
      if (city && /^atlantis$/i.test(city)) throw new Error('WinThemr couldn’t find that city. Check the spelling and your internet connection.');
      if (city !== null) { store.city = city; keep(); }
      const here = store.city ?? '';
      if (/^troms/i.test(here)) return { known: true, city: 'Tromsø', rise: null, set: null, up: true };
      if (!here && location.search.includes('nowhere')) return { known: false, city: '', rise: null, set: null, up: false };
      return { known: true, city: here, rise: '05:12', set: '21:33', up: false };
    },
    async stats(): Promise<Stats> {
      const t = performance.now() / 1000, list = (current ?? store.library[0])?.widgets ?? [];
      return {
        cpuPercent: paused ? 0 : 0.5 + (noise(t * 0.4, 2) + 1) * 0.5, memoryMb: 61 + list.length * 1.8 + noise(t * 0.2, 4) * 3, fps: paused ? 0 : 30, paused, hookActive: true,
        widgets: list.map((w, i) => ({ id: w.id, msPerSecond: paused ? 0 : (0.4 + (i % 4) * 0.9) * (1 + noise(t * 0.5, i) * 0.3) })),
      };
    },
    onEvent(fn) { listeners.push(fn); },
  },
  window: { minimize() {}, toggleMaximize() {}, async close() {}, onMaximized() {}, onClose() {} },
};

const decode = (url: string | undefined) => (url === undefined ? undefined : new TextDecoder().decode(Uint8Array.from(atob(url.split(',')[1]), (c) => c.charCodeAt(0))));
const mime = (n: string) => ({ png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp', gif: 'image/gif', svg: 'image/svg+xml', mp4: 'video/mp4', webm: 'video/webm', wav: 'audio/wav', ogg: 'audio/ogg', mp3: 'audio/mpeg', m4a: 'audio/mp4', flac: 'audio/flac', ttf: 'font/ttf', otf: 'font/otf' })[n.split('.').pop()!.toLowerCase()] ?? 'application/octet-stream';
