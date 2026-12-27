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

function run(html, width, height, scale, args) {
  if (!chrome) throw new Error('Chrome was not found. Set CHROME.');
  const dir = mkdtempSync(join(tmpdir(), 'winthemr-shot-'));
  const page = join(dir, 'page.html');
  writeFileSync(page, html);
  const result = spawnSync(chrome, ['--headless', '--no-sandbox', '--hide-scrollbars', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
    '--disable-background-networking', '--allow-file-access-from-files', `--user-data-dir=${join(dir, 'profile')}`, `--force-device-scale-factor=${scale}`,
    '--enable-logging=stderr', '--virtual-time-budget=8000', `--window-size=${width},${height}`, ...args, pathToFileURL(page).href], { encoding: 'utf8', timeout: 180_000, maxBuffer: 2 ** 28 });
  rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
  const errors = result.stderr?.split('\n').filter((l) => l.includes('CONSOLE') && !l.includes('GPU stall')) ?? [];
  if (errors.length) throw new Error(errors.slice(0, 12).join('\n'));
  if (result.error) throw result.error;
  return result.stdout;
}

/** Saves a page as a PNG. Anything the page logs counts as an error. */
export function shoot(html, png, width, height, scale = 1) {
  run(html, width, height, scale, [`--screenshot=${png}`]);
  if (!existsSync(png)) throw new Error('Chrome made no picture');
}

/** Runs `script`, an async function body, and returns what it returns. */
export function evaluate(script) {
  const dom = run(`<!doctype html><meta charset="utf-8"><body><pre id="out"></pre><script>(async()=>{out.textContent=btoa(unescape(encodeURIComponent(JSON.stringify(await(async()=>{${script}})()))))})()</script>`, 800, 600, 1, ['--dump-dom']);
  const found = /<pre id="out">([A-Za-z0-9+/=]+)<\/pre>/.exec(dom);
  if (!found) throw new Error('The page did not finish');
  return JSON.parse(Buffer.from(found[1], 'base64').toString('utf8'));
}
