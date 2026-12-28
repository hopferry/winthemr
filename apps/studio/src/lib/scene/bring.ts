// Turns dropped or picked files into something on the stage.
import { backend } from '$lib/backend';
import { app } from '$lib/state/app.svelte';
import { doc } from '$lib/state/doc.svelte';
import { kindOf, type Dropped } from '$lib/state/files.svelte';
import { pictureLook, ui } from './ui.svelte';

export async function measure(ref: string): Promise<{ w: number; h: number; img: HTMLImageElement }> {
  const img = new Image();
  img.crossOrigin = 'anonymous';
  img.src = backend.assetUrl(ref, doc.theme?.meta.id ?? '') ?? '';
  await img.decode();
  return { w: img.naturalWidth || 256, h: img.naturalHeight || 256, img };
}
const nice = (name: string) => { const t = name.replace(/(-[0-9a-f]{8})?\.\w+$/, '').replace(/[-_]+/g, ' ').trim().slice(0, 40); return t ? t[0].toUpperCase() + t.slice(1) : 'Actor'; };

export async function bring(files: Dropped[], at: [number, number] | null | undefined) {
  const pictures = files.filter((f) => f.kind === 'image'), scene = ui.scene;
  if (!scene) return;
  if (!pictures.length) { app.toast('Only pictures can go on the stage. Sounds go on the Sounds page.', 'bad'); return; }
  for (const [i, f] of pictures.entries()) {
    try {
      const { w, h } = await measure(f.ref);
      // One big wide picture on an empty stage is a background.
      if (!scene.background && w / h > 1.3 && w >= 1000 && w * h > 500_000) { scene.background = f.ref; continue; }
      const k = Math.min(1, (scene.height * 0.32) / h, (scene.width * 0.3) / w), x = (at?.[0] ?? scene.width / 2) + i * 40, y = at?.[1] ?? scene.height * 0.72;
      ui.add({ look: pictureLook(f.ref), width: Math.round(w * k), height: Math.round(h * k), x: Math.round(x), y: Math.round(Math.min(scene.height, y + (at ? (h * k) / 2 : 0))) }, nice(f.name));
    } catch { app.toast(`“${f.name}” is not a picture WinThemr can read.`, 'bad'); }
  }
}
export async function pickPicture(): Promise<Dropped | null> {
  try { const ref = await backend.pickAsset(doc.theme!.meta.id, 'image'); return ref ? { ref, name: ref.split('/').pop()!, kind: kindOf(ref) } : null; } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); return null; }
}
