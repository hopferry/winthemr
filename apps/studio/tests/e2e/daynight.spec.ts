// A look with a day and a night side, as a person makes one.
import { mkdirSync } from 'node:fs';
import { edit, expect, overlaps, panel, stored, test } from './studio';

type Stored = { palette: Record<string, string>; wallpapers: unknown[]; windows: { darkApps: boolean | null }; dayNight: { on: boolean; when: string; dayFrom: string; nightFrom: string; main: string; windows: boolean; other: { palette: Record<string, string>; wallpapers: { source: { type: string }; dim: number }[]; dim: number } } | null };
const mine = async (page: Parameters<typeof stored>[0]) => (await stored(page)).library[0] as Stored;
/** `SHOTS=1` keeps pictures to look at. */
const shoot = async (page: Parameters<typeof stored>[0], name: string) => { if (process.env.SHOTS) { mkdirSync('shots/daynight', { recursive: true }); await page.waitForTimeout(900); await page.screenshot({ path: `shots/daynight/${name}.jpg`, type: 'jpeg', quality: 88 }); } };

test('a night side is made, changed on its own, saved and undone', async ({ page, open }) => {
  await open();
  await edit(page, 'Linen');
  const before = await mine(page);
  expect(before.dayNight).toBeNull();
  const group = page.locator('details', { hasText: 'Day and night' }).first();
  await shoot(page, '1-off');
  await group.getByRole('switch', { name: 'Two sides' }).check();
  await expect(group.getByText('Today the sun rises at 05:12 and sets at 21:33.')).toBeVisible();
  await shoot(page, '2-day');
  await expect.poll(async () => (await mine(page)).dayNight?.on).toBe(true);
  const made = await mine(page);
  expect(made.palette).toMatchObject(before.palette);
  expect(made.dayNight).toMatchObject({ when: 'sun', main: 'day', windows: true, other: { wallpapers: [] } });

  // Looking at the night changes nothing.
  await group.getByRole('radio', { name: 'Night' }).check({ force: true });
  await expect(page.getByText(made.dayNight!.other.palette.bg).first()).toBeVisible();
  await shoot(page, '3-night');
  await page.waitForTimeout(600);
  expect(await mine(page)).toEqual(made);

  // Another set of colours and another wallpaper, only for the night.
  await page.getByRole('button', { name: 'Berry' }).click();
  await expect.poll(async () => (await mine(page)).dayNight!.other.palette.accent).toBe('#FF4F8B');
  await panel(page, 'Wallpaper');
  await expect(page.getByRole('radio', { name: 'Night' })).toBeChecked();
  await page.getByRole('combobox', { name: 'Kind' }).selectOption('gradient');
  await expect.poll(async () => (await mine(page)).dayNight!.other.wallpapers[0]?.source.type).toBe('gradient');
  await shoot(page, '4-night-wallpaper');
  let now = await mine(page);
  expect([now.palette, now.wallpapers, now.windows]).toEqual([made.palette, before.wallpapers, before.windows]);
  await page.getByRole('radio', { name: 'Day' }).check({ force: true });
  await shoot(page, '5-day-again');

  // Undo goes through both sides.
  await page.keyboard.press('Control+z'); await page.keyboard.press('Control+z');
  await expect.poll(async () => (await mine(page)).dayNight).toEqual(made.dayNight);

  await panel(page, 'Colours');
  await group.getByRole('radio', { name: 'At set times' }).check({ force: true });
  await group.getByLabel('Night from').fill('21:30');
  await group.getByRole('switch', { name: 'Windows goes along' }).uncheck();
  await expect.poll(async () => { const d = (await mine(page)).dayNight!; return [d.when, d.nightFrom, d.windows]; }).toEqual(['times', '21:30', false]);
  await shoot(page, '6-times');
  expect(await overlaps(page)).toEqual([]);
  await group.getByRole('switch', { name: 'Two sides' }).uncheck();
  await expect.poll(async () => (await mine(page)).dayNight!.on).toBe(false);
  now = await mine(page);
  expect(now.palette).toEqual(made.palette);
});

test('the sun is asked for where the person is', async ({ page, open }) => {
  await open();
  await edit(page, 'Linen');
  await page.getByRole('switch', { name: 'Two sides' }).check();
  await expect(page.getByText('Guessed from the region and time zone in Windows.')).toBeVisible();
  const city = page.getByLabel('A city near you');
  await city.fill('Atlantis'); await city.press('Enter');
  await expect(page.getByText('WinThemr couldn’t find that city.')).toBeVisible();
  await city.fill('Tromso'); await page.getByRole('button', { name: 'Use', exact: true }).click();
  await expect(page.getByText('Today the sun does not set, so it stays day.')).toBeVisible();
  await expect(page.getByText('For Tromsø.')).toBeVisible();
  // It belongs to this PC, not to the look.
  expect(JSON.stringify((await stored(page)).library)).not.toMatch(/Troms/);
  await page.getByRole('button', { name: 'Guess instead' }).click();
  await expect(page.getByText('Today the sun rises at 05:12')).toBeVisible();
});

test('Easy has one switch, and Code shows the file itself', async ({ page, open }) => {
  await open({ level: 'easy' });
  await edit(page, 'Linocut Woods');
  await page.getByRole('switch', { name: 'Day and night' }).check();
  await shoot(page, '7-easy');
  await expect.poll(async () => (await mine(page)).dayNight?.on).toBe(true);
  await page.getByRole('radio', { name: 'Studio' }).check({ force: true });
  await page.getByRole('radio', { name: 'Night' }).check({ force: true });
  await shoot(page, '8-night');
  await page.getByRole('radio', { name: 'Code' }).check({ force: true });
  await expect(page.locator('.cm-content')).toBeVisible();
  await page.getByRole('radio', { name: 'Studio' }).check({ force: true });
  await expect(page.getByRole('radio', { name: 'Day', exact: true })).toBeChecked();
});
