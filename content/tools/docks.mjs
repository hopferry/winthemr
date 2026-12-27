// Ready-made docks, taskbars and Start menus: node content/tools/docks.mjs
// They use the standard palette names only, so they suit any theme.
import { apps, glass, save, solid } from './kit.mjs';

const EVERYDAY = 'files browser mail photos music notes calculator settings';
const hairline = { color: '#FFFFFF24', width: 1 };
const LIST = [
  ['shoreline', 'Shoreline', 'A glass dock with icons that swell under the pointer, and a full-screen launcher.', {
    dock: { enabled: true, items: apps(EVERYDAY), iconSize: 52, magnify: 1.6, spacing: 8, padding: 10, margin: 12, radius: 24, background: glass(), border: hairline, indicator: 'dot', replaceTaskbar: true },
    start: { mode: 'replacement', layout: 'launchpad', background: glass('$surface', 48), columns: 7, iconSize: 52, radius: 0, animation: 'zoom' } }],
  ['bookshelf', 'Bookshelf', 'A solid dock on the left edge. The taskbar steps aside.', {
    dock: { enabled: true, edge: 'left', items: apps(EVERYDAY), iconSize: 44, magnify: 1.2, spacing: 12, padding: 12, margin: 16, radius: 18, background: solid('$surface'), indicator: 'line', replaceTaskbar: true },
    start: { mode: 'replacement', layout: 'list', background: solid('$surface'), radius: 18, width: 400, height: 640, iconSize: 30, animation: 'slide' } }],
  ['whisper', 'Whisper', 'Hides until you reach for it. Search first, icons second.', {
    dock: { enabled: true, items: apps('files browser mail notes settings', '-light'), iconSize: 32, magnify: 1, spacing: 18, padding: 12, margin: 14, radius: 16, background: solid('#1B1C22F2'), autoHide: true, labels: false, indicator: 'none', replaceTaskbar: true },
    start: { mode: 'replacement', layout: 'spotlight', background: solid('$surface'), radius: 18, width: 620, height: 420, iconSize: 28, showUser: false, showPower: false, showRecent: false, animation: 'fade' } }],
  ['ceiling', 'Ceiling', 'A slim strip of icons along the top, taskbar kept below.', {
    dock: { enabled: true, edge: 'top', items: apps(EVERYDAY, '-light'), iconSize: 26, magnify: 1.3, spacing: 16, padding: 8, margin: 8, radius: 21, background: solid('#1B1C22E6'), indicator: 'none', labels: false },
    taskbar: { styled: true, mode: 'floating', background: solid('#1B1C22E6'), text: '#FFFFFF', radius: 16, margin: 10, height: 48, indicator: 'line' } }],
  ['islands', 'Islands', 'The real taskbar, split into floating pieces.', {
    taskbar: { styled: true, alignment: 'center', mode: 'islands', background: glass(), border: hairline, radius: 16, margin: 10, height: 50, itemSpacing: 2, indicator: 'dot', text: '$text' },
    start: { mode: 'styled', background: glass('$surface', 40), border: hairline, radius: 22, text: '$text' } }],
  ['floating', 'Floating Bar', 'One rounded bar with a little air around it.', {
    taskbar: { styled: true, alignment: 'center', mode: 'floating', background: glass(), border: hairline, radius: 24, margin: 12, height: 52, indicator: 'glow', text: '$text' },
    start: { mode: 'styled', background: glass('$surface', 40), radius: 26, text: '$text' } }],
  ['compass', 'Compass', 'Eight favourites in a ring around the middle of the screen.', {
    taskbar: { styled: true, alignment: 'center', mode: 'islands', background: solid('$surface'), radius: 25, margin: 12, height: 50, indicator: 'glow', text: '$text', showSearch: false, showTaskView: false },
    start: { mode: 'replacement', layout: 'radial', background: glass('$surface', 30), border: hairline, width: 560, height: 560, iconSize: 48, animation: 'zoom', pinned: apps(EVERYDAY) } }],
  ['mosaic', 'Mosaic', 'Big colourful tiles, small and wide.', {
    taskbar: { styled: true, alignment: 'left', mode: 'full', background: solid('$surface'), height: 48, indicator: 'line', text: '$text' },
    start: { mode: 'replacement', layout: 'tiles', background: solid('$surface'), radius: 12, width: 640, height: 660, columns: 5, animation: 'slide', pinned: apps(EVERYDAY) } }],
  ['ledger', 'Ledger', 'Left aligned, compact and quick to read.', {
    taskbar: { styled: true, alignment: 'left', mode: 'full', background: solid('$surface'), height: 40, iconSize: 20, indicator: 'line', text: '$text', showSearch: false, showWidgetsButton: false, showTaskView: false },
    start: { mode: 'replacement', layout: 'list', background: solid('$surface'), radius: 8, width: 420, height: 660, iconSize: 26, animation: 'none', showRecent: false } }],
  ['candy-tray', 'Candy Tray', 'Oversized icons in a very round tray.', {
    dock: { enabled: true, items: apps('files browser photos music video notes paint camera'), iconSize: 60, magnify: 1.35, spacing: 14, padding: 14, margin: 16, radius: 44, background: solid('$surface'), indicator: 'dot', replaceTaskbar: true },
    start: { mode: 'replacement', layout: 'grid', background: solid('$surface'), radius: 44, width: 620, height: 640, columns: 5, iconSize: 52, animation: 'zoom', pinned: apps(EVERYDAY) } }],
];
for (const [id, name, description, parts] of LIST) save('docks', id, { id, name, description, ...parts });
console.log(`${LIST.length} docks`);
