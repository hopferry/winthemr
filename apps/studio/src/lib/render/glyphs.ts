// Segoe Fluent Icons is only on Windows. Elsewhere (and in tests) the common
// glyphs are drawn with the studio's own icons instead.
import { paintIcon, type IconName } from '$lib/ui/icons';

/** Hex code, our stand-in, and a name for the picker. */
export const GLYPHS: [string, IconName, string][] = [
  ['E768', 'play', 'Play'], ['E769', 'pause', 'Pause'], ['E892', 'previous', 'Previous'], ['E893', 'next', 'Next'], ['E767', 'volume', 'Volume'], ['E74F', 'mute', 'Muted'], ['EC4F', 'music', 'Music'],
  ['E701', 'wifi', 'Wi-Fi'], ['E83F', 'battery', 'Battery'], ['E950', 'cpu', 'Chip'], ['EEA0', 'memory', 'Memory'], ['EDA2', 'disk', 'Drive'], ['E896', 'download', 'Download'], ['E898', 'upload', 'Upload'],
  ['E706', 'sun', 'Sun'], ['E708', 'moon', 'Moon'], ['E753', 'cloud', 'Cloud'], ['E787', 'calendar', 'Calendar'], ['E823', 'clock', 'Clock'], ['E917', 'clock', 'Alarm'],
  ['E80F', 'home', 'Home'], ['E774', 'globe', 'Web'], ['E715', 'mail', 'Mail'], ['E721', 'search', 'Search'], ['E713', 'settings', 'Settings'], ['E7E8', 'power', 'Power'], ['E77B', 'user', 'Person'],
  ['E72E', 'lock', 'Lock'], ['E785', 'unlock', 'Unlock'], ['E8B7', 'folder', 'Folder'], ['E8A5', 'file', 'File'], ['E756', 'terminal', 'Terminal'], ['E943', 'code', 'Code'], ['E7FC', 'game', 'Games'], ['E722', 'camera', 'Camera'], ['E8B9', 'image', 'Picture'],
  ['EB51', 'heart', 'Heart'], ['EB52', 'heart', 'Full heart'], ['E734', 'star', 'Star'], ['E735', 'star', 'Full star'], ['E945', 'bolt', 'Lightning'], ['EA8F', 'bell', 'Bell'], ['E8BE', 'leaf', 'Leaf'], ['E790', 'palette', 'Colours'],
  ['E70F', 'pen', 'Pen'], ['E74D', 'trash', 'Bin'], ['E710', 'plus', 'Plus'], ['E711', 'close', 'Close'], ['E73E', 'check', 'Tick'], ['E76B', 'left', 'Left'], ['E76C', 'right', 'Right'], ['E70E', 'up', 'Up'], ['E70D', 'down', 'Down'],
  ['E71D', 'widgets', 'All apps'], ['E7F4', 'monitor', 'Screen'], ['E765', 'keyboard', 'Keyboard'], ['E962', 'mouse', 'Mouse'], ['E718', 'pin', 'Pin'], ['E946', 'info', 'Info'], ['E7BA', 'warning', 'Warning'], ['E9D9', 'graph', 'Activity'], ['E9CA', 'gauge', 'Heat'], ['E7C1', 'rocket', 'Rocket'], ['E70B', 'note', 'Note'],
];
const map = new Map(GLYPHS.map(([hex, icon]) => [hex, icon]));

let installed: boolean | undefined;
function hasSegoe(): boolean {
  if (installed !== undefined) return installed;
  const ctx = document.createElement('canvas').getContext('2d')!;
  const width = (f: string) => { ctx.font = `40px ${f}`; return ctx.measureText('\uE774\uE713').width; };
  // A missing font falls through to whatever comes next, so widths match.
  installed = width('"Segoe Fluent Icons", monospace') !== width('monospace') || width('"Segoe Fluent Icons", serif') !== width('serif');
  return installed;
}

export function paintGlyph(ctx: CanvasRenderingContext2D, hex: string, x: number, y: number, size: number, color: string) {
  const code = hex.trim().toUpperCase();
  if (!/^[0-9A-F]{3,6}$/.test(code)) return;
  if (!hasSegoe()) { paintIcon(ctx, map.get(code) ?? 'star', x, y, size, color); return; }
  ctx.save();
  ctx.font = `${size}px "Segoe Fluent Icons", "Segoe MDL2 Assets"`;
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillStyle = color;
  ctx.fillText(String.fromCodePoint(parseInt(code, 16)), x + size / 2, y + size / 2);
  ctx.restore();
}
