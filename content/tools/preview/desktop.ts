// Runs in the page: paints whole desktops with the studio's own renderer, so a
// preview shows what the studio shows. Bundled by desktop.mjs.
import { completeTheme, type Theme } from '$lib/model';
import { SampleData } from '$lib/render/data';
import { DesktopPainter, SHOW_ALL, type Show } from '$lib/render/desktop';
import { assets } from '$lib/render/images';
import { loaded, type Player } from '$lib/scene/runner';
import { knowPacks } from '$lib/render/packs';

export interface Job { theme: Partial<Theme>; width: number; height: number; scale: number; show?: Partial<Show>; mouse?: { x: number; y: number } }
declare const files: Record<string, string>;

assets.use({ url: (ref) => (ref.startsWith('builtin:') ? files[ref] ?? null : null), text: async (ref) => files[ref] ?? Promise.reject(new Error(`${ref} is missing`)) });
const packs: Record<string, string[]> = {};
for (const ref in files) { const found = /^builtin:iconpack\/([^/]+)\/(.+)$/.exec(ref); if (found) (packs[found[1]] ??= []).push(found[2]); }
knowPacks(Object.entries(packs).map(([id, roles]) => ({ id, roles })));
const data = new SampleData(new Date(Date.UTC(2027, 4, 20, 8, 41, 36)));
const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));

export async function paint(job: Job): Promise<HTMLCanvasElement> {
  const canvas = document.createElement('canvas');
  const p = new DesktopPainter(canvas, data);
  Object.assign(p, { theme: completeTheme(job.theme).value, playing: false, w: job.width, h: job.height, shaderWidth: job.width * job.scale, show: { ...SHOW_ALL, mouse: false, ...job.show }, mouse: job.mouse ?? null });
  p.resize(job.width * job.scale, job.height * job.scale);
  // Pictures arrive while painting, so paint until nothing new can turn up.
  for (let i = 0; i < 8; i++) { p.changed(true); p.tick(performance.now() / 1000); await pause(60); }
  p.destroy();
  return canvas;
}
/** A moving desktop: one canvas for each of `times` (seconds), with the pointer resting at `job.mouse`. */
export async function film(job: Job, times: number[]): Promise<HTMLCanvasElement[]> {
  await paint(job); // loads the pictures
  await loaded();
  play(job, times); // asks for the pictures that only show up later
  await new Promise((done) => setTimeout(done, 1500));
  return play(job, times);
}
function play(job: Job, times: number[]): HTMLCanvasElement[] {
  const canvas = document.createElement('canvas'), p = new DesktopPainter(canvas, data), out: HTMLCanvasElement[] = [];
  p.destroy(); // off the shared clock: this one runs on its own
  const start = performance.now() / 1000;
  Object.assign(p, { theme: completeTheme(job.theme).value, w: job.width, h: job.height, shaderWidth: job.width * job.scale, show: { ...SHOW_ALL, mouse: false, ...job.show }, mouse: job.mouse ?? null });
  p.resize(job.width * job.scale, job.height * job.scale);
  for (let i = 0, t = 0; i < times.length; t += 0.1) {
    p.tick(start + t);
    // The studio passes the pointer on itself; the stage fills the picture.
    if (job.mouse) (p as unknown as { player: Player | null }).player?.move(job.mouse.x * 1920 / job.width, job.mouse.y * 1080 / job.height);
    if (t < times[i]) continue;
    const copy = document.createElement('canvas'); copy.width = canvas.width; copy.height = canvas.height;
    copy.getContext('2d')!.drawImage(canvas, 0, 0); out.push(copy); i++;
  }
  return out;
}
Object.assign(globalThis, { paint, film });
