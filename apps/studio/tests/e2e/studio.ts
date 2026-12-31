// Opens the studio in a known state and fails a test on any page error.
import { readdirSync, readFileSync } from 'node:fs';
import { expect, test as base, type Page } from '@playwright/test';

// The built-in themes change, so tests ask for a kind of theme, not for one by name.
const folder = new URL('../../../../content/themes/', import.meta.url);
const themes = readdirSync(folder).filter((f) => f.endsWith('.json')).map((f) => JSON.parse(readFileSync(new URL(f, folder), 'utf8')) as { meta: { name: string }; widgets?: unknown[]; wallpapers?: { source: { type: string } }[] });
/** Any theme; the one with most widgets; one with a shader if there is any. */
export function some(kind: 'any' | 'busy' | 'shader' | 'scene' = 'any', n = 0): string {
  const kinds = (t: (typeof themes)[number]) => (t.wallpapers ?? []).map((w) => w.source.type);
  const list = kind === 'busy' ? themes.toSorted((a, b) => (b.widgets?.length ?? 0) - (a.widgets?.length ?? 0)) : kind === 'any' ? themes : themes.filter((t) => kinds(t).includes(kind));
  return (list[n % Math.max(1, list.length)] ?? themes[0]).meta.name;
}

export interface Start { mode?: 'light' | 'dark'; level?: 'easy' | 'studio' | 'code'; welcomed?: boolean; calm?: boolean }

export const test = base.extend<{ problems: string[]; open: (s?: Start) => Promise<void> }>({
  problems: [async ({ page }, use) => {
    const problems: string[] = [];
    page.on('pageerror', (e) => problems.push(`${e.message}\n${e.stack}`));
    page.on('console', (m) => { if (m.type() === 'error') problems.push(m.text()); });
    await use(problems);
    expect(problems).toEqual([]);
  }, { auto: true }],
  open: async ({ page }, use) => {
    await use(async ({ mode = 'light', level = 'studio', welcomed = true, calm = true } = {}) => {
      await page.emulateMedia({ reducedMotion: calm ? 'reduce' : 'no-preference' });
      await page.addInitScript(([mode, level, welcomed]) => {
        if (localStorage.getItem('wt.mode')) return;
        localStorage.setItem('wt.mode', JSON.stringify(mode)); localStorage.setItem('wt.level', JSON.stringify(level)); localStorage.setItem('wt.welcomed', JSON.stringify(welcomed));
      }, [mode, level, welcomed] as const);
      await page.goto('/?now=2026-10-14T10:09:36');
      await expect(page.getByRole('banner')).toBeVisible();
    });
  },
});
export { expect };

/** Picks a theme in the gallery and opens it for editing. */
export async function edit(page: Page, name = some()) {
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name, exact: true }).click();
  await page.getByRole('button', { name: 'Make it mine' }).click();
  await expect(page.getByLabel('Theme name')).toHaveValue(`My ${name}`);
}
export const panel = (page: Page, name: string) => page.getByRole('navigation', { name: 'Parts of the theme' }).getByRole('button', { name, exact: true }).click();

/** What the pretend PC has stored. */
export const stored = (page: Page) => page.evaluate(() => JSON.parse(localStorage.getItem('winthemr.mock') ?? '{}'));

/** Puts one of the ready-made scenes into the open theme. */
export async function starter(page: Page, name: string) {
  await panel(page, 'Scene');
  await page.getByRole('button', { name: new RegExp(`^${name}`) }).click();
  await expect(page.getByRole('tab', { name: 'Cast' })).toBeVisible();
}
/** Lets files go over the window, as Explorer does. */
export async function drop(page: Page, files: { name: string; type: string; path: URL }[], at = { x: 900, y: 450 }) {
  const list = files.map((f) => ({ name: f.name, type: f.type, data: readFileSync(f.path).toString('base64') }));
  await page.evaluate(([list, at]) => {
    const t = new DataTransfer();
    for (const f of list) t.items.add(new File([Uint8Array.from(atob(f.data), (c) => c.charCodeAt(0))], f.name, { type: f.type }));
    for (const type of ['dragenter', 'dragover', 'drop']) document.elementFromPoint(at.x, at.y)!.dispatchEvent(new DragEvent(type, { dataTransfer: t, bubbles: true, cancelable: true, clientX: at.x, clientY: at.y }));
  }, [list, at] as const);
}

/** Pairs of controls that lie on top of each other, also ones that only show under the pointer. A small button on the corner of a picture is meant to be there. */
export const overlaps = (page: Page, within = 'body') => page.evaluate((within) => {
  const all = [...document.querySelectorAll<HTMLElement>(`:is(${within}) :is(button, a[href], input:not(.sr), select, textarea)`)].filter((e) => e.checkVisibility() && !e.closest('.handles, .over'));
  const boxes = all.map((e) => ({ e, r: e.getBoundingClientRect() })).filter(({ r }) => r.width > 1 && r.height > 1), out: string[] = [];
  const name = (e: Element) => (e.getAttribute('aria-label') ?? e.textContent ?? '').trim().slice(0, 40);
  for (const [i, a] of boxes.entries()) for (const b of boxes.slice(i + 1)) {
    if (a.e.contains(b.e) || b.e.contains(a.e) || a.e.closest('[popover], dialog, [role="dialog"]') !== b.e.closest('[popover], dialog, [role="dialog"]')) continue;
    const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left), h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
    const [small, big] = [a.r.width * a.r.height, b.r.width * b.r.height].sort((x, y) => x - y);
    if (w > 2 && h > 2 && big < small * 5) out.push(`${name(a.e)} / ${name(b.e)}`);
  }
  return out;
}, within);
