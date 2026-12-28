// The studio's own icon set: 24 × 24, drawn with a 2px round stroke.
// Used by <Icon> and by the canvas painters (as stand-ins where Segoe Fluent
// Icons is not installed). A leading "!" marks a sub-path that is filled.
export const icons = {
  gallery: 'M4 5h9v14H4zM16 5h4v6h-4zM16 14h4v5h-4z',
  brush: 'M20 4 9.5 14.5M20 4l-6 9.5-3-3zM9.5 14.5c-1-1.6-4.2-1-4.8 1.3-.4 1.7-.7 2.7-2 3.7 3.4.8 7.3.3 7.6-2.5.1-1-.2-1.9-.8-2.5z',
  sliders: 'M5 4v7M5 15v5M12 4v3M12 11v9M19 4v9M19 17v3M3 13h4M10 9h4M17 15h4',
  code: 'M8.5 7 3.5 12l5 5M15.5 7l5 5-5 5M13.5 4.5l-3 15',
  image: 'M4 5h16v14H4zM4 16l4.5-4.5 4 4 2.5-2.5 5 4.5!M15.5 8.2a1.3 1.3 0 1 0 0 2.6 1.3 1.3 0 0 0 0-2.6z',
  widgets: 'M4 4h7v9H4zM15 4h5v5h-5zM15 13h5v7h-5zM4 17h7v3H4z',
  taskbar: 'M3 5h18v14H3zM3 15h18M9.5 17h.01M12 17h.01M14.5 17h.01',
  start: 'M4 4h6.5v6.5H4zM13.5 4H20v6.5h-6.5zM4 13.5h6.5V20H4zM16.75 13.5a3.25 3.25 0 1 0 0 6.5 3.25 3.25 0 0 0 0-6.5z',
  dock: 'M5 13h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2zM6.5 16.5h2M11 16.5h2M15.5 16.5h2M12 4v5M9.5 6.5 12 9l2.5-2.5',
  mouse: 'M5 3.5l13.5 8.2-6 1.5-3.2 5.5z',
  window: 'M4 5h16v14H4zM4 9.5h16!M7 6.5a.8.8 0 1 0 0 1.6.8.8 0 0 0 0-1.6z',
  keyboard: 'M3 7h18v11H3zM6.5 10.5h.01M10 10.5h.01M13.5 10.5h.01M17 10.5h.01M8 14.5h8',
  gauge: 'M4.5 17.5a9 9 0 1 1 15 0M12 13l4-4.5!M12 11.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3z',
  dice: 'M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z!M8.5 7.2a1.3 1.3 0 1 0 0 2.6 1.3 1.3 0 0 0 0-2.6z!M15.5 14.2a1.3 1.3 0 1 0 0 2.6 1.3 1.3 0 0 0 0-2.6z!M12 10.7a1.3 1.3 0 1 0 0 2.6 1.3 1.3 0 0 0 0-2.6z',
  lock: 'M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3',
  unlock: 'M6 11h12v9H6zM8.5 11V7.5a3.5 3.5 0 0 1 6.8-1.2',
  undo: 'M8.5 5 4 9.5 8.5 14M4 9.5h9.5a5.5 5.5 0 0 1 0 11H9',
  redo: 'M15.5 5 20 9.5 15.5 14M20 9.5h-9.5a5.5 5.5 0 0 0 0 11H15',
  back: 'M10.5 6 4.5 12l6 6M4.5 12H20',
  forward: 'M13.5 6l6 6-6 6M19.5 12H4',
  up: 'M6 14.5l6-6 6 6', down: 'M6 9.5l6 6 6-6', left: 'M14.5 6l-6 6 6 6', right: 'M9.5 6l6 6-6 6',
  plus: 'M12 5v14M5 12h14', minus: 'M5 12h14', close: 'M6 6l12 12M18 6 6 18', check: 'M5 12.5l4.5 4.5L19 7.5',
  search: 'M10.5 4.5a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM15 15l5 5',
  share: 'M12 15V4M8 7.5 12 3.5l4 4M5 12v8h14v-8', open: 'M12 4v11M8 11.5l4 4 4-4M5 16v4h14v-4',
  file: 'M6 3.5h8l4 4V20.5H6zM13.5 3.5V8H18', folder: 'M3.5 6h6l2 2.5h9V19h-17z',
  trash: 'M4.5 7h15M9 7V4.5h6V7M6.5 7l1 13h9l1-13M10.5 11v5M13.5 11v5',
  copy: 'M8.5 8.5H20V20H8.5zM15.5 8.5V4H4v11.5h4.5',
  eye: 'M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z',
  eyeOff: 'M4 4l16 16M9.5 5.8A9 9 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a16 16 0 0 1-2.8 3.5M6 7.7A16 16 0 0 0 2.5 12S6 18.5 12 18.5c1.3 0 2.5-.3 3.5-.7',
  sun: 'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4',
  moon: 'M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5z',
  text: 'M5 7V5h14v2M12 5v14M9.5 19h5', shape: 'M4 12h9v8H4zM15 4a5 5 0 1 0 0 10 5 5 0 0 0 0-10z',
  ring: 'M12 4a8 8 0 1 0 8 8', graph: 'M4 18l5-6 4 3 7-9M4 4v16h16', clock: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 8v4.5l3 2',
  bars: 'M5 14v5M9.5 8v11M14 11v8M18.5 5v14', calendar: 'M4 6h16v14H4zM4 10.5h16M8.5 3.5v4M15.5 3.5v4',
  note: 'M5 4h14v11l-5 5H5zM19 15h-5v5M8.5 8.5h7M8.5 12h4', rocket: 'M9 15l-2.5-2.5C8 7 12 3.5 19.5 4.5 20.5 12 17 16 11.5 17.5zM7 12.5l-3.5.5L7 8.5M11.5 17l-.5 3.5L15.5 17M14.5 8.5a1 1 0 1 0 .01 0M6 16.5c-1.5.5-2 2-2 3.5 1.5 0 3-.5 3.5-2',
  paw: '!M12 11.5c-3 0-5.5 3-5.5 5.5 0 1.8 1.3 2.5 2.7 2.5 1.1 0 1.7-.5 2.8-.5s1.7.5 2.8.5c1.4 0 2.7-.7 2.7-2.5 0-2.5-2.5-5.5-5.5-5.5z!M9 4.2a1.7 2.3 0 1 0 0 4.6 1.7 2.3 0 0 0 0-4.6z!M15 4.2a1.7 2.3 0 1 0 0 4.6 1.7 2.3 0 0 0 0-4.6z!M5 8.7a1.6 2.1 0 1 0 0 4.2 1.6 2.1 0 0 0 0-4.2z!M19 8.7a1.6 2.1 0 1 0 0 4.2 1.6 2.1 0 0 0 0-4.2z',
  front: 'M4 4h10v10H4zM17 10h3v10H10v-3', behind: 'M10 10h10v10H10zM7 14H4V4h10v3',
  alignLeft: 'M4 3.5v17M7.5 7h12M7.5 13h7v4h-7z', alignCenter: 'M12 3.5v17M5 6.5h14M8 12.5h8v4H8z', alignRight: 'M20 3.5v17M4.5 7h12M9.5 13h7v4h-7z',
  alignTop: 'M3.5 4h17M7 7.5v12M13 7.5v7h4v-7z', alignMiddle: 'M3.5 12h17M6.5 5v14M12.5 8v8h4V8z', alignBottom: 'M3.5 20h17M7 4.5v12M13 9.5v7h4v-7z',
  spread: 'M4 4v16M20 4v16M9 8h6v8H9z', magnet: 'M5 4h4v8a3 3 0 0 0 6 0V4h4v8a7 7 0 0 1-14 0zM5 8h4M15 8h4', guides: 'M8 3v18M3 8h18M12 12h8v8h-8z',
  monitor: 'M3 5h18v11H3zM9 20h6M12 16v4', palette: 'M12 3.5a8.5 8.5 0 1 0 0 17c1.5 0 2-1 1.5-2.2-.6-1.5.3-2.8 2-2.8h2c2 0 3-1.2 3-3.5 0-5-4-8.5-8.5-8.5z!M8 10a1.2 1.2 0 1 0 0 2.4A1.2 1.2 0 0 0 8 10z!M11.5 6.5a1.2 1.2 0 1 0 0 2.4 1.2 1.2 0 0 0 0-2.4z!M16 8.5a1.2 1.2 0 1 0 0 2.4 1.2 1.2 0 0 0 0-2.4z',
  play: '!M7 4.5l12 7.5-12 7.5z', pause: '!M6.5 5h4v14h-4z!M13.5 5h4v14h-4z', next: '!M5 5l9 7-9 7zM18 5v14', previous: '!M19 5l-9 7 9 7zM6 5v14',
  volume: 'M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11', mute: 'M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9.5l5 5M21 9.5l-5 5',
  wifi: 'M2.5 9a14 14 0 0 1 19 0M6 12.7a9 9 0 0 1 12 0M9.2 16.2a4.3 4.3 0 0 1 5.6 0!M12 18a1.3 1.3 0 1 0 0 2.6 1.3 1.3 0 0 0 0-2.6z',
  battery: 'M3 8h15v8H3zM21 10.5v3!M5 10h8v4H5z', cpu: 'M7 7h10v10H7zM10 10h4v4h-4zM9.5 3.5V7M14.5 3.5V7M9.5 17v3.5M14.5 17v3.5M3.5 9.5H7M3.5 14.5H7M17 9.5h3.5M17 14.5h3.5',
  memory: 'M3 7h18v9H3zM7 10v3M11 10v3M15 10v3M18.5 10v3M6 16v3M10 16v3M14 16v3M18 16v3', disk: 'M12 5c4.7 0 8 1.2 8 3s-3.3 3-8 3-8-1.2-8-3 3.3-3 8-3zM4 8v8c0 1.8 3.3 3 8 3s8-1.2 8-3V8M4 12c0 1.8 3.3 3 8 3s8-1.2 8-3',
  download: 'M12 4v12M7 11.5l5 5 5-5M5 20h14', upload: 'M12 16.5v-12M7 9l5-5 5 5M5 20h14',
  cloud: 'M7 18.5a4 4 0 0 1-.5-8 5.5 5.5 0 0 1 10.7-1 4.5 4.5 0 0 1-.7 9z', rain: 'M7 14.5a4 4 0 0 1-.5-8 5.5 5.5 0 0 1 10.7 0 4 4 0 0 1-.7 8M8.5 17.5l-1 3M12.5 17.5l-1 3M16.5 17.5l-1 3',
  music: 'M9 17.5V5.5l10-2v12M9 17.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM19 15.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z',
  home: 'M4 11l8-7 8 7v9h-5.5v-6h-5v6H4z', globe: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM4 12h16M12 4c-5 5-5 11 0 16 5-5 5-11 0-16z', mail: 'M3.5 6h17v12h-17zM3.5 7l8.5 6.5L20.5 7',
  power: 'M12 3.5v8M7 6.5a7.5 7.5 0 1 0 10 0', user: 'M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4.5 20c.5-4 3.5-5.5 7.5-5.5s7 1.5 7.5 5.5',
  settings: 'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 3l1.5 3 3.3-.8.8 3.3 3 1.5-1.7 2.9 1 3.2-3.1 1-1 3.2-3.3-.9L9.5 21l-1.8-2.8-3.3-.2.1-3.4L2 12l2.4-2.4-.3-3.4 3.4-.3L9 3z',
  terminal: 'M3.5 5h17v14h-17zM7 9.5l3 2.5-3 2.5M12.5 15h4', game: 'M7 8h10a4.5 4.5 0 0 1 4.5 5l-.5 3a2.3 2.3 0 0 1-4 1L15.5 15h-7L7 17a2.3 2.3 0 0 1-4-1l-.5-3A4.5 4.5 0 0 1 7 8zM8 10.5v3M6.5 12h3M15.5 11.5h.01M17.5 13h.01',
  camera: 'M4 7.5h3.5L9 5h6l1.5 2.5H20V19H4zM12 9.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z', heart: 'M12 20C5 15.5 3.5 12 3.5 9A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8.5 2c0 3-1.5 6.5-8.5 11z', star: 'M12 3.5l2.6 5.5 6 .8-4.4 4.2 1.1 6-5.3-3-5.3 3 1.1-6L3.4 9.8l6-.8z',
  bolt: 'M13 3 5 13.5h6L10 21l8.5-11h-6z', bell: 'M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 20.5h4', leaf: 'M5 19c0-9 5-14 15-14 0 10-5 15-13 13M5 19.5C7 15 10 12 14.5 10',
  help: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM9.5 10a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .8-1 1.7M12 16.5h.01', info: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 11v5M12 8h.01', warning: 'M12 4 2.5 20h19zM12 10v5M12 17.5h.01',
  shield: 'M12 3.5l7.5 2.5v6c0 4.5-3 7.3-7.5 9-4.5-1.7-7.5-4.5-7.5-9V6z', wand: 'M4 20 14.5 9.5M17 3.5v4M15 5.5h4M20 11v3M18.5 12.5h3M9 3.5v3M7.5 5h3',
  scene: 'M4 19h16M6.5 19V9.5L4 7M17.5 19V9.5L20 7M4 7h16M4 7l2-3h12l2 3', area: 'M5 8l8-3 6 5-2 8-9 1zM5 8h.01M13 5h.01M19 10h.01M17 18h.01M8 19h.01',
  route: 'M6 18.5c6 0 1.5-13 8-13 4 0 4 5 0 5M6 18.5h.01M18 15.5l2.5 2.5-2.5 2.5M12 18h8.5', run: 'M14.5 4.5h.01M9 9l4-1.5 2.5 3H19M13 7.5 10.5 13l4 2.5V20M10.5 13 8 17H4.5',
  ball: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM4.5 10c4.5 0 7 3 7 9.5M12.5 4c0 5 2.5 8 7.5 8.5', pages: 'M4 6h11v13H4zM8 6V3.5h12V16h-5', film: 'M4 5h16v14H4zM8 5v14M16 5v14M4 9.5h4M4 14.5h4M16 9.5h4M16 14.5h4',
  usb: 'M8 11V4h8v7M6 11h12v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4zM10.5 7.5h.01M13.5 7.5h.01', sparkle: 'M12 3.5l1.8 5.2 5.2 1.8-5.2 1.8L12 17.500l-1.800-5.200L5 10.500l5.200-1.800zM19 16v4M17 18h4', bubble: 'M4 5h16v11h-8l-4.500 4v-4H4z',
  resize: 'M4 4h7M4 4v7M4 4l7 7M20 20h-7M20 20v-7M20 20l-7-7', scissors: 'M7 5a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5zM7 14a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5zM9 9l11 8M9 15 20 7', layers: 'M12 4l9 4.500-9 4.500-9-4.500zM3.500 13l8.500 4.200L20.500 13',
  more: 'M5.5 12h.01M12 12h.01M18.5 12h.01', drag: 'M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01', rotate: 'M19.5 12a7.5 7.5 0 1 1-2.5-5.5L19.5 9M19.5 4v5h-5',
  pin: 'M9 3.5h6l-1 6.5 3.5 3.5h-11L10 10zM12 13.5v7', maximize: 'M5 5h14v14H5z', restore: 'M4.5 8.5h11v11h-11zM8.5 8.5v-4h11v11h-4', pen: 'M4 20l1-4.5L16.5 4 20 7.5 8.5 19zM14 6.5l3.5 3.5', fill: 'M11 3.5l8 8-7 7a2 2 0 0 1-2.8 0L4.5 13.8a2 2 0 0 1 0-2.8zM4.5 12.5H18M20.5 16c1 1.5 1.5 2.3 1.5 3a1.5 1.5 0 0 1-3 0c0-.7.5-1.5 1.5-3z', pipette: 'M14 6l4 4M12.5 7.5l4 4L8 20H4v-4zM15 5l1.5-1.5a2.1 2.1 0 0 1 4 1.5c0 .5-.2 1-.5 1.5L18.5 8',
  hand: 'M8 12V6a1.5 1.5 0 0 1 3 0v5V4.5a1.5 1.5 0 0 1 3 0V11V6a1.5 1.5 0 0 1 3 0v8c0 4-2 6.5-5.5 6.5-3 0-4.3-1.5-5.5-4L4.5 13a1.5 1.5 0 0 1 2.5-1.5z',
} as const;
export type IconName = keyof typeof icons;

export interface IconPart { d: string; filled: boolean }
export function iconParts(name: IconName): IconPart[] {
  const raw = icons[name];
  const out: IconPart[] = [];
  raw.split('!').forEach((d, i) => { if (d) out.push({ d, filled: i > 0 }); });
  return out;
}

const paths = new Map<IconName, { path: Path2D; filled: boolean }[]>();
/** Draws an icon on a canvas inside a square. */
export function paintIcon(ctx: CanvasRenderingContext2D, name: IconName, x: number, y: number, size: number, color: string, weight = 1.8) {
  let parts = paths.get(name);
  if (!parts) paths.set(name, (parts = iconParts(name).map((p) => ({ path: new Path2D(p.d), filled: p.filled }))));
  ctx.save();
  ctx.translate(x, y); ctx.scale(size / 24, size / 24);
  ctx.lineCap = 'round'; ctx.lineJoin = 'round'; ctx.lineWidth = weight; ctx.strokeStyle = color; ctx.fillStyle = color;
  for (const p of parts) if (p.filled) ctx.fill(p.path); else ctx.stroke(p.path);
  ctx.restore();
}
