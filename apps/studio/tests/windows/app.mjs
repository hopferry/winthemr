// Starts the real WinThemr.exe with the real engine and uses it like a person
// would. Needs a Windows desktop: node app.mjs <folder with the programs>
import { chromium } from '@playwright/test';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

// It minimises every window, restyles the desktop and opens a debugging port.
if (!process.env.CI) { console.error('This changes the whole desktop. Set CI=1 to run it on a PC you can spare.'); process.exit(2); }

const here = resolve(process.argv[2]), shots = resolve('shots');
const data = mkdtempSync(join(tmpdir(), 'winthemr-')), port = 9333;
mkdirSync(shots, { recursive: true });
const env = { ...process.env, WINTHEMR_DATA: data, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` };
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const ps = (code) => execFileSync('powershell', ['-NoProfile', '-Command', code], { encoding: 'utf8', env }).trim();
const desktop = resolve('../../scripts/ci/desktop.ps1');
const shoot = (name) => ps(`. '${desktop}'; Save-Screenshot '${join(shots, name)}.png'`);
const running = (name) => Number(ps(`@(Get-Process '${name}' -ErrorAction SilentlyContinue).Count`));
const until = async (what, test, ms = 20_000) => { const end = Date.now() + ms; let last = ''; for (;;) { try { const v = await test(); if (v) return v; } catch (e) { last = e.message; } if (Date.now() > end) throw new Error(`Waited too long for: ${what}. ${last}`); await wait(150); } };
const ok = (what, good) => { if (!good) throw new Error(`Failed: ${what}`); console.log(`ok  ${what}`); };

ps(`. '${desktop}'; Clear-Desktop`);
// Some WebView2 versions read only the registry, others only the environment.
const policy = 'HKCU:\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments';
ps(`New-Item -Force '${policy}' | Out-Null; Set-ItemProperty '${policy}' 'WinThemr.exe' '--remote-debugging-port=${port}'`);
const begin = Date.now();
const app = spawn(join(here, 'WinThemr.exe'), [], { env, stdio: 'inherit' });
let gone = false;
app.on('exit', () => (gone = true));
let browser;
try {
  browser = await until('the window', () => chromium.connectOverCDP(`http://127.0.0.1:${port}`, { timeout: 5000 }), 40_000);
  const page = await until('the page', () => browser.contexts()[0].pages().find((p) => p.url().startsWith('http://tauri.localhost')));
  const problems = [];
  page.on('pageerror', (e) => problems.push(e.message)); page.on('console', (m) => { if (m.type() === 'error') problems.push(m.text()); });
  await page.getByRole('button', { name: 'Skip' }).click();
  await page.locator('.hero h1').waitFor();
  console.log(`started in ${Date.now() - begin} ms`);
  await wait(2500);
  shoot('real-1-gallery');

  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name: 'Paper Hills', exact: true }).click();
  await page.getByRole('button', { name: 'Make it mine' }).click();
  await page.getByLabel('Theme name').waitFor();
  ok('the copy is on disk and marked as made here', existsSync(join(data, 'library/my-paper-hills/theme.json')) && existsSync(join(data, 'library/my-paper-hills/mine')));
  await page.getByRole('radio', { name: 'Studio' }).check({ force: true });
  await page.getByRole('navigation').getByRole('button', { name: 'Dock' }).click();
  await page.getByRole('slider', { name: 'Icon size' }).fill('80');
  await until('the change to be saved', () => JSON.parse(readFileSync(join(data, 'library/my-paper-hills/theme.json'), 'utf8')).dock.iconSize === 80);
  await until('the engine to wake for the preview', () => running('winthemr-engine') > 0);
  ok('a preview remembers nothing', !existsSync(join(data, 'state.json')) || !JSON.parse(readFileSync(join(data, 'state.json'), 'utf8')).theme);
  await wait(4000);
  shoot('real-2-live-preview');
  await page.getByRole('navigation').getByRole('button', { name: 'Speed' }).click();
  await page.getByText('processor', { exact: true }).waitFor();
  await wait(3000);
  shoot('real-3-speed');

  await page.getByRole('navigation').getByRole('button', { name: 'Widgets' }).click();
  await page.getByRole('button', { name: 'Arrange on my desktop' }).click();
  await page.getByRole('button', { name: 'Done arranging' }).click();
  await page.getByRole('button', { name: 'Arrange on my desktop' }).waitFor();
  ok('widgets can be arranged on the desktop', true);

  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  await until('the theme to be applied', () => JSON.parse(readFileSync(join(data, 'state.json'), 'utf8')).theme?.meta.id === 'my-paper-hills', 60_000);
  await page.getByRole('status').getByText(/is on your desktop|On, except/).waitFor({ timeout: 60_000 });
  console.log(`said: ${await page.getByRole('status').innerText()}`);
  await page.getByRole('button', { name: 'Minimise' }).click();
  await wait(1500);
  shoot('real-4-applied');

  // A second start brings the window back and hands over its file.
  const pack = join(data, 'shared.winthemr');
  ps(`$t='${join(data, 'pack')}'; New-Item -ItemType Directory $t | Out-Null; $j = Get-Content -Raw '${join(data, 'library/my-paper-hills/theme.json')}'; [IO.File]::WriteAllText("$t\\theme.json", $j.Replace('my-paper-hills','from-a-friend')); Compress-Archive "$t\\theme.json" "$t.zip"; Move-Item "$t.zip" '${pack}'`);
  execFileSync(join(here, 'WinThemr.exe'), [pack], { env, timeout: 15_000 });
  await page.getByText('What it changes').waitFor();
  ok('looking at a shared theme adds nothing', readdirSync(join(data, 'library')).length === 1);
  await wait(1200);
  shoot('real-5-shared-file');
  await page.getByRole('button', { name: 'Add to library' }).click();
  await until('the shared theme to be added', () => existsSync(join(data, 'library/from-a-friend/theme.json')));
  ok('a shared theme is not trusted', !existsSync(join(data, 'library/from-a-friend/mine')));

  await page.getByRole('banner').getByRole('button', { name: 'Back to normal' }).click();
  await until('everything to go back', () => !JSON.parse(readFileSync(join(data, 'state.json'), 'utf8')).theme, 60_000);
  await wait(1500);
  shoot('real-6-back-to-normal');
  const used = ps(`$all = Get-CimInstance Win32_Process; $ids = @(${app.pid}); do { $n = $ids.Count; $ids = @($ids + ($all | Where-Object { $_.ParentProcessId -in $ids -and $_.Name -like 'msedgewebview2*' }).ProcessId | Select-Object -Unique) } while ($ids.Count -gt $n); '{0:n0} MB in {1} processes' -f ((Get-Process -Id $ids | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB), $ids.Count`);
  console.log(`the open window uses ${used}`);

  // Options is a popover; its switch must match what Windows will do.
  const run = () => ps(`(Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' -ErrorAction SilentlyContinue).WinThemr`);
  await page.getByRole('banner').getByRole('button', { name: 'Options' }).click();
  const boot = page.getByRole('switch', { name: /Start WinThemr with Windows/ });
  ok('starting with Windows is off at first', !(await boot.isChecked()) && run() === '');
  await boot.check();
  await until('the start entry', () => run() === `"${join(here, 'winthemr-engine.exe')}"`);
  await boot.uncheck();
  await until('the start entry to go', () => run() === '');
  await page.keyboard.press('Escape');

  // Setup closes the window like this, maybe right after a change.
  const back = page.getByRole('button', { name: 'Back to the gallery' });
  if (await back.isVisible()) await back.click();
  await page.getByRole('region', { name: 'All themes' }).getByRole('button', { name: 'My Paper Hills' }).first().click();
  await page.getByRole('button', { name: /^(Edit|Make it mine)$/ }).click();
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
  if (!browser) console.log(ps(`Get-CimInstance Win32_Process -Filter "Name like 'msedgewebview2%'" | Select-Object -First 2 -ExpandProperty CommandLine; Get-NetTCPConnection -State Listen -LocalAddress 127.0.0.1 | Out-String; Get-ItemProperty 'HKLM:\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty pv`));
  process.exitCode = 1;
} finally {
  if (!gone) app.kill();
  ps(`Remove-ItemProperty '${policy}' 'WinThemr.exe' -ErrorAction SilentlyContinue`);
  try { execFileSync(join(here, 'winthemr-engine.exe'), ['quit'], { env, timeout: 10_000 }); } catch { /* it was not running */ }
  const log = join(data, 'logs');
  if (process.exitCode && existsSync(log)) for (const f of readdirSync(log)) console.log(`--- ${f}\n${readFileSync(join(log, f), 'utf8').slice(-4000)}`);
}
process.exit();
