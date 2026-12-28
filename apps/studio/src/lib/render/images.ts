// Loads pictures, videos and shader source for the painters. Painters ask every
// frame and draw whatever is ready; `onReady` tells still previews to repaint.
type Loader = { url: (ref: string, root: string) => string | null; text: (ref: string, root: string) => Promise<string> };
type Entry = { img: HTMLImageElement | HTMLVideoElement; ready: boolean; failed: boolean };

const VIDEO = /\.(mp4|webm|mkv)$/i;

class AssetStore {
  private loader: Loader = { url: () => null, text: async () => '' };
  private images = new Map<string, Entry>();
  private texts = new Map<string, string | null>();
  private listeners = new Set<() => void>();

  use(loader: Loader) { this.loader = loader; }
  onReady(fn: () => void) { this.listeners.add(fn); return () => { this.listeners.delete(fn); }; }
  /** Something arrived that pictures may show differently, such as a font. */
  changed() { for (const fn of this.listeners) fn(); }
  /** Something else that previews wait for is ready. */
  touch() { this.changed(); }
  url(ref: string, root: string) { return this.loader.url(ref, root); }

  /** Call after a file inside a theme was replaced. */
  forget(root: string) {
    for (const map of [this.images, this.texts]) for (const k of map.keys()) if (k.startsWith(`${root}\n`)) map.delete(k);
    this.changed();
  }

  image(ref: string, root: string): HTMLImageElement | HTMLVideoElement | null {
    if (!ref) return null;
    const key = `${root}\n${ref}`;
    let e = this.images.get(key);
    if (!e) {
      const url = this.loader.url(ref, root);
      if (!url) return null;
      const video = VIDEO.test(ref);
      const img = video ? document.createElement('video') : new Image();
      e = { img, ready: false, failed: false };
      this.images.set(key, e);
      const done = () => { e!.ready = true; this.changed(); };
      img.onerror = () => { e!.failed = true; this.changed(); };
      if (img instanceof HTMLVideoElement) { img.muted = true; img.loop = true; img.autoplay = true; img.playsInline = true; img.onloadeddata = done; } else img.onload = done;
      img.crossOrigin = 'anonymous';
      img.src = url;
    }
    return e.ready ? e.img : null;
  }

  failed(ref: string, root: string) { return !!this.images.get(`${root}\n${ref}`)?.failed; }

  text(ref: string, root: string): string | null {
    const key = `${root}\n${ref}`;
    if (!this.texts.has(key)) {
      this.texts.set(key, null);
      this.loader.text(ref, root).then((t) => { this.texts.set(key, t); this.changed(); }, () => {});
    }
    return this.texts.get(key) ?? null;
  }
}
export const assets = new AssetStore();

export const sizeOf = (m: HTMLImageElement | HTMLVideoElement) =>
  m instanceof HTMLVideoElement ? { w: m.videoWidth, h: m.videoHeight } : { w: m.naturalWidth || 512, h: m.naturalHeight || 512 };
