// Starts the real WinThemr.exe with the real engine and uses it like a person
// would. Needs a Windows desktop: node app.mjs <folder with the programs>
import { chromium } from '@playwright/test';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

// It minimises every window and restyles the desktop.
if (!process.env.CI) { console.error('This changes the whole desktop. Set CI=1 to run it on a PC you can spare.'); process.exit(2); }

const here = resolve(process.argv[2]), shots = resolve('shots');
const data = mkdtempSync(join(tmpdir(), 'winthemr-')), port = 9333;
mkdirSync(shots, { recursive: true });
const env = { ...process.env, WINTHEMR_DATA: data };
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const ps = (code) => execFileSync('powershell', ['-NoProfile', '-Command', code], { encoding: 'utf8', env }).trim();
const desktop = resolve('../../scripts/ci/desktop.ps1');
const shoot = (name) => ps(`. '${desktop}'; Save-Screenshot '${join(shots, name)}.png'`);
const running = (name) => Number(ps(`@(Get-Process '${name}' -ErrorAction SilentlyContinue).Count`));
const until = async (what, test, ms = 20_000) => { const end = Date.now() + ms; let last = ''; for (;;) { try { const v = await test(); if (v) return v; } catch (e) { last = e.message; } if (Date.now() > end) throw new Error(`Waited too long for: ${what}. ${last}`); await wait(150); } };
const ok = (what, good) => { if (!good) throw new Error(`Failed: ${what}`); console.log(`ok  ${what}`); };

// What Windows starts at sign-in, and Task Manager's switch for it.
const CURRENT = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion', entry = `"${join(here, 'winthemr-engine.exe')}"`;
const run = () => ps(`(Get-ItemProperty '${CURRENT}\\Run' -ErrorAction SilentlyContinue).WinThemr`);
const off = () => ps(`@((Get-ItemProperty '${CURRENT}\\Explorer\\StartupApproved\\Run' -ErrorAction SilentlyContinue).WinThemr)[0]`) === '3';

