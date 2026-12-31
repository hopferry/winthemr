// Makes a picture of any kind fit to be an icon.
import { backend } from '$lib/backend';
import { app } from '$lib/state/app.svelte';
import { measure } from '$lib/scene/bring';

/** As large as Windows ever shows one. */
const MOST = 256;

/** The same picture as a square PNG, the one kind that works everywhere. */
export async function toTile(ref: string, root: string): Promise<string> {
  const { w, h, img } = await measure(ref).catch(() => { throw new Error('WinThemr can’t read that picture.'); });
  if (ref.toLowerCase().endsWith('.png') && w === h && w <= MOST) return ref;
  // Drawings without a size of their own can be as large as they like.
  const side = /\.svg$/i.test(ref) ? MOST : Math.min(MOST, Math.max(w, h)), k = side / Math.max(w, h);
  const canvas = new OffscreenCanvas(side, side), ctx = canvas.getContext('2d')!;
  ctx.imageSmoothingQuality = 'high';
  ctx.drawImage(img, (side - w * k) / 2, (side - h * k) / 2, w * k, h * k);
  const png = await (await canvas.convertToBlob({ type: 'image/png' })).arrayBuffer();
  const name = ref.split('/').pop()!.replace(/(-[0-9a-f]{8})?\.\w+$/, '');
  return backend.addAsset(root, `${name || 'icon'}.png`, new Uint8Array(png));
}

export const oops = (e: unknown) => app.toast(String(e instanceof Error ? e.message : e), 'bad');
