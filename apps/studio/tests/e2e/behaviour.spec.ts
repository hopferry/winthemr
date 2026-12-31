// What people do, done for real in the page.
import { fileURLToPath } from 'node:url';
import { drop, edit, expect, panel, some, starter, stored, test, overlaps } from './studio';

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

test('a look starts with Windows by itself, and a no is kept but not hidden', async ({ page, open }) => {
  await open();
  const boot = page.getByRole('switch', { name: /Start WinThemr with Windows/ }), options = page.getByRole('banner').getByRole('button', { name: 'Options' });
  const warning = page.getByText('Your look will be gone after a restart.'), apply = page.getByRole('button', { name: 'Apply', exact: true });
  const applied = () => expect(page.getByText('On your desktop', { exact: true })).toBeVisible();
  const set = async (on: boolean) => { await options.click(); await boot.setChecked(on); await page.keyboard.press('Escape'); await expect(boot).toBeHidden(); };
  await options.click();
  await expect(boot).not.toBeChecked();
  await page.keyboard.press('Escape');
  await expect(warning).toBeHidden();
  await apply.click();
  await applied();
  await expect(warning).toBeHidden();
  await options.click();
  await expect(boot).toBeChecked();
  await page.keyboard.press('Escape');
  await set(false);
  await expect(warning).toBeVisible();
  await apply.click();
  await expect(page.getByText(/is on your desktop$/)).toBeVisible();
  await expect(warning).toBeVisible();
  await page.getByRole('button', { name: 'Keep my look' }).click();
  await expect(warning).toBeHidden();
  await options.click();
  await expect(boot).toBeChecked();
});

const files = new URL('../../src/starters/', import.meta.url);
const scene = async (page: any) => (await stored(page)).library[0].wallpapers.map((w: any) => w.source).find((s: any) => s.type === 'scene');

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
  const held = await look();
  expect(held).not.toBe(still);
  await page.mouse.up();
  // Where it lands depends on the throw; off the meadow it even goes back to where it stood.
  await expect.poll(look).not.toBe(held);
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
  await expect.poll(async () => (await scene(page))?.rules[0]?.run.length).toBe(1);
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

