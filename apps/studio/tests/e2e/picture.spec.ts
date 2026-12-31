// A look made from a picture: dropped on the home screen, or from the wallpaper in the editor.
import { mkdtempSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import type { Page } from '@playwright/test';
import { drop, edit, expect, overlaps, panel, some, stored, test } from './studio';

const images = new URL('../../../../content/images/', import.meta.url);
const jpg = (path: string, name = path.replaceAll('/', ' ')) => ({ name, type: 'image/jpeg', path: new URL(path, images) });
const file = (name: string, content: string) => { const path = join(mkdtempSync(join(tmpdir(), 'wt-')), name); writeFileSync(path, content); return { name, type: 'image/jpeg', path: pathToFileURL(path) }; };
const sets = (page: Page) => page.getByRole('radiogroup', { name: 'Colours from the picture' });

test('a picture dropped on the home screen becomes a look, and nothing else happens until Apply', async ({ page, open }) => {
  await open({ level: 'easy' });
  await drop(page, [jpg('linen/wallpaper.jpg', 'quiet_kitchen.jpg'), jpg('basalt/wallpaper.jpg')]);
  await expect(page.getByRole('heading', { name: 'Quiet kitchen' })).toBeVisible();
  await expect(page.getByText('Made from “quiet_kitchen”.')).toBeVisible();
  await expect(sets(page).getByRole('radio', { name: 'Closest' })).toBeChecked();
  const before = await page.locator('.hero').evaluate((e) => getComputedStyle(e).getPropertyValue('--key'));
  await sets(page).getByRole('radio', { name: 'Contrast' }).click();
  await expect(sets(page).getByRole('radio', { name: 'Contrast' })).toBeChecked();
  expect(await page.locator('.hero').evaluate((e) => getComputedStyle(e).getPropertyValue('--key'))).not.toBe(before);
  expect(await overlaps(page, '.hero')).toEqual([]);
  let now = await stored(page);
  expect([now.library, now.applied]).toEqual([[], null]);

  await page.getByRole('button', { name: 'Apply' }).click();
  await expect(page.getByText('Quiet kitchen is on your desktop')).toBeVisible();
  now = await stored(page);
  expect(now.applied).toBe('quiet-kitchen');
  const [look] = now.library;
  expect(look).toMatchObject({ widgets: [], windows: { accent: '$accent', darkApps: false, darkSystem: false }, taskbar: { styled: false }, dock: { enabled: false } });
  expect(Object.keys(now.assets)).toContain(`quiet-kitchen/${look.wallpapers[0].source.asset}`);
  await expect(sets(page)).toBeHidden();
});

test('files that are no pictures are explained, and leave everything as it was', async ({ page, open }) => {
  await open();
  await drop(page, [{ ...jpg('linen/wallpaper.jpg'), name: 'holiday.heic' }]);
  await expect(page.getByText('WinThemr makes looks from JPG, PNG')).toBeVisible();
  await drop(page, [file('torn.jpg', 'not a picture at all')]);
  await expect(page.getByText('WinThemr can’t read that picture.')).toBeVisible();
  await expect(sets(page)).toBeHidden();
  await expect(page.getByRole('button', { name: 'From a picture' })).toBeEnabled();
});

test('odd pictures work too', async ({ page, open }) => {
  await open();
  const svg = (name: string, w: number, h: number, body: string) => ({ ...file(name, `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${body}</svg>`), type: 'image/svg+xml' });
  for (const [picture, name] of [
    [svg('panorama view.svg', 12000, 900, '<rect width="100%" height="60%" fill="#7fb6d9"/><rect y="60%" width="100%" height="40%" fill="#4b6b35"/>'), 'Panorama view'],
    [svg('one leaf.svg', 600, 600, '<circle cx="300" cy="300" r="90" fill="#2e8b47"/>'), 'One leaf'],
    [svg('dot.svg', 2, 2, '<rect width="2" height="2" fill="#d2452d"/>'), 'Dot'],
  ] as const) {
    await drop(page, [picture]);
    await expect(page.getByRole('heading', { name, exact: true })).toBeVisible();
    await expect(sets(page).getByRole('radio').first()).toBeVisible();
  }
});

/** Colour sets whose text or main colour does not stand out from the background. */
const unreadable = (page: Page) => sets(page).getByRole('radio').evaluateAll((radios) => radios.flatMap((r) => {
  const [bg, accent, , text] = [...r.querySelectorAll('i')].map((i) => {
    const [r, g, b] = getComputedStyle(i).backgroundColor.match(/[\d.]+/g)!.map((v) => { const x = Number(v) / 255; return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4; });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  });
  const contrast = (a: number, b: number) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  return contrast(text, bg) < 4.5 || contrast(accent, bg) < 2.95 ? [`${r.textContent}: ${contrast(text, bg)} ${contrast(accent, bg)}`] : [];
}));

test('colours from every built-in picture can be read', async ({ page, open }) => {
  test.setTimeout(150_000);
  await open();
  const all = readdirSync(images, { recursive: true, encoding: 'utf8' }).filter((f) => f.endsWith('.jpg') && !f.startsWith('preview') && statSync(new URL(f, images)).size > 40_000);
  expect(all.length).toBeGreaterThan(12);
  for (const f of all) {
    const name = f.replace(/\W+/g, ' ').replace(/ jpg$/, '');
    await drop(page, [jpg(f, `${name}.jpg`)]);
    await expect(page.getByRole('heading', { name: name[0].toUpperCase() + name.slice(1, 32), exact: true })).toBeVisible({ timeout: 15_000 });
    // Swatches that stay from the last picture change over in a moment, and can
    // be read halfway. What counts is the colours they end up with.
    await expect.soft.poll(() => unreadable(page), { message: f }).toEqual([]);
    if (process.env.SHOTS) await page.screenshot({ path: `shots/picture/${name}.jpg`, quality: 80, clip: { x: 0, y: 50, width: 1440, height: 560 } });
  }
});

test('the editor offers the colours of the wallpaper, and undo takes them back', async ({ page, open }) => {
  await open();
  for (const kind of ['any', 'scene'] as const) {
    await edit(page, some(kind));
    await panel(page, 'Colours');
    const group = page.locator('details', { has: page.getByText('From your wallpaper') });
    await expect(group.getByRole('button', { name: 'Closest' })).toBeVisible();
    const before = (await stored(page)).library[0].palette;
    await group.getByRole('button', { name: 'Closest' }).click();
    await expect.poll(async () => (await stored(page)).library[0].palette).not.toEqual(before);
    await page.getByRole('button', { name: 'Undo' }).click();
    await expect.poll(async () => (await stored(page)).library[0].palette).toEqual(before);
    await page.getByRole('button', { name: 'Back to the gallery' }).click();
  }
});
