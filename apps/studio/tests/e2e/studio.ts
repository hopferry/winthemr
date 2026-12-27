// Opens the studio in a known state and fails a test on any page error.
import { expect, test as base, type Page } from '@playwright/test';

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
export async function edit(page: Page, name = 'Dunes') {
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name, exact: true }).click();
  await page.getByRole('button', { name: 'Make it mine' }).click();
  await expect(page.getByLabel('Theme name')).toHaveValue(`My ${name}`);
}
export const panel = (page: Page, name: string) => page.getByRole('navigation', { name: 'Parts of the theme' }).getByRole('button', { name, exact: true }).click();

/** What the pretend PC has stored. */
export const stored = (page: Page) => page.evaluate(() => JSON.parse(localStorage.getItem('winthemr.mock') ?? '{}'));