test('a step that is tried out changes values, and shows who waits for them', async ({ page, open }) => {
  await open();
  await edit(page);
  await starter(page, 'A duck of your own');
  await expect.poll(async () => (await scene(page))?.actors.length).toBe(1);
  // A second duck that is only there once somebody has counted.
  await page.evaluate(() => {
    const all = JSON.parse(localStorage.getItem('winthemr.mock')!), s = all.library[0].wallpapers.map((w: any) => w.source).find((x: any) => x.type === 'scene');
    s.state = { eggs: 0 };
    Object.assign(s.actors[0], { moves: [], grab: null });
    s.actors.push({ ...s.actors[0], id: 'second', name: 'Second', x: 1300, visible: '{state.eggs}' });
    s.rules = [{ ...s.rules[0], name: 'Count', when: [{ type: 'signal', name: 'never' }], onlyIf: [], pickOne: false, run: [{ after: 0, do: { type: 'add', name: 'eggs', by: 1 } }] }];
    localStorage.setItem('winthemr.mock', JSON.stringify(all));
  });
  const place = page.getByRole('region', { name: 'Stage' }).locator('.stage canvas');
  /** How much blue there is at a duck's height: much on a white duck, little on grass. */
  const at = (x: number) => place.evaluate((c: HTMLCanvasElement, x) => { const k = c.width / 1920, d = c.getContext('2d')!.getImageData((x - 40) * k, 850 * k, 80 * k, 40 * k).data; let n = 0, sum = 0; for (let i = 0; i < d.length; i += 4) { n++; sum += d[i + 2]; } return sum / n; }, x);
  await page.reload();
  const gallery = page.getByRole('region', { name: 'All themes' });
  await gallery.getByRole('button', { name: `My ${some()}`, exact: true }).click();
  // In the gallery the second one is not there. In the editor it is faint, so it can be changed.
  await page.screenshot({ path: 'shots/scene/hidden-gallery.jpg', quality: 82 });
  await page.getByRole('button', { name: 'Edit', exact: true }).click();
  await panel(page, 'Scene');
  await expect(place).toBeVisible();
  await expect.poll(() => at(760)).toBeGreaterThan(150);
  const grass = await at(1550), faint = await at(1300);
  expect(faint).toBeGreaterThan(grass + 15);
  await page.screenshot({ path: 'shots/scene/hidden-editor.jpg', quality: 82 });
  await page.getByRole('tab', { name: /^Reactions/ }).click();
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  // Hidden from the first picture on, while the first duck stands there.
  await expect.poll(() => at(1300)).toBeLessThan(faint - 10);
  await expect.poll(() => at(760)).toBeGreaterThan(150);
  await page.screenshot({ path: 'shots/scene/hidden-playing.jpg', quality: 82 });
  await page.getByRole('button', { name: 'Try it now' }).click();
  await expect.poll(() => at(1300)).toBeGreaterThan(150);
  await page.screenshot({ path: 'shots/scene/tried.jpg', quality: 82 });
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

test('every word and button of a long rule has its own place', async ({ page, open }) => {
  await page.setViewportSize({ width: 1000, height: 640 });
  await open();
  await edit(page);
  await page.waitForTimeout(600);
  await page.evaluate(() => {
    const store = JSON.parse(localStorage.getItem('winthemr.mock')!), theme = store.library[0];
    const sound = (name: string) => ({ type: 'sound', sounds: [`builtin:sound/${name}`], volume: 0.8, vary: 0.1 });
    theme.rules = [{ name: 'Long', off: true, when: [{ type: 'system', event: 'appOpen', app: 'notepad.exe' }, { type: 'every', seconds: 20, vary: 10 }], onlyIf: [{ type: 'season', is: 'winter' }, { type: 'any', any: [{ type: 'musicPlaying' }, { type: 'onBattery' }] }],
      chance: 1, cooldown: 0, pickOne: false, run: [{ after: 0, do: sound('wood/ask') }, { after: 2, do: sound('wood/ask') }] }];
    localStorage.setItem('winthemr.mock', JSON.stringify(store));
  });
  await page.reload();
  await page.getByRole('button', { name: 'Edit', exact: true }).click();
  await panel(page, 'Sounds');
  const rule = page.getByRole('article', { name: 'Long' });
  await rule.scrollIntoViewIfNeeded();
  const text = (await rule.innerText()).replace(/\s+/g, ' ');
  expect(text).toContain('or every 20 s');
  expect(text).toContain('another app plays sound or it runs on battery');
  expect(text).toContain('after 2 s play');
  expect(text).toContain('80% loud 10% different');
  expect(await overlaps(page, 'article')).toEqual([]);
  await rule.screenshot({ path: 'shots/scene/rule.png' });
  await rule.getByRole('button', { name: 'Remove this' }).first().click();
  await expect.poll(async () => (await stored(page)).library[0].rules[0].when.length).toBe(1);
  await rule.getByRole('button', { name: 'More about this rule' }).click();
  await expect(page.getByLabel('Name of this rule')).toBeVisible();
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
  await expect.poll(async () => (await stored(page)).library[0].icons.pack?.files.mail, { timeout: 15_000 }).toMatch(/^assets\/duck-/);
  await page.screenshot({ path: 'shots/scene/icons.jpg', quality: 82 });
});

test('every app and icon can get its own picture', async ({ page, open }) => {
  await open();
  await edit(page);
  await panel(page, 'Icons');
  await page.locator('.packs button').last().click();
  const own = async () => (await stored(page)).library[0].icons.pack?.files ?? {};
  const pick = async (name: string, file: URL) => { const chooser = page.waitForEvent('filechooser'); await page.getByRole('button', { name: `${name}: choose a picture`, exact: true }).click(); await (await chooser).setFiles(fileURLToPath(file)); };
  for (const name of ['Start', 'Search', 'Task View', 'Widgets', 'This PC', 'Full bin', 'Other apps', 'Spotify', 'Task Manager']) await expect(page.getByRole('button', { name: `${name}: choose a picture`, exact: true })).toHaveCount(1);
  const find = page.getByRole('searchbox', { name: 'Find an app or icon' });
  await find.fill('spot');
  await expect(page.locator('.tile')).toHaveCount(1);
  await pick('Spotify', new URL('pond/duck.png', files));
  await expect.poll(async () => (await own())['spotify.exe'], { timeout: 15_000 }).toMatch(/^assets\/duck-.*\.png$/);
  // Kept as a square PNG, whatever came in.
  const ref = (await own())['spotify.exe'];
  const size = await page.evaluate(async (end) => { const s = JSON.parse(localStorage.getItem('winthemr.mock')!), key = Object.keys(s.assets).find((k) => k.endsWith(end))!; const i = new Image(); i.src = s.assets[key]; await i.decode(); return [i.naturalWidth, i.naturalHeight]; }, ref);
  expect(size[0]).toBe(size[1]); expect(size[0]).toBeLessThanOrEqual(256);
  await find.fill('');
  await page.getByRole('button', { name: 'Spotify: choose a picture' }).scrollIntoViewIfNeeded();
  await page.screenshot({ path: 'shots/scene/icons-apps.jpg', quality: 82 });
  await page.getByRole('button', { name: 'Spotify: undo my picture' }).click();
  await expect.poll(own).toEqual({});
  await find.fill('zzz');
  await expect(page.getByText('Nothing is called “zzz”.')).toBeVisible();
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

// Menus used to be placed before their contents arrived, and grew past the edge.
for (const size of [{ width: 1000, height: 640 }, { width: 1440, height: 900 }]) test(`every menu stays inside a window of ${size.width} × ${size.height}`, async ({ page, open }) => {
  test.setTimeout(150_000);
  await page.setViewportSize(size);
  await open();
  let seen = 0;
  const check = async (where: string) => {
    const buttons = page.locator('button[popovertarget]:visible:enabled'), count = await buttons.count();
    for (let i = 0; i < count; i++) {
      const button = buttons.nth(i);
      await button.scrollIntoViewIfNeeded();
      const name = `${where}: ${await button.getAttribute('aria-label')}`;
      await button.click();
      const menu = page.locator('.pop:popover-open').last();
      await expect(menu, name).toBeVisible();
      // Twice, as lists may still load.
      for (const wait of [250, 300]) {
        await page.waitForTimeout(wait);
        const box = (await menu.boundingBox())!;
        expect(box.x, `${name}, left`).toBeGreaterThanOrEqual(0); expect(box.y, `${name}, top`).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width, `${name}, right`).toBeLessThanOrEqual(size.width); expect(box.y + box.height, `${name}, bottom`).toBeLessThanOrEqual(size.height);
        expect(box.height, `${name}, height`).toBeGreaterThan(30);
      }
      await page.keyboard.press('Escape');
      await expect(page.locator('.pop:popover-open')).toHaveCount(0);
      seen++;
    }
  };
  await check('Home');
  await edit(page, some('busy'));
  const parts = page.getByRole('navigation', { name: 'Parts of the theme' }).getByRole('button');
  for (let i = 0, n = await parts.count(); i < n; i++) { await parts.nth(i).click(); await check((await parts.nth(i).innerText()).trim() || `part ${i}`); }
  expect(seen).toBeGreaterThan(12);
});

test('a new version is offered, fetched and installed from one button', async ({ page, open }) => {
  await open();
  const bar = page.getByRole('banner');
  await expect(bar.getByRole('button', { name: 'Update' })).toHaveCount(0);
  await bar.getByRole('button', { name: /^Options/ }).click();
  await page.getByRole('button', { name: 'Check for updates now' }).click();
  await expect(page.getByText('is the newest version')).toBeVisible();
  await page.evaluate(() => localStorage.removeItem('wt.updateChecked'));
  await page.goto('/?now=2026-10-14T10:09:36&update');
  await bar.getByRole('button', { name: 'Update', exact: true }).click();
  await expect(bar.getByRole('button', { name: 'Installing…' })).toBeVisible();
  // The pretend PC keeps its old version, which must not pass for a success.
  await page.goto('/?now=2026-10-14T10:09:36');
  await expect(page.getByText('The update did not work')).toBeVisible();
});

test('Windows’ own icons means every icon', async ({ page, open }) => {
  await open();
  await edit(page);
  await panel(page, 'Icons');
  await page.getByRole('button', { name: /^Windows’ own/ }).click();
  await expect.poll(async () => { const icons = (await stored(page)).library[0].theme?.icons ?? (await stored(page)).library[0].icons; return [icons.pack ?? null, Object.keys(icons.system ?? {}).length]; }).toEqual([null, 0]);
});

test('windows get a feel, a layout and keys, and the play area follows', async ({ page, open }) => {
  await open({ calm: false });
  await edit(page);
  await panel(page, 'Motion');
  const yard = page.getByRole('region', { name: 'Play area' }), windows = yard.getByRole('img', { name: /pretend windows/ });
  await expect(windows).toHaveAccessibleName('3 pretend windows');
  await page.getByRole('button', { name: /^Pudding/ }).click();
  await expect(windows).toHaveAccessibleName('4 pretend windows');
  await expect(page.getByRole('button', { name: 'Jelly', exact: true })).toHaveAttribute('aria-pressed', 'true');
  await yard.getByRole('button', { name: 'Minimise' }).click();
  await expect(windows).toHaveAccessibleName('3 pretend windows');
  await yard.getByRole('button', { name: 'Bring back' }).click();
  await expect(windows).toHaveAccessibleName('4 pretend windows');
  await page.getByRole('radio', { name: 'Close', exact: true }).check({ force: true });
  await expect(windows).toHaveAccessibleName('3 pretend windows');
  await page.getByRole('button', { name: 'Burn', exact: true }).click();
  await page.getByRole('button', { name: 'Spiral', exact: true }).click();
  await page.getByRole('button', { name: 'Add window keys' }).click();
  await page.getByRole('button', { name: 'Apply', exact: true }).first().click();
  await expect.poll(async () => (await stored(page)).library?.[0]?.arrange?.layout).toBe('spiral');
  const [t] = (await stored(page)).library;
  expect([t.arrange.open.effect, t.arrange.close.effect, t.windows.corners]).toEqual(['jelly', 'burn', 'round']);
  expect(t.hotkeys.some((h: any) => h.action.command === 'nextLayout')).toBe(true);
});

test('every window effect draws', async ({ page, open }) => {
  await open({ calm: false });
  await edit(page);
  await panel(page, 'Motion');
  const tiles = page.locator('.tile');
  expect(await tiles.count()).toBeGreaterThan(12);
  // Halfway there is something to see in each of them.
  for (const [name, ink] of await tiles.evaluateAll((all) => all.map((b) => {
    const c = b.querySelector('canvas')!, d = c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data;
    let seen = 0; for (let i = 3; i < d.length; i += 4) if (d[i] > 20) seen++;
    return [b.textContent, seen / (d.length / 4)] as const;
  }))) expect(ink, `${name} halfway`).toBeGreaterThan(0.02);
});
