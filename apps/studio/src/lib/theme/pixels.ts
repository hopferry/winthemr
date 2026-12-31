// A small copy of a wallpaper, for reading its colours.
import { backend } from '$lib/backend';
import { wallpaperFor, type Theme } from '$lib/model';
import { still, SHOW_ALL, type Show } from '$lib/render/desktop';
import { sizeOf } from '$lib/render/images';
import { sample } from '$lib/state/app.svelte';

/** Longest side. More would only take longer. */
const SIDE = 128;
const BARE: Show = { ...SHOW_ALL, widgets: false, taskbar: false, dock: false, mouse: false };

export async function pixelsOf(theme: Theme, root = theme.meta.id, monitor = 0): Promise<Uint8ClampedArray> {
  const w = wallpaperFor(theme, monitor);
  // Files are read whole, also what the screen would cut off or show through.
  if (w.type === 'image') return shrink(await picture(w.asset, root));
  if (w.type === 'slideshow' && w.assets.length) return shrink(await picture(w.assets[0], root));
  if (w.type === 'video') return shrink(await firstFrame(w.asset, root));
  return read(await still(theme, root, sample, SIDE, Math.round((SIDE * 9) / 16), { show: BARE, monitor }));
}

const url = (ref: string, root: string) => { const at = backend.assetUrl(ref, root); if (!at) throw new Error('That file is no longer there.'); return at; };

async function picture(ref: string, root: string): Promise<HTMLImageElement> {
  const img = new Image();
  img.crossOrigin = 'anonymous';
  img.src = url(ref, root);
  await img.decode().catch(() => { throw new Error('WinThemr can’t read that picture. Try it as a JPG or PNG.'); });
  return img;
}
function firstFrame(ref: string, root: string): Promise<HTMLVideoElement> {
  const video = document.createElement('video');
  Object.assign(video, { crossOrigin: 'anonymous', muted: true, preload: 'auto' });
  return new Promise((ok, bad) => {
    const fail = () => bad(new Error('WinThemr can’t read that video.'));
    const late = setTimeout(fail, 8000);
    video.onloadeddata = () => { clearTimeout(late); ok(video); };
    video.onerror = () => { clearTimeout(late); fail(); };
    video.src = url(ref, root);
  });
}

function shrink(img: HTMLImageElement | HTMLVideoElement): Uint8ClampedArray {
  const { w, h } = sizeOf(img), k = Math.min(1, SIDE / Math.max(w, h)), canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(w * k)); canvas.height = Math.max(1, Math.round(h * k));
  const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
  ctx.imageSmoothingQuality = 'high';
  ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
  return read(canvas);
}
const read = (c: HTMLCanvasElement) => c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data;
