// Runs in the page: paints whole desktops with the studio's own renderer, so a
// preview shows what the studio shows. Bundled by desktop.mjs.
import { completeTheme, type Theme } from '$lib/model';
import { SampleData } from '$lib/render/data';
import { DesktopPainter, SHOW_ALL, type Show } from '$lib/render/desktop';
import { assets } from '$lib/render/images';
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
Object.assign(globalThis, { paint });
