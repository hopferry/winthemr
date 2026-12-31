import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** `virtual:apps`: which app is what, straight from the engine's tables.
 *  The installer draws previews with the studio's renderer, so it uses this too. */
const APPS = fileURLToPath(new URL('../../crates/theme/src/iconpack.rs', import.meta.url));

export const apps = {
  name: 'apps', resolveId: (id: string) => (id === 'virtual:apps' ? '\0apps' : undefined),
  load(id: string) {
    if (id !== '\0apps') return;
    const text = readFileSync(APPS, 'utf8'), from = text.indexOf('pub const APPS'), table = text.slice(from, text.indexOf('\n];', from));
    const all = [...table.matchAll(/\("(\w+)", &\[([^\]]*)\]\)/g)].map(([, role, names]) => [role, [...names.matchAll(/"([^"]*)"/g)].map((m) => m[1])]);
    if (all.length < 20) throw new Error('The table of apps in iconpack.rs has a new shape');
    const list = (name: string) => { const at = text.indexOf(`pub const ${name}:`), start = text.indexOf('= [', at) + 2; return [...text.slice(start, text.indexOf('];', start)).matchAll(/"(\w+)"/g)].map((m) => m[1]); };
    const roles = list('ROLES'), pairs = list('STAND_INS');
    if (roles.length < 40 || pairs.length < 10 || pairs.length % 2) throw new Error('The lists of pictures in iconpack.rs have a new shape');
    const standIns = Object.fromEntries(pairs.flatMap((r, i) => (i % 2 ? [] : [[r, pairs[i + 1]]])));
    return `export default ${JSON.stringify(all)}; export const ROLES = ${JSON.stringify(roles)}; export const STAND_INS = ${JSON.stringify(standIns)};`;
  },
};
