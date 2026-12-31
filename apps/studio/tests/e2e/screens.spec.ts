// A picture of every screen, plus checks that nothing sticks out and that
// everything can be read and reached.
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { drop, edit, expect, overlaps, panel, some, starter, test } from './studio';

const SIZES = [[1000, 640], [1440, 900], [1920, 1080]].filter(([w]) => !process.env.WIDTH || Number(process.env.WIDTH) === w);
const PANELS = ['Colours', 'Wallpaper', 'Scene', 'Widgets', 'Taskbar', 'Start', 'Dock', 'Mouse', 'Windows', 'Motion', 'Icons', 'Sounds', 'Hotkeys', 'Speed', 'About'];

for (const [width, height] of SIZES) for (const mode of ['light', 'dark'] as const) {
  test.describe(`${width}x${height} ${mode}`, () => {
    test.use({ viewport: { width, height } });
    const shoot = async (page: Page, name: string) => {
      // Pictures and shaders arrive a little later.
      await page.waitForLoadState('networkidle');
      await page.waitForTimeout(500);
      await page.screenshot({ path: `shots/${width}x${height}-${mode}/${name}.jpg`, quality: 82 });
      const wide = await page.evaluate(() => {
        const out: string[] = [];
        if (document.documentElement.scrollWidth > innerWidth || document.documentElement.scrollHeight > innerHeight) out.push('the page scrolls');
        for (const el of document.querySelectorAll('button, input, select, label, h1, h2, h3, p')) {
          const r = el.getBoundingClientRect(), box = el.closest('.scroll, .grid, .strip, .hi, dialog, [role=dialog]')?.getBoundingClientRect();
          if (r.width && !el.closest('.over, .handles') && (r.right > innerWidth + 1 || r.left < -1) && !el.closest('.strip')) out.push(`outside: ${el.tagName} ${el.textContent?.trim().slice(0, 40)}`);
          if (r.width && box && el.matches('.panel button, .panel input, .panel select') && r.right > box.right + 1) out.push(`cut off: ${el.tagName} ${el.getAttribute('aria-label') ?? el.textContent?.trim().slice(0, 40)}`);
        }
        return out;
      });
      expect.soft(wide, `${name} fits`).toEqual([]);
      expect.soft(await overlaps(page, '.panel'), `${name}: nothing lies over something else`).toEqual([]);
      if (width === 1440) {
        const { violations } = await new AxeBuilder({ page }).disableRules(['region', 'page-has-heading-one', 'heading-order']).analyze();
        expect.soft(violations.map((v) => `${v.id}: ${v.nodes.slice(0, 4).map((n) => `${n.target} ${n.any[0]?.message ?? n.failureSummary}`).join(' | ')}`), `${name} is accessible`).toEqual([]);
      }
    };

    test('welcome', async ({ page, open }) => {
      await open({ mode, welcomed: false });
      await shoot(page, '01-welcome');
      await page.getByRole('button', { name: 'Let’s go' }).click();
      await shoot(page, '02-welcome-pick');
      await page.getByRole('button', { name: 'This one' }).click();
      await shoot(page, '03-welcome-level');
    });

    test('gallery', async ({ page, open }) => {
      await open({ mode });
      await shoot(page, '10-home');
      await page.getByRole('button', { name: 'Open Start' }).click();
      await shoot(page, '11-home-start');
      await page.getByRole('button', { name: 'Close Start' }).click();
      await page.locator('.home').evaluate((el) => el.scrollTo(0, 9999));
      await shoot(page, '12-home-shelf');
      await page.locator('.home').evaluate((el) => el.scrollTo(0, 0));
      await page.getByRole('button', { name: 'Surprise me' }).click();
      await shoot(page, '13-home-surprise');
      await drop(page, [{ name: 'fern and foxglove.jpg', type: 'image/jpeg', path: new URL('../../../../content/images/paper-garden/wallpaper.jpg', import.meta.url) }], { x: 500, y: 300 });
      await expect(page.getByRole('radiogroup', { name: 'Colours from the picture' })).toBeVisible();
      await shoot(page, '13-home-picture');
      await page.getByRole('button', { name: 'Open a file' }).click();
      await expect(page.getByRole('heading', { name: 'Rainy Window' })).toBeVisible();
      await shoot(page, '14-incoming');
    });

    test('easy', async ({ page, open }) => {
      await open({ mode, level: 'easy' });
      await edit(page, some('any', 1));
      await shoot(page, '20-easy');
      await page.locator('.panel').evaluate((el) => el.scrollTo(0, 700));
      await shoot(page, '21-easy-more');
      await page.locator('.panel').evaluate((el) => el.scrollTo(0, 99999));
      await shoot(page, '22-easy-end');
    });

    test('studio panels', async ({ page, open }) => {
      test.slow();
      await open({ mode });
      await edit(page, some('any', 2));
      for (const [i, name] of PANELS.entries()) {
        await panel(page, name);
        if (name === 'Speed') await page.waitForTimeout(4000);
        await shoot(page, `${30 + i}-${name.toLowerCase()}`);
      }
      await panel(page, 'Mouse');
      await page.getByRole('tab', { name: 'Draw your own' }).click();
      await page.getByRole('button', { name: 'Start from this set' }).click();
      await shoot(page, '44-pointer-maker');
      await page.getByRole('button', { name: 'Share as a file' }).click();
      await page.getByRole('img', { name: `Preview of My ${some('any', 2)}` }).last().waitFor();
      await shoot(page, '45-share');
    });

    test('scenes', async ({ page, open }) => {
      test.slow();
      await open({ mode });
      await edit(page);
      await starter(page, 'A duck of your own');
      await shoot(page, '70-scene-duck');
      await page.getByRole('tab', { name: /^Reactions/ }).click();
      await shoot(page, '71-scene-reactions');
      await page.getByRole('tab', { name: 'Stage', exact: true }).click();
      await shoot(page, '72-scene-stage');
      await page.getByRole('tab', { name: 'Cast' }).click();
      await page.getByRole('button', { name: 'Duck', exact: true }).last().click();
      await shoot(page, '73-scene-actor');
      await page.getByRole('button', { name: 'Animations' }).click();
      await shoot(page, '74-scene-sheet');
      await page.getByRole('dialog').getByRole('button', { name: 'Done' }).click();
      for (const [i, name] of ['Toy shelf', 'Rain on the roofs', 'Collector’s cabinet'].entries()) {
        await page.getByRole('button', { name: 'Everyone' }).click({ timeout: 1000 }).catch(() => {});
        await page.getByRole('button', { name: 'Start from another scene' }).click();
        await page.getByRole('button', { name: new RegExp(`^${name}`) }).click();
        await page.waitForTimeout(400);
        if (i === 1) await page.getByRole('button', { name: 'Play' }).click();
        await shoot(page, `${75 + i}-scene-${name.split(' ')[0].toLowerCase()}`);
        if (i === 1) await page.keyboard.press('Escape');
      }
    });

    test('widgets', async ({ page, open }) => {
      await open({ mode });
      await edit(page, some('busy'));
      await panel(page, 'Widgets');
      await page.locator('.panel .name').first().click();
      await shoot(page, '50-widget');
      await page.getByRole('button', { name: 'Open its layers' }).click();
      await shoot(page, '51-widget-layers');
      await page.locator('.panel .list button').first().click();
      await shoot(page, '52-widget-layer');
      await page.getByRole('button', { name: 'Add a layer' }).click();
      await shoot(page, '53-widget-add');
      await page.keyboard.press('Escape');
      await page.getByRole('radio', { name: 'Options' }).check({ force: true });
      await shoot(page, '54-widget-options');
    });

    test('code', async ({ page, open }) => {
      await open({ mode, level: 'code' });
      await edit(page);
      for (const [i, tab] of ['Theme', 'Shader', 'Scripts', 'Style rules'].entries()) {
        await page.getByRole('tab', { name: tab }).click();
        await shoot(page, `${60 + i}-code-${tab.toLowerCase().replace(' ', '-')}`);
      }
    });
  });
}
