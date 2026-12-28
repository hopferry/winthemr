// Which picture of an icon pack an app gets, as crates/theme/src/iconpack.rs
// decides it. The table of apps is generated from there.
import table from '$lib/model/apps.json';
import type { Action, IconPack, LaunchItem } from '$lib/model';

const APPS = Object.entries(table as Record<string, string[]>);
const packs = new Map<string, Set<string>>();
/** The built-in packs and the pictures they have. */
export function knowPacks(list: { id: string; roles: string[] }[]) { for (const p of list) packs.set(p.id, new Set(p.roles)); }

/** The names an app can be listed under, most exact first. */
function names(app: string): string[] {
  app = app.trim().replace(/^"+|"+$/g, '').toLowerCase();
  if (app.startsWith('shell:appsfolder\\')) app = app.slice(17);
  const out = [app];
  if (app.includes('_crx_')) return out;
  if (/[\\/]/.test(app) && !app.includes('://')) out.push(app.split(/[\\/]/).pop()!);
  else if (app.includes(':')) out.push(`${app.split(':')[0]}:`);
  if (!app.endsWith('.exe')) { const v = /^(.+)\.\d+$/.exec(app); if (v) out.push(v[1]); const family = app.split(/[!_]/)[0]; out.push(family); if (family.includes('.profile ')) out.push(family.split('.profile ')[0]); }
  return out;
}
export function roleOf(app: string): string | null {
  const as = ROLES.find((r) => r.toLowerCase() === app.toLowerCase());
  if (as) return as;
  if (/^(steam:\/\/rungameid|com\.epicgames\.launcher:\/\/apps)/.test(app)) return null;
  for (const n of names(app)) { const hit = APPS.find(([, apps]) => apps.includes(n)); if (hit) return hit[0]; }
  return null;
}
export const ROLES = ['files', 'browser', 'mail', 'music', 'photos', 'video', 'notes', 'terminal', 'settings', 'store', 'games', 'chat', 'code', 'calendar', 'calculator', 'camera', 'documents', 'downloads', 'folder', 'trash', 'trashFull', 'map', 'clock', 'paint', 'weather', 'start', 'other'];

const STAND_IN: Record<string, string> = { trashFull: 'trash', documents: 'folder', downloads: 'folder', folder: 'files' };
export function picture(pack: IconPack, role: string): string | null {
  for (let r: string | undefined = role; r; r = STAND_IN[r]) {
    const own = Object.entries(pack.files).find(([k]) => k.toLowerCase() === r!.toLowerCase());
    if (own) return own[1];
    const id = pack.builtin?.split('/').pop();
    if (id && packs.get(id)?.has(r)) return `builtin:iconpack/${id}/${r}`;
  }
  return null;
}
const target = (a: Action): string => (a.type === 'open' ? a.target : a.type === 'system' ? ({ startMenu: 'start', settings: 'settings' } as Record<string, string>)[a.command] ?? '' : '');

/** The item with the picture the pack gives it. Pictures the theme chose stay. */
export function dressed(pack: IconPack | null, item: LaunchItem): LaunchItem {
  if (!pack || (item.icon && !item.icon.startsWith('builtin:icon/'))) return item;
  const stock = item.icon?.slice(13).replace(/-(light|dark)$/, '') ?? '', known = [target(item.action), stock].filter(Boolean);
  const all = known.flatMap(names), own = Object.entries(pack.files).find(([k]) => all.includes(k.toLowerCase()));
  const icon = own?.[1] ?? known.map((n) => { const r = roleOf(n); return r && picture(pack, r); }).find(Boolean) ?? (!pack.keepUnknown && known.length ? picture(pack, 'other') : null);
  return icon ? { ...item, icon } : item;
}
