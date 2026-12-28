// What people do, done for real in the page.
import { mkdirSync, writeFileSync } from 'node:fs';
import { drop, edit, expect, panel, some, starter, stored, test } from './studio';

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
  await edit(page);
  await page.getByRole('button', { name: 'Back to the gallery' }).click();
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name: `My ${some()}` }).click();
  await page.getByRole('button', { name: 'Surprise me' }).click();
  await page.getByRole('button', { name: 'Make it mine' }).click();
  await expect(page.getByLabel('Theme name')).toBeVisible();
  const { library } = await stored(page);
  expect(library).toHaveLength(2);
  expect(library.map((t: any) => t.meta.name)).toContain(`My ${some()}`);
});

test('widgets are dragged, nudged, resized, copied and deleted, and undo brings it all back', async ({ page, open }) => {
  await open();
  await edit(page, some('busy'));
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
  await edit(page, some('any', 1));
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
  await edit(page);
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
  await edit(page);
  // Not every theme has a shader, so take a wallpaper that does.
  await page.getByRole('radio', { name: 'Studio' }).check({ force: true });
  await panel(page, 'Wallpaper');
  await page.getByRole('combobox', { name: 'Kind' }).selectOption('shader');
  await page.getByRole('radio', { name: 'Code' }).check({ force: true });
  await page.getByRole('tab', { name: 'Shader' }).click();
  const box = page.getByRole('textbox', { name: 'Shader' });
  await box.click();
  await page.keyboard.press('Control+End');
  await page.keyboard.type('\nfloat broken(');
  await expect(page.locator('.cm-lintRange-error').first()).toBeVisible();
  expect((await stored(page)).library[0].wallpapers.find((w: any) => w.source.type === 'shader').source.asset).toMatch(/^builtin:/);
  for (let i = 0; i < 15; i++) await page.keyboard.press('Backspace');
  await page.keyboard.type('\n// mine');
  await expect.poll(async () => (await stored(page)).library[0].wallpapers.find((w: any) => w.source.type === 'shader').source.asset).toMatch(/^assets\/.*\.hlsl$/);
  await expect(box).toBeFocused();
});

test('hotkeys are heard, not typed', async ({ page, open }) => {
  await open();
  await edit(page);
  await panel(page, 'Hotkeys');
  await page.getByRole('button', { name: 'Add a hotkey' }).click();
  const key = page.getByRole('button', { name: /change these keys$/ }).last();
  await expect(key).toBeFocused();
  await page.keyboard.press('Control+Shift+Digit1');
  await expect(key).toHaveText(/Ctrl\s*Shift\s*1/);
});

test('your own pointer is drawn and used', async ({ page, open }) => {
  await open();
  await edit(page);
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
  await edit(page);
  await page.getByLabel('Theme name').fill('<img src=x onerror=alert(1)>');
  await page.getByRole('button', { name: 'Back to the gallery' }).click();
  await expect(page.locator('img[src="x"]')).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1 }).or(page.locator('.name', { hasText: '<img' })).first()).toBeVisible();
});

test('deleting a theme can be undone', async ({ page, open }) => {
  await open();
  await edit(page);
  await page.getByRole('button', { name: 'Back to the gallery' }).click();
  await page.getByRole('button', { name: `More for My ${some()}` }).click();
  await page.getByRole('button', { name: 'Delete' }).click();
  await expect(page.getByRole('button', { name: `More for My ${some()}` })).toHaveCount(0);
  await page.getByRole('status').getByRole('button', { name: 'Undo' }).click();
  await expect(page.getByRole('button', { name: `More for My ${some()}` })).toBeVisible();
});

