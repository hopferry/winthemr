import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** `virtual:apps`: which app is what, straight from the engine's table.
 *  The installer draws previews with the studio's renderer, so it uses this too. */
const APPS = fileURLToPath(new URL('../../crates/theme/src/iconpack.rs', import.meta.url));

export const apps = {
  name: 'apps', resolveId: (id: string) => (id === 'virtual:apps' ? '\0apps' : undefined),
  load(id: string) {
    if (id !== '\0apps') return;
    const text = readFileSync(APPS, 'utf8'), from = text.indexOf('pub const APPS'), table = text.slice(from, text.indexOf('\n];', from));
    const all = [...table.matchAll(/\("(\w+)", &\[([^\]]*)\]\)/g)].map(([, role, names]) => [role, [...names.matchAll(/"([^"]*)"/g)].map((m) => m[1])]);
    if (all.length < 20) throw new Error('The table of apps in iconpack.rs has a new shape');
    return `export default ${JSON.stringify(all)}`;
  },
};
