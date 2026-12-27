// Runs headless Chrome to turn a page into a picture. Set CHROME to the program
// when it is not in a usual place. WebGL runs on the CPU through SwiftShader.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const CONTENT = fileURLToPath(new URL('../../', import.meta.url));
export const readJson = (path) => JSON.parse(readFileSync(join(CONTENT, path), 'utf8'));
export const readAll = (folder) => readdirSync(join(CONTENT, folder)).filter((f) => f.endsWith('.json')).sort()
  .map((f) => ({ id: basename(f, '.json'), ...readJson(`${folder}/${f}`) }));

const PLACES = ['/usr/bin/google-chrome', '/usr/bin/chromium', 'C:/Program Files/Google/Chrome/Application/chrome.exe'];
const chrome = process.env.CHROME ?? PLACES.find((p) => existsSync(p));

/** `html` may set `document.title` to an error, which is thrown here. */
export function shoot(html, png, width, height, scale = 1) {
  if (!chrome) throw new Error('Chrome was not found. Set CHROME.');
  const dir = mkdtempSync(join(tmpdir(), 'winthemr-shot-'));
  const page = join(dir, 'page.html');
  writeFileSync(page, html);
  const run = spawnSync(chrome, ['--headless', '--no-sandbox', '--hide-scrollbars', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
    '--disable-background-networking', '--allow-file-access-from-files', `--user-data-dir=${join(dir, 'profile')}`, `--force-device-scale-factor=${scale}`,
    '--enable-logging=stderr', '--virtual-time-budget=4000', `--window-size=${width},${height}`, `--screenshot=${png}`, pathToFileURL(page).href], { encoding: 'utf8', timeout: 180_000 });
  rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
  const errors = run.stderr?.split('\n').filter((l) => l.includes('CONSOLE') && !l.includes('GPU stall')) ?? [];
  if (errors.length) throw new Error(errors.slice(0, 12).join('\n'));
  if (!existsSync(png)) throw new Error(`Chrome made no picture: ${run.error ?? run.stderr}`);
}