// Runners may start with Start open, and with a prompt that comes up late.
ps(`(New-Object -ComObject WScript.Shell).SendKeys('{ESC}'); Start-Sleep 3; . '${desktop}'; Clear-Desktop`);
const begin = Date.now();
const app = spawn(join(here, 'WinThemr.exe'), ['--test-port', String(port)], { env, stdio: 'inherit' });
let gone = false;
app.on('exit', () => (gone = true));
let browser;
try {
  browser = await until('the window', () => chromium.connectOverCDP(`http://127.0.0.1:${port}`, { timeout: 5000 }), 40_000);
  const page = await until('the page', () => browser.contexts()[0].pages().find((p) => p.url().startsWith('http://tauri.localhost')));
  const problems = [];
  page.on('pageerror', (e) => problems.push(e.message)); page.on('console', (m) => { if (m.type() === 'error') problems.push(`${m.text()} ${m.location().url}`); });
  await page.getByRole('button', { name: 'Skip' }).click();
  await page.locator('.hero h1').waitFor();
  console.log(`started in ${Date.now() - begin} ms, the page itself took ${Math.round(await page.evaluate(() => performance.getEntriesByType('paint')[0]?.startTime ?? 0))} ms to draw`);
  await wait(2500);
  shoot('real-1-gallery');

  // The built-in themes change; the one with most widgets has something to arrange.
  const folder = new URL('../../../../content/themes/', import.meta.url), looks = readdirSync(folder).filter((f) => f.endsWith('.json')).map((f) => JSON.parse(readFileSync(new URL(f, folder), 'utf8')));
  const THEME = looks.sort((a, b) => (b.widgets?.length ?? 0) - (a.widgets?.length ?? 0))[0].meta.name;
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name: THEME, exact: true }).click();
  await page.getByRole('button', { name: 'Make it mine' }).click();
  await page.getByLabel('Theme name').waitFor();
  const ID = readdirSync(join(data, 'library'))[0], theme = () => JSON.parse(readFileSync(join(data, 'library', ID, 'theme.json'), 'utf8'));
  ok('the copy is on disk and marked as made here', ID.startsWith('my-') && existsSync(join(data, 'library', ID, 'theme.json')) && existsSync(join(data, 'library', ID, 'mine')));
  await page.getByRole('radio', { name: 'Studio' }).check({ force: true });
  await page.getByRole('navigation').getByRole('button', { name: 'Dock' }).click();
  // Whichever theme comes first, it gets a dock.
  await page.getByRole('switch', { name: 'Show a dock' }).check({ force: true });
  await page.getByRole('slider', { name: 'Icon size' }).fill('80');
  await until('the change to be saved', () => theme().dock.iconSize === 80);
  await until('the engine to wake for the preview', () => running('winthemr-engine') > 0);
  ok('a preview remembers nothing', !existsSync(join(data, 'state.json')) || !JSON.parse(readFileSync(join(data, 'state.json'), 'utf8')).theme);
  await wait(4000);
  shoot('real-2-live-preview');
  await page.getByRole('navigation').getByRole('button', { name: 'Speed' }).click();
  await page.getByRole('img', { name: /^Processor/ }).waitFor();
  await wait(3000);
  shoot('real-3-speed');
  const free = ps('Add-Type -AssemblyName System.Windows.Forms; $a=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea; "$($a.X) $($a.Width)"').split(' ').map(Number), seen = await page.evaluate(() => [screenX, innerWidth]);
  console.log(`free ${free}, window ${seen}`);
  ok('the dock does not cover the window', seen[0] >= free[0] - 9 && seen[0] + seen[1] <= free[0] + free[1] + 9);

  await page.getByRole('navigation').getByRole('button', { name: 'Widgets' }).click();
  await page.getByRole('button', { name: 'Arrange on my desktop' }).click();
  await page.getByRole('button', { name: 'Done arranging' }).click();
  await page.getByRole('button', { name: 'Arrange on my desktop' }).waitFor();
  ok('widgets can be arranged on the desktop', true);

  // A living wallpaper: its pictures go into the theme, and it plays in the window.
  await page.getByRole('navigation').getByRole('button', { name: 'Scene' }).click();
  const other = page.getByRole('button', { name: 'Start from another' }), duck = page.getByRole('button', { name: /^A duck of your own/ });
  await other.or(duck).first().waitFor();
  if (await other.isVisible()) await other.click(); // The theme has a scene of its own.
  await duck.click();
  await until('the scene to be saved', () => theme().wallpapers.some((w) => w.source.type === 'scene' && w.source.actors.length === 1));
  ok('the pictures of a scene are inside the theme', readdirSync(join(data, 'library', ID, 'assets')).filter((f) => f.startsWith('pond-')).length === 2);
  await page.getByRole('button', { name: 'Play' }).click();
  await page.getByRole('button', { name: 'Stop' }).waitFor();
  await wait(4000);
  shoot('real-3b-scene-playing');
  await page.keyboard.press('Escape');
  await page.getByRole('navigation').getByRole('button', { name: 'Sounds' }).click();
  await wait(1000);
  shoot('real-3c-sounds');

  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  await until('the theme to be applied', () => JSON.parse(readFileSync(join(data, 'state.json'), 'utf8')).theme?.meta.id === ID, 60_000);
  await page.getByRole('status').getByText(/is on your desktop|On, except/).waitFor({ timeout: 60_000 });
  console.log(`said: ${await page.getByRole('status').innerText()}`);
  ok('a look starts with Windows by itself', run() === entry);
  await page.getByRole('button', { name: 'Minimise', exact: true }).click();
  await wait(1500);
  shoot('real-4-applied');

  // A second start brings the window back and hands over its file.
  const pack = join(data, 'shared.winthemr');
  ps(`$t='${join(data, 'pack')}'; New-Item -ItemType Directory $t | Out-Null; $j = Get-Content -Raw -Encoding UTF8 '${join(data, 'library', ID, 'theme.json')}'; [IO.File]::WriteAllText("$t\\theme.json", $j.Replace('${ID}','from-a-friend')); Copy-Item -Recurse '${join(data, 'library', ID, 'assets')}' $t; Compress-Archive "$t\\*" "$t.zip"; Move-Item "$t.zip" '${pack}'`);
  execFileSync(join(here, 'WinThemr.exe'), [pack], { env, timeout: 15_000 });
  await page.getByText('What it changes').waitFor();
  ok('looking at a shared theme adds nothing', readdirSync(join(data, 'library')).length === 1);
  await wait(1200);
  shoot('real-5-shared-file');
  await page.getByRole('button', { name: 'Add to library' }).click();
  await until('the shared theme to be added', () => existsSync(join(data, 'library/from-a-friend/theme.json')));
  ok('its pictures came along', readdirSync(join(data, 'library/from-a-friend/assets')).length >= 2);
  ok('a shared theme is not trusted', !existsSync(join(data, 'library/from-a-friend/mine')));

  await page.getByRole('banner').getByRole('button', { name: 'Back to normal' }).click();
  await until('everything to go back', () => !JSON.parse(readFileSync(join(data, 'state.json'), 'utf8')).theme, 60_000);
  await wait(1500);
  shoot('real-6-back-to-normal');
  const used = ps(`$all = Get-CimInstance Win32_Process; $ids = @(${app.pid}); do { $n = $ids.Count; $ids = @($ids + ($all | Where-Object { $_.ParentProcessId -in $ids -and $_.Name -like 'msedgewebview2*' }).ProcessId | Select-Object -Unique) } while ($ids.Count -gt $n); '{0:n0} MB in {1} processes' -f ((Get-Process -Id $ids | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB), $ids.Count`);
  console.log(`the open window uses ${used}`);

  // Options is a popover; its switch must match what Windows will do.
  await page.getByRole('banner').getByRole('button', { name: 'Options' }).click();
  const boot = page.getByRole('switch', { name: /Start WinThemr with Windows/ });
  await until('nothing to start with Windows without a look', async () => run() === '' && !(await boot.isChecked()));
  await boot.check();
  await until('the start entry', () => run() === entry && !off());
  await boot.uncheck();
  await until('the start entry to be off', off);
  await boot.check();
  await until('the start entry to be on again', () => !off());
  await page.keyboard.press('Escape');

  // Setup closes the window like this, maybe right after a change.
  const back = page.getByRole('button', { name: 'Back to the gallery' });
  if (await back.isVisible()) await back.click();
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name: `My ${THEME}` }).first().click();
  await page.locator('.hero').getByRole('button', { name: 'Make it mine' }).click();
  await page.getByLabel('Theme name').fill('Typed just before closing');
  const asked = Date.now();
  ps(`(Get-Process -Id ${app.pid}).CloseMainWindow() | Out-Null`);
  await until('the window to close', () => gone, 10_000);
  console.log(`closed in ${Date.now() - asked} ms`);
  ok('the last change was saved', readdirSync(join(data, 'library')).some((id) => readFileSync(join(data, 'library', id, 'theme.json'), 'utf8').includes('Typed just before closing')));
  ok('nothing of the studio is left running', running('WinThemr') === 0);
  ok(`the page had no errors ${problems.join('\n')}`, problems.length === 0);
} catch (e) {
  try { shoot('real-failed'); } catch { /* the first error matters more */ }
  console.error(e);
  process.exitCode = 1;
} finally {
  if (!gone) app.kill();
  try { execFileSync(join(here, 'winthemr-engine.exe'), ['quit'], { env, timeout: 10_000 }); } catch { /* it was not running */ }
  const log = join(data, 'logs');
  if (process.exitCode && existsSync(log)) for (const f of readdirSync(log)) console.log(`--- ${f}\n${readFileSync(join(log, f), 'utf8').slice(-4000)}`);
}
process.exit();
