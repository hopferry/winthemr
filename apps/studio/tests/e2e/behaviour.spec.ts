// What people do, done for real in the page.
import { edit, expect, panel, stored, test } from './studio';

test('a surprise keeps locked parts, can be undone and becomes a theme of its own', async ({ page, open }) => {
  await open();
  const title = page.locator('.hero h1'), first = await title.textContent();
  await page.getByRole('button', { name: 'Surprise me' }).click();
  await expect(title).not.toHaveText(first!);
  await page.getByRole('button', { name: 'Previous surprise' }).click();
  await expect(title).toHaveText(first!);
  await page.getByRole('button', { name: 'Surprise me' }).click();
  const made = await title.textContent();
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  await expect(page.getByText(`${made} is on your desktop`)).toBeVisible();
  await expect(page.getByText('On your desktop', { exact: true })).toBeVisible();
  const { library, applied } = await stored(page);
  expect(library.map((t: any) => t.meta.name)).toEqual([made]);
  expect(applied).toBe(library[0].meta.id);
  await page.getByRole('banner').getByRole('button', { name: 'Back to normal' }).click();
  await expect(page.getByText('Windows looks like it did before WinThemr')).toBeVisible();
  expect((await stored(page)).applied).toBeNull();
});

test('mixing from my own theme does not overwrite it', async ({ page, open }) => {
  await open();
  await edit(page, 'Dunes');
  await page.getByRole('button', { name: 'Back to the gallery' }).click();
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name: 'My Dunes' }).click();
  await page.getByRole('button', { name: 'Surprise me' }).click();
  await page.getByRole('button', { name: 'Make it mine' }).click();
  await expect(page.getByLabel('Theme name')).toBeVisible();
  const { library } = await stored(page);
  expect(library).toHaveLength(2);
  expect(library.map((t: any) => t.meta.name)).toContain('My Dunes');
});

test('widgets are dragged, nudged, resized, copied and deleted, and undo brings it all back', async ({ page, open }) => {
  await open();
  await edit(page, 'Mission Control');
  await panel(page, 'Widgets');
  const now = async () => (await stored(page)).library[0].widgets.map((w: any) => [w.id, w.x, w.y, w.width, w.height, w.scale]);
  const before = await now();
  const thing = page.locator('.stage .thing').first(), box = (await thing.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2 + 60, box.y + box.height / 2 + 35, { steps: 6 });
  await page.mouse.up();
  await expect.poll(async () => JSON.stringify(await now())).not.toBe(JSON.stringify(before));
  const dragged = await now();
  await page.keyboard.press('ArrowRight');
  await expect.poll(async () => JSON.stringify(await now())).not.toBe(JSON.stringify(dragged));
  await page.keyboard.press('Control+d');
  await expect.poll(async () => (await now()).length).toBe(before.length + 1);
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await now()).length).toBe(before.length);
  for (let i = 0; i < 4; i++) { await page.getByRole('button', { name: 'Undo', exact: true }).click(); await page.waitForTimeout(80); }
  await expect.poll(async () => JSON.stringify(await now())).toBe(JSON.stringify(before));
});

test('easy sliders reshape everything and go back', async ({ page, open }) => {
  await open({ level: 'easy' });
  await edit(page, 'Paper Hills');
  const read = async () => (await stored(page)).library[0];
  // Opening a theme gives nameless parts an id.
  const plain = (t: unknown) => JSON.stringify(t).replace(/"id":"[^"]*"/g, '');
  const before = await read();
  await page.getByRole('slider', { name: 'Roundness' }).fill('0');
  await expect.poll(async () => (await read()).start.radius).toBe(0);
  await page.getByRole('slider', { name: 'Roundness' }).fill('1');
  await expect.poll(async () => plain(await read())).toBe(plain(before));
  await page.getByRole('button', { name: /colours$/ }).nth(2).click();
  await expect.poll(async () => (await read()).palette.accent).not.toBe(before.palette.accent);
});

test('the code level explains mistakes and applies good edits at once', async ({ page, open }) => {
  await open({ level: 'code' });
  await edit(page, 'Dunes');
  const box = page.getByRole('textbox', { name: 'Theme', exact: true });
  const set = async (text: string) => { await box.click(); await page.keyboard.press('Control+a'); await page.evaluate((t) => navigator.clipboard?.writeText(t).catch(() => {}), text); await box.fill(text); };
  const theme = (await stored(page)).library[0];
  await set(JSON.stringify({ ...theme, dock: { ...theme.dock, iconSize: 'huge' } }, null, 2));
  await expect(page.getByRole('tab', { name: /Theme/ }).locator('i')).toHaveText('1');
  await expect(page.getByRole('alert')).toContainText('dock.iconSize');
  await page.getByRole('button', { name: 'Show me' }).click();
  await expect(page.locator('.cm-lintRange-error').first()).toContainText('iconSize');
  expect((await stored(page)).library[0].dock.iconSize).toBe(theme.dock.iconSize);
  await set(JSON.stringify({ ...theme, dock: { ...theme.dock, iconSize: 77 } }, null, 2));
  await expect.poll(async () => (await stored(page)).library[0].dock.iconSize).toBe(77);
});

