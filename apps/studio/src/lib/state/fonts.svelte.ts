// Font files that came with a theme, so previews show them.
import { backend, type OwnFont } from '$lib/backend';
import { assets } from '$lib/render/images';

let all = $state.raw<Record<string, OwnFont[]>>({});
const loaded = new Set<string>();
export const fontsOf = (root: string) => all[root] ?? [];
export async function loadFonts(root: string): Promise<OwnFont[]> {
  const list = await backend.themeFonts(root).catch((): OwnFont[] => []);
  all = { ...all, [root]: list };
  for (const f of list) {
    const url = backend.assetUrl(f.asset, root);
    if (!url || loaded.has(url)) continue;
    loaded.add(url);
    const face = new FontFace(f.family, `url("${url}")`);
    face.load().then(() => { document.fonts.add(face); assets.touch(); }, () => {});
  }
  return list;
}

const asked = new Set<string>();
/** For previews: only the first one of a theme has to look. */
export function wantFonts(root: string) { if (root && !asked.has(root)) { asked.add(root); void loadFonts(root); } }