test('everything can be reached with the keyboard, and focus shows', async ({ page, open }) => {
  await open();
  await edit(page);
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
  // Other tests share this machine, so one slow moment does not count.
  await expect.poll(frames, { timeout: 20_000 }).toBeGreaterThan(8);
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

const files = new URL('../../src/starters/', import.meta.url);
const scene = async (page: any) => (await stored(page)).library[0].wallpapers.map((w: any) => w.source).find((s: any) => s.type === 'scene');

test('temporary: what the stage shows after a throw', async ({ page, open }) => {
  test.setTimeout(150_000); mkdirSync('shots/scene', { recursive: true });
  await open({ calm: false }); await edit(page); await starter(page, 'A duck of your own');
  const stage = page.getByRole('region', { name: 'Stage' }).locator('.stage'), box = (await stage.boundingBox())!, k = box.width / 1920;
  const shot = () => stage.locator('canvas').evaluate((c: HTMLCanvasElement) => { const d = c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data; let h = 0; for (let i = 0; i < d.length; i += 97) h = Math.imul(h ^ d[i], 16777619); return { h, url: c.toDataURL('image/jpeg', 0.6), t: Math.round(performance.now()) }; });
  for (let n = 0; n < 14; n++) {
    await page.getByRole('button', { name: 'Play' }).click();
    await expect(page.getByRole('button', { name: 'Stop' })).toBeVisible();
    await page.waitForTimeout(300);
    const at = { x: box.x + 760 * k, y: box.y + 850 * k }, still = await shot();
    await page.mouse.move(at.x, at.y); await page.mouse.down(); await page.mouse.move(at.x + 120 * k, at.y - 200 * k, { steps: 8 });
    await page.waitForTimeout(250);
    const held = await shot();
    await page.mouse.up();
    await page.waitForTimeout(900);
    const after = await shot();
    console.log(`throw ${n}: still ${still.h} held ${held.h} after ${after.h}, ${held.t - still.t} and ${after.t - held.t} ms${still.h === after.h ? '  SAME' : ''}`);
    if (still.h === after.h || n === 0) for (const [name, s] of Object.entries({ still, held, after })) writeFileSync(`shots/scene/throw-${n}-${name}.jpg`, Buffer.from(s.url.split(',')[1], 'base64'));
    await page.keyboard.press('Escape');
    await expect(page.getByRole('button', { name: 'Play' })).toBeVisible();
  }
});

test('a duck moves, is petted and picked up, two clicks after opening a theme', async ({ page, open }) => {
  await open({ calm: false });
  await edit(page);
  await starter(page, 'A duck of your own');
  await expect.poll(async () => (await scene(page))?.actors.length).toBe(1);
  expect((await scene(page))?.background).toMatch(/^assets\/pond-stage-[0-9a-f]{8}\.jpg$/);
  const stage = page.getByRole('region', { name: 'Stage' }).locator('.stage'), box = (await stage.boundingBox())!, k = box.width / 1920;
  await page.getByRole('button', { name: 'Play' }).click();
  await expect(page.getByRole('button', { name: 'Stop' })).toBeVisible();
  await page.waitForTimeout(300);
  const look = () => stage.locator('canvas').evaluate((c: HTMLCanvasElement) => { const d = c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data; let h = 0; for (let i = 0; i < d.length; i += 97) h = Math.imul(h ^ d[i], 16777619); return h; });
  const at = { x: box.x + 760 * k, y: box.y + 850 * k }, still = await look();
  await page.mouse.move(at.x, at.y); await page.mouse.down(); await page.mouse.move(at.x + 120 * k, at.y - 200 * k, { steps: 8 });
  await page.waitForTimeout(250);
  await page.screenshot({ path: 'shots/scene/duck-held.jpg', quality: 82 });
  await page.mouse.up();
  await page.waitForTimeout(900);
  expect(await look()).not.toBe(still);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Play' })).toBeVisible();
  expect((await scene(page)).actors[0]).toMatchObject({ x: 760, y: 930 }); // Playing changes nothing.
});

test('from an empty stage to a walking, clickable animal', async ({ page, open }) => {
  test.slow(); // Many steps on a machine without a graphics card.
  await open();
  await edit(page);
  await starter(page, 'Empty stage');
  await drop(page, [{ name: 'stage.jpg', type: 'image/jpeg', path: new URL('pond/stage.jpg', files) }]);
  await expect.poll(async () => (await scene(page))?.background).toMatch(/^assets\//);
  await drop(page, [{ name: 'my duck.png', type: 'image/png', path: new URL('pond/duck.png', files) }]);
  await expect(page.getByRole('textbox', { name: 'Name', exact: true })).toHaveValue(/duck/i);
  // The sheet is cut without being told how.
  await page.getByRole('button', { name: 'It is a sheet of pictures' }).click();
  const dialog = page.getByRole('dialog', { name: 'Animations' });
  await expect(dialog.getByRole('spinbutton', { name: 'Across' })).toHaveValue('4');
  await expect(dialog.getByRole('spinbutton', { name: 'Down' })).toHaveValue('2');
  await page.screenshot({ path: 'shots/scene/sheet.jpg', quality: 82 });
  await dialog.getByRole('button', { name: 'Done' }).click();
  await page.getByRole('button', { name: 'Give it something to do' }).click();
  await page.getByRole('button', { name: 'Walks around', exact: true }).click();
  await page.getByRole('button', { name: 'Draw where it may walk' }).click();
  const box = (await page.getByRole('region', { name: 'Stage' }).locator('.stage').boundingBox())!, p = (x: number, y: number) => [box.x + box.width * x, box.y + box.height * y] as const;
  await page.mouse.move(...p(0.1, 0.8)); await page.mouse.down();
  for (const [x, y] of [[0.5, 0.78], [0.9, 0.8], [0.9, 0.95], [0.5, 0.96], [0.1, 0.95], [0.1, 0.82]]) await page.mouse.move(...p(x, y), { steps: 5 });
  await page.mouse.up();
  await page.screenshot({ path: 'shots/scene/area.jpg', quality: 82 });
  await page.getByRole('button', { name: 'Done' }).click();
  await page.getByRole('button', { name: 'When it is clicked…' }).click();
  await page.getByRole('button', { name: 'Choose what happens' }).click();
  await page.getByRole('button', { name: 'Show hearts, stars or a splash' }).click();
  await page.screenshot({ path: 'shots/scene/actor.jpg', quality: 82 });
  await expect.poll(async () => (await scene(page))?.rules.length).toBe(1);
  const s = await scene(page), duck = s.actors[0];
  expect(s.zones).toHaveLength(1);
  expect(duck.y).toBeGreaterThan(1080 * 0.78); // It was put down where it may walk.
  expect(duck.moves).toMatchObject([{ type: 'wander', zone: s.zones[0].id }]);
  expect(s.rules[0]).toMatchObject({ when: [{ type: 'click', actor: duck.id }], run: [{ do: { type: 'burst', style: 'hearts', actor: duck.id } }] });
  // Everything goes back, one step at a time. What is stored follows a moment later, so
  // the button can turn off just before a click: such a click must not wait for ever.
  const undo = page.getByRole('button', { name: 'Undo', exact: true });
  for (let i = 0; i < 25 && await scene(page); i++) { await undo.click({ timeout: 1000 }).catch(() => {}); await page.waitForTimeout(120); }
  await expect.poll(async () => await scene(page)).toBeUndefined();
});

test('pages come with a way there and back', async ({ page, open }) => {
  await open();
  await edit(page);
  await starter(page, 'Toy shelf');
  await page.getByRole('tab', { name: 'Stage', exact: true }).click();
  await page.getByRole('button', { name: 'Add a page' }).click();
  await expect.poll(async () => (await scene(page))?.pages).toEqual(['Home', 'Page 2']);
  const s = await scene(page);
  expect(s.rules.filter((r: any) => r.run[0].do.type === 'page').map((r: any) => r.run[0].do.page).sort()).toEqual(['Home', 'Page 2']);
  await page.screenshot({ path: 'shots/scene/pages.jpg', quality: 82 });
});

test('a sound for an event, and dropped music with a condition', async ({ page, open }) => {
  await open();
  await edit(page);
  await panel(page, 'Sounds');
  const set = page.getByRole('group', { name: 'Nature' }).getByRole('button').first();
  await set.click(); await expect(set).toHaveAttribute('aria-pressed', 'true');
  await set.click(); await expect(set).toHaveAttribute('aria-pressed', 'false');
  await page.getByRole('button', { name: /^Sound when: An app opens/ }).click();
  await page.locator('.pop:popover-open li .name').first().click();
  await expect.poll(async () => (await stored(page)).library[0].rules.map((r: any) => [r.when[0].event, r.run[0].do.type, r.run[0].do.sounds.length])).toContainEqual(['appOpen', 'sound', 1]);
  await page.screenshot({ path: 'shots/scene/sound.jpg', quality: 82 });
  await page.keyboard.press('Escape');
  const before = (await stored(page)).library[0].audio.music.length;
  await drop(page, [{ name: 'rain.wav', type: 'audio/wav', path: new URL('../../../../content/sounds/wood/ask.wav', import.meta.url) }]);
  await expect.poll(async () => (await stored(page)).library[0].audio.music[0]?.tracks.at(-1)).toMatch(/^assets\/rain-[0-9a-f]{8}\.wav$/);
  expect((await stored(page)).library[0].audio.music.length).toBe(Math.max(1, before));
  await page.getByRole('button', { name: /^(only if…|and…)/ }).first().click();
  await page.getByRole('button', { name: 'In a season' }).click();
  await expect.poll(async () => (await stored(page)).library[0].audio.music[0].onlyIf.at(-1)).toMatchObject({ type: 'season' });
  await page.screenshot({ path: 'shots/scene/music.jpg', quality: 82 });
});

test('a picture dropped on an icon replaces it', async ({ page, open }) => {
  await open();
  await edit(page);
  await panel(page, 'Icons');
  await page.locator('.packs button').last().click();
  const cell = page.locator('[data-role="mail"]');
  await cell.scrollIntoViewIfNeeded();
  const box = (await cell.boundingBox())!;
  await drop(page, [{ name: 'duck.png', type: 'image/png', path: new URL('pond/duck.png', files) }], { x: box.x + 20, y: box.y + 20 });
  await expect.poll(async () => (await stored(page)).library[0].icons.pack?.files.mail).toMatch(/^assets\/duck-/);
  await page.screenshot({ path: 'shots/scene/icons.jpg', quality: 82 });
});

test('the scene has its own script, with a start that names its actors', async ({ page, open }) => {
  await open();
  await edit(page);
  await starter(page, 'A duck of your own');
  await page.getByRole('radio', { name: 'Code' }).check({ force: true });
  await page.getByRole('tab', { name: 'Scripts' }).click();
  await expect(page.getByRole('combobox', { name: 'Script of' })).toHaveValue('$scene');
  await page.getByRole('button', { name: 'Write one' }).click();
  await expect.poll(async () => (await scene(page))?.script).toContain('who == "duck"');
  await page.getByRole('textbox', { name: 'Script' }).click();
  await page.keyboard.press('Control+End');
  await page.keyboard.type('fn event(kind, who, what) ]');
  await expect(page.locator('.cm-lintRange-error').first()).toBeVisible();
});
