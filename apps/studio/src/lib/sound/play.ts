import { backend } from '$lib/backend';

let now: HTMLAudioElement | null = null;
/** Plays a file once; a new one stops the last. Resolves when it ends. */
export function play(ref: string, root: string, volume = 1, vary = 0, pitch = 1): Promise<void> {
  hush();
  const url = backend.assetUrl(ref, root);
  if (!url) return Promise.reject(new Error('That sound is missing.'));
  const a = (now = new Audio(url));
  a.volume = Math.max(0, Math.min(1, volume));
  a.preservesPitch = false;
  a.playbackRate = Math.max(0.5, Math.min(2, pitch * (1 + (Math.random() * 2 - 1) * vary)));
  return new Promise((ok, bad) => { a.onended = a.onpause = () => ok(); a.onerror = () => bad(new Error('This sound can’t be played.')); a.play().catch((e: Error) => { if (e.name === 'AbortError') ok(); else bad(e.name === 'NotAllowedError' ? new Error('Click once, then try again.') : new Error('This sound can’t be played.')); }); });
}
export function hush() { now?.pause(); now = null; }
export const soundName = (ref: string) => {
  const t = (ref.split('/').pop() ?? '').replace(/(-[0-9a-f]{8})?\.\w+$/, '').replace(/[-_]+/g, ' ').trim();
  return t ? t[0].toUpperCase() + t.slice(1) : 'Sound';
};
