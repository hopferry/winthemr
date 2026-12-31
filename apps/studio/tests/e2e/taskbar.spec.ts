// The taskbar panel: icons that grow under the pointer, and the wheel for the volume.
import { mkdirSync } from 'node:fs';
import { edit, expect, panel, stored, test } from './studio';

test('icons grow in the preview, the wheel can be switched, and a hidden bar offers neither', async ({ page, open }) => {
  await open();
  await edit(page, 'Northern Lights');
  await panel(page, 'Taskbar');
  const bar = async () => ((await stored(page)).library[0] as { taskbar: { magnify: number; wheel: string; styled: boolean } }).taskbar;
  const grow = page.getByRole('slider', { name: 'Grow under the pointer' });
  await grow.focus();
  for (let i = 0; i < 9; i++) await page.keyboard.press('ArrowRight');
  await expect.poll(async () => (await bar()).magnify).toBeCloseTo(1.45, 2);
  await page.getByRole('switch', { name: 'Turn the wheel for volume' }).check();
  await expect.poll(async () => (await bar()).wheel).toBe('volume');
  expect((await bar()).styled).toBe(false);

  const desk = page.getByLabel('Your desktop'), at = (await desk.boundingBox())!, near = { x: at.x + at.width * 0.42, y: at.y + at.height * 0.9, width: at.width * 0.16, height: at.height * 0.1 };
  await page.mouse.move(at.x + at.width / 2, at.y + at.height / 3);
  await page.waitForTimeout(700);
  const small = await page.screenshot({ clip: near });
  await page.mouse.move(at.x + at.width / 2, at.y + at.height * 0.978);
  await page.waitForTimeout(700);
  const large = await page.screenshot({ clip: near });
  expect(large.equals(small)).toBe(false);
  if (process.env.SHOTS) { mkdirSync('shots/taskbar', { recursive: true }); await page.screenshot({ path: 'shots/taskbar/panel.png' }); await page.screenshot({ path: 'shots/taskbar/near.png', clip: near }); }

  await page.getByRole('switch', { name: 'Give it a new look' }).check();
  await page.getByRole('combobox', { name: 'Style' }).selectOption('hidden');
  await expect(grow).toHaveCount(0);
});
