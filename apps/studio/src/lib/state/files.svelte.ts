// Files dropped on the window go to whatever is open: the stage takes
// pictures, the sound screen sounds, an icon a picture. A `.winthemr` file
// always opens as a theme.
import { backend } from '$lib/backend';

/** A dropped file, already stored in the open theme. */
export interface Dropped { ref: string; name: string; kind: 'image' | 'video' | 'sound' | 'font' | 'other' }
type Taker = { id: string; got: (files: Dropped[], at: { x: number; y: number } | null) => void; over: (on: boolean) => void };

const KIND: Record<string, Dropped['kind']> = { png: 'image', jpg: 'image', jpeg: 'image', webp: 'image', gif: 'image', bmp: 'image', svg: 'image', ico: 'image', mp4: 'video', webm: 'video', mkv: 'video', wav: 'sound', ogg: 'sound', mp3: 'sound', m4a: 'sound', flac: 'sound', ttf: 'font', otf: 'font', woff2: 'font' };
export const kindOf = (name: string) => KIND[name.split('.').pop()!.toLowerCase()] ?? 'other';

class Files {
  private takers: Taker[] = [];
  /** The last one that asked gets the files. Returns how to stop. */
  take(id: string, got: Taker['got'], over: Taker['over'] = () => {}) { const t = { id, got, over }; this.takers.push(t); return () => { this.takers = this.takers.filter((x) => x !== t); }; }
  get wanted() { return this.takers.length > 0; }
  over(on: boolean) { this.takers.at(-1)?.over(on); }
  async drop(root: string, at: { x: number; y: number } | null): Promise<void> {
    const t = this.takers.at(-1);
    if (!t) return;
    const refs = await backend.keepDropped(root);
    t.got(refs.map((ref) => ({ ref, name: ref.split('/').pop()!, kind: kindOf(ref) })), at);
  }
}
export const files = new Files();
