// Who and what the sentences can talk about in the open theme.
import { type Rule, type Scene } from '$lib/model';
import { doc } from '$lib/state/doc.svelte';
import { NOBODY, type Cast, type Said } from './words';

/** Names of values and signals: the declared ones, and any a rule mentions. */
function names(rules: Rule[], scene: Scene | null): string[] {
  const out = new Set(Object.keys(scene?.state ?? {}));
  for (const r of rules) for (const x of [...r.when, ...r.run.map((s) => s.do)] as unknown as Said[]) if (['add', 'set', 'signal'].includes(x.type) && x.name) out.add(String(x.name));
  return [...out];
}

const live = $derived.by((): { theme: Cast; scene: Cast } => {
  const t = doc.theme, w = t ? doc.wallpaper : null, s = w?.type === 'scene' ? w : null;
  const playlists = (t?.audio.music ?? []).map((p) => ({ id: p.id, name: p.name || 'Music' }));
  return {
    theme: { ...NOBODY, playlists, names: names(t?.rules ?? [], null) },
    scene: s ? { scene: true, playlists, zones: s.zones.map((z) => z.id), pages: s.pages, names: names(s.rules, s), actors: s.actors.map((a) => ({ id: a.id, name: a.name, tags: a.tags, animations: a.look.type === 'sprite' ? Object.keys(a.look.animations) : [] })) } : NOBODY,
  };
});
export const cast = (scene: boolean) => (scene ? live.scene : live.theme);
