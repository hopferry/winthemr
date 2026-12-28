// Scenes to start from. Each shows one idea, small enough to take apart. Their
// pictures are copied into the theme, so it stays one file.
import { complete, type Scene } from '$lib/model';
import { backend } from '$lib/backend';
import cabinet from './cabinet/scene.json';
import pond from './pond/scene.json';
import shelf from './shelf/scene.json';
import roofs from './window/scene.json';

const files = import.meta.glob('./*/*.{jpg,png}', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;
export interface Starter { id: string; name: string; about: string; picture: string; scene: unknown }
const starter = (id: string, name: string, about: string, scene: unknown): Starter => ({ id, name, about, picture: files[`./${id}/stage.jpg`], scene });

export const STARTERS: Starter[] = [
  starter('pond', 'A duck of your own', 'Walks about, naps at night, and can be picked up', pond),
  starter('shelf', 'Toy shelf', 'Pick them up, throw them, let them bounce', shelf),
  starter('window', 'Rain on the roofs', 'Only moves. Nothing to click, nothing in the way', roofs),
  starter('cabinet', 'Collector’s cabinet', 'A home screen: every object opens something', cabinet),
];

export async function open(s: Starter, root: string): Promise<Scene> {
  let text = JSON.stringify(s.scene);
  for (const [path, url] of Object.entries(files).filter(([p]) => p.startsWith(`./${s.id}/`))) {
    const name = path.split('/').pop()!;
    if (!text.includes(`"@${name}"`)) continue;
    const bytes = new Uint8Array(await (await fetch(url)).arrayBuffer());
    text = text.replaceAll(`"@${name}"`, JSON.stringify(await backend.addAsset(root, `${s.id}-${name}`, bytes)));
  }
  return complete<Scene>('Scene', JSON.parse(text)).value;
}
/** The starter as it is, for the tests. */
export const plain = (s: Starter) => complete<Scene>('Scene', s.scene);