test('a built-in shader becomes your own when you change it', async ({ page, open }) => {
  await open({ level: 'code' });
  await edit(page, 'Northern Lights');
  await page.getByRole('tab', { name: 'Shader' }).click();
  const box = page.getByRole('textbox', { name: 'Shader' });
  await box.click();
  await page.keyboard.press('Control+End');
  await page.keyboard.type('\nfloat broken(');
  await expect(page.locator('.cm-lintRange-error').first()).toBeVisible();
  expect((await stored(page)).library[0].wallpapers[0].source.asset).toMatch(/^builtin:/);
  for (let i = 0; i < 15; i++) await page.keyboard.press('Backspace');
  await page.keyboard.type('\n// mine');
  await expect.poll(async () => (await stored(page)).library[0].wallpapers[0].source.asset).toMatch(/^assets\/.*\.hlsl$/);
  await expect(box).toBeFocused();
});

test('hotkeys are heard, not typed', async ({ page, open }) => {
  await open();
  await edit(page, 'Dunes');
  await panel(page, 'Hotkeys');
  await page.getByRole('button', { name: 'Add a hotkey' }).click();
  const key = page.getByRole('button', { name: /change these keys$/ }).last();
  await expect(key).toBeFocused();
  await page.keyboard.press('Control+Shift+Digit1');
  await expect(key).toHaveText(/Ctrl\s*Shift\s*1/);
});

test('your own pointer is drawn and used', async ({ page, open }) => {
  await open();
  await edit(page, 'Dunes');
  await panel(page, 'Mouse');
  await page.getByRole('tab', { name: 'Draw your own' }).click();
  const board = (await page.getByLabel('Drawing board').boundingBox())!;
  await page.mouse.move(board.x + 20, board.y + 20); await page.mouse.down(); await page.mouse.move(board.x + 160, board.y + 160, { steps: 8 }); await page.mouse.up();
  await page.getByRole('button', { name: 'Use this pointer' }).click();
  await expect(page.getByText('Your pointer is in the theme')).toBeVisible();
  await expect.poll(async () => (await stored(page)).library[0].mouse.cursors.files.Arrow).toMatch(/^assets\/cursor-arrow-[0-9a-f]{8}\.cur$/);
});

test('a shared theme is shown before it is added, and its text is only text', async ({ page, open }) => {
  await open();
  await page.getByRole('button', { name: 'Open a file' }).click();
  await expect(page.getByRole('heading', { name: 'What it asks for' })).toBeVisible();
  expect((await stored(page)).library ?? []).toEqual([]);
  await page.getByRole('button', { name: 'No thanks' }).click();
  expect((await stored(page)).library ?? []).toEqual([]);
  await edit(page, 'Dunes');
  await page.getByLabel('Theme name').fill('<img src=x onerror=alert(1)>');
  await page.getByRole('button', { name: 'Back to the gallery' }).click();
  await expect(page.locator('img[src="x"]')).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1 }).or(page.locator('.name', { hasText: '<img' })).first()).toBeVisible();
});

test('deleting a theme can be undone', async ({ page, open }) => {
  await open();
  await edit(page, 'Dunes');
  await page.getByRole('button', { name: 'Back to the gallery' }).click();
  await page.getByRole('button', { name: 'More for My Dunes' }).click();
  await page.getByRole('button', { name: 'Delete' }).click();
  await expect(page.getByRole('button', { name: 'More for My Dunes' })).toHaveCount(0);
  await page.getByRole('status').getByRole('button', { name: 'Undo' }).click();
  await expect(page.getByRole('button', { name: 'More for My Dunes' })).toBeVisible();
});

test('everything can be reached with the keyboard, and focus shows', async ({ page, open }) => {
  await open();
  await edit(page, 'Dunes');
  await page.getByRole('button', { name: 'Back to the gallery' }).focus();
  const seen = new Set<string>();
  for (let i = 0; i < 40; i++) {
    await page.keyboard.press('Tab');
    const at = await page.evaluate(() => { const e = document.activeElement as HTMLElement, s = getComputedStyle(e), w = e.closest('label')?.querySelector('i, .track'); return { name: e.getAttribute('aria-label') ?? e.textContent?.trim().slice(0, 30) ?? '', ring: s.outlineStyle !== 'none' || s.boxShadow !== 'none' || (!!w && getComputedStyle(w).outlineStyle !== 'none') }; });
    seen.add(at.name);
    expect.soft(at.ring, `focus shows on “${at.name}”`).toBe(true);
  }
  for (const n of ['Share as a file', 'Apply', 'Colours']) expect(seen).toContain(n);
});

test('previews adapt to a slow machine', async ({ page, open }) => {
  await open({ calm: false });
  const frames = () => page.evaluate(() => new Promise<number>((r) => { let n = 0; const end = performance.now() + 2000; const f = () => { n++; if (performance.now() < end) requestAnimationFrame(f); else r(n / 2); }; f(); }));
  await page.waitForTimeout(6000); // Time to find a size this machine can draw.
  const fps = await frames();
  console.log(`gallery on a processor-only runner: ${fps} fps`);
  expect(fps).toBeGreaterThan(8);
});

test('starting with Windows is off until asked for', async ({ page, open }) => {
  await open();
  const boot = page.getByRole('switch', { name: /Start WinThemr with Windows/ }), options = page.getByRole('banner').getByRole('button', { name: 'Options' });
  await options.click();
  await expect(boot).not.toBeChecked();
  await boot.check();
  await page.keyboard.press('Escape');
  await expect(boot).toBeHidden();
  await options.click();
  await expect(boot).toBeChecked();
});
