// Draws the launcher icons: node content/tools/icons.mjs
// Each icon comes as <id> (white on a coloured tile), <id>-light and <id>-dark
// (one colour, no tile). Plain shapes only, so Direct2D can draw them too.
import { writeFileSync } from 'node:fs';

const line = (d, w = 4) => `<path d="${d}" fill="none" stroke="#INK" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
const fill = (d, opacity = 1) => `<path d="${d}" fill="#INK"${opacity < 1 ? ` fill-opacity="${opacity}"` : ''}/>`;
const circle = (x, y, r) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#INK"/>`;
const ring = (x, y, r, w = 4) => `<circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="#INK" stroke-width="${w}"/>`;

const ICONS = {
  files: ['#FFC24B', '#F08A24', fill('M14 21C14 18.8 15.8 17 18 17H26.5L31.5 22H46C48.2 22 50 23.8 50 26V27H14Z', 0.65) + fill('M14 29H50V43C50 45.2 48.2 47 46 47H18C15.8 47 14 45.2 14 43Z')],
  browser: ['#4FB3FF', '#2563EB', ring(32, 32, 16) + line('M16 32H48M32 16C25 22 25 42 32 48C39 42 39 22 32 16')],
  mail: ['#5AA9FF', '#3451D1', fill('M14 22C14 19.8 15.8 18 18 18H46C48.2 18 50 19.8 50 22L32 35Z', 0.7) + fill('M14 27L32 40L50 27V42C50 44.2 48.2 46 46 46H18C15.8 46 14 44.2 14 42Z')],
  calendar: ['#FF7A70', '#D93A4C', line('M17 20H47V46H17ZM23 15V21M41 15V21M17 28H47') + circle(26, 36, 2.6) + circle(38, 36, 2.6)],
  notes: ['#FFE07A', '#F2A93B', line('M19 16H45V38L36 47H19ZM26 25H38M26 33H33') + fill('M45 38H36V47Z')],
  photos: ['#7BE0C3', '#1B9C8A', line('M15 19H49V45H15Z') + circle(39, 27, 3.4) + fill('M18 42L27 29L34 38L38 33.5L46 42Z')],
  music: ['#FF8AB8', '#C6348C', line('M27 43V21L45 17V39') + circle(22, 43, 5) + circle(40, 39, 5)],
  video: ['#B48CFF', '#6A3BE0', line('M14 21H38V43H14Z') + fill('M41 29L50 23V41L41 35Z')],
  terminal: ['#4A5568', '#1A202C', line('M19 23L28 32L19 41M32 42H45')],
  settings: ['#A9B4C6', '#5B677D', line('M16 23H34M43 23H48M16 41H21M30 41H48') + ring(38.5, 23, 4.5) + ring(25.5, 41, 4.5)],
  calculator: ['#8796AF', '#3E4C63', line('M20 15H44V49H20ZM26 23H38') + [27, 32, 37].map((x) => circle(x, 32, 2) + circle(x, 41, 2)).join('')],
  clock: ['#FFFFFF', '#CBD5E8', ring(32, 32, 17) + line('M32 21V32L39 37')],
  weather: ['#7CC8FF', '#3B82F6', circle(24, 25, 7) + fill('M23 46C18.6 46 15 42.6 15 38.5C15 34.6 18.2 31.3 22.3 31C24 26.9 28 24 32.7 24C38.7 24 43.6 28.6 44 34.4C47.4 34.8 50 37.3 50 40.2C50 43.4 47.2 46 43.8 46Z')],
  games: ['#74E39A', '#1E9E63', line('M22 23H42C47 23 50 30 50 38C50 45 44 46 40 39H24C20 46 14 45 14 38C14 30 17 23 22 23Z') + line('M24 27.5V34.5M20.5 31H27.5', 3) + circle(39, 29, 2.2) + circle(43, 33, 2.2)],
  chat: ['#6EE7B7', '#0E9F8E', fill('M20 17H44C47.3 17 50 19.7 50 23V36C50 39.3 47.3 42 44 42H31L21 50V42H20C16.7 42 14 39.3 14 36V23C14 19.7 16.7 17 20 17Z')],
  downloads: ['#7DD3FC', '#0C7FC2', line('M32 15V36M23 28L32 37L41 28M16 40V47H48V40')],
  documents: ['#C7D2FE', '#6473E8', line('M20 14H37L45 22V50H20ZM37 14V22H45M27 31H38M27 39H38')],
  paint: ['#FDBA74', '#E4572E', fill('M32 15C41 15 49 21.6 49 30C49 36 44 38 40 37C36.5 36.2 34.5 38.6 36 42C37.4 45.4 36 49 32 49C22.6 49 15 41.4 15 32C15 22.6 22.6 15 32 15ZM24 33A3.2 3.2 0 1 0 24 26.6A3.2 3.2 0 1 0 24 33ZM34 26A3.2 3.2 0 1 0 34 19.6A3.2 3.2 0 1 0 34 26Z')],
  camera: ['#94A3B8', '#334155', line('M14 23H22L25 18H39L42 23H50V46H14Z') + ring(32, 34, 7)],
  store: ['#67E8F9', '#0891B2', fill('M17 24H47L49 48H15Z', 0.95) + line('M24 24C24 12 40 12 40 24')],
  map: ['#A7F3A0', '#2F9E44', fill('M32 14C40 14 46 20 46 28C46 38 32 50 32 50C32 50 18 38 18 28C18 20 24 14 32 14ZM32 34A6 6 0 1 0 32 22A6 6 0 1 0 32 34Z')],
  search: ['#C4B5FD', '#7C3AED', ring(29, 29, 11.5) + line('M38 38L47 47', 5)],
  trash: ['#CBD5E1', '#64748B', line('M16 21H48M26 21V16H38V21M20 21L23 49H41L44 21M29 28V42M35 28V42')],
  book: ['#D6A77A', '#8A4B2A', line('M32 21C27 17 21 16 15 17V44C21 43 27 44 32 48C37 44 43 43 49 44V17C43 16 37 17 32 21ZM32 21V48')],
};

const DARK = '#1C2030';
const save = (name, body) => writeFileSync(new URL(`../icons/${name}.svg`, import.meta.url), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">${body}</svg>\n`);
for (const [id, [top, bottom, art]] of Object.entries(ICONS)) {
  const light = art.replaceAll('#INK', '#FFFFFF'), dark = art.replaceAll('#INK', DARK);
  const pale = id === 'clock' || id === 'notes';
  save(id, `<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${top}"/><stop offset="1" stop-color="${bottom}"/></linearGradient></defs><rect x="4" y="4" width="56" height="56" rx="14" fill="url(#g)"/>${pale ? dark : light}`);
  // Without a tile the drawing may use the whole square.
  const bare = (ink) => `<g transform="translate(-9.6 -9.6) scale(1.3)">${ink}</g>`;
  save(`${id}-light`, bare(light));
  save(`${id}-dark`, bare(dark));
}
