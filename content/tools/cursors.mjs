// Draws the built-in cursor sets and writes content/cursors/*.json.
// Run: node content/tools/cursors.mjs   (format: content/cursors/README.md)
import { writeFileSync } from 'node:fs';

const OUT = new URL('../cursors/', import.meta.url);
const round = (n) => Math.round(n * 100) / 100;
const point = (cx, cy, r, degrees) => {
  const a = ((degrees - 90) * Math.PI) / 180;
  return [round(cx + r * Math.cos(a)), round(cy + r * Math.sin(a))];
};
const poly = (points) => `M${points.map((p) => p.join(' ')).join('L')}Z`;

// ---- small drawing helpers -------------------------------------------------
const body = (d, width = 2, extra = {}) => ({ d, fill: 'fill', stroke: 'outline', width, ...extra });
const solid = (d, fill = 'fill', extra = {}) => ({ d, fill, ...extra });
/** A line with a border: the border first, then the line on top. */
const line = (d, width = 2, border = 2.4, ink = 'fill') => [
  { d, stroke: 'outline', width: round(width + border) }, { d, stroke: ink, width }];
const dot = (x, y, r, fill = 'fill', extra = {}) => ({ circle: [x, y, r], fill, ...extra });
const outlined = (x, y, r, fill = 'fill', width = 2, extra = {}) => ({ circle: [x, y, r], fill, stroke: 'outline', width, ...extra });
/** Moves and shrinks shapes; path data must be absolute with x y pairs only. */
const place = (shapes, x, y, k) => shapes.map((s) => {
  const move = (px, py) => [round(px * k + x), round(py * k + y)];
  const out = { ...s, width: s.width && round(s.width * Math.max(k, 0.7)) };
  if (s.d) {
    if (/[HVhvmlcsqtz]/.test(s.d)) throw new Error(`place() needs plain absolute paths: ${s.d}`);
    let i = 0;
    out.d = s.d.replace(/-?\d*\.?\d+/g, (n) => String(round(+n * k + (i++ % 2 ? y : x))));
  }
  if (s.circle) out.circle = [...move(s.circle[0], s.circle[1]), round(s.circle[2] * k)];
  out.origin = s.origin ? move(...s.origin) : move(16, 16);
  if (s.circle && !s.origin) delete out.origin;
  return out;
});

const star = (cx, cy, outer, inner, points = 5, turn = 0) =>
  poly(Array.from({ length: points * 2 }, (_, i) => point(cx, cy, i % 2 ? inner : outer, turn + (i * 180) / points)));
/** A soft four-pointed sparkle. */
const sparkle = (x, y, r) => `M${x} ${y - r}Q${x} ${y} ${x + r} ${y}Q${x} ${y} ${x} ${y + r}Q${x} ${y} ${x - r} ${y}Q${x} ${y} ${x} ${y - r}Z`;
const heart = (x, y, s) => `M${x} ${round(y + s)}C${round(x - s * 1.7)} ${round(y - s * 0.1)} ${round(x - s * 0.9)} ${round(y - s * 1.3)} ${x} ${round(y - s * 0.4)}C${round(x + s * 0.9)} ${round(y - s * 1.3)} ${round(x + s * 1.7)} ${round(y - s * 0.1)} ${x} ${round(y + s)}Z`;

// ---- parts that most sets share, tuned by a style ---------------------------
const resizeArrow = (style) => {
  const { w = 2.4, head = 5, reach = 12, border = 2.4, filled = false } = style;
  const [top, bottom] = [16 - reach, 16 + reach];
  if (filled) return [body(`M16 ${top}L${16 + head} ${top + head + 1}L${16 + w / 2} ${top + head + 1}L${16 + w / 2} ${bottom - head - 1}L${16 + head} ${bottom - head - 1}L16 ${bottom}L${16 - head} ${bottom - head - 1}L${16 - w / 2} ${bottom - head - 1}L${16 - w / 2} ${top + head + 1}L${16 - head} ${top + head + 1}Z`, border)];
  return line(`M16 ${top}L16 ${bottom}M${16 - head} ${top + head}L16 ${top}L${16 + head} ${top + head}M${16 - head} ${bottom - head}L16 ${bottom}L${16 + head} ${bottom - head}`, w, border);
};
const moveArrows = ({ w = 2.2, head = 3.6, reach = 12.5, border = 2.4 }) => {
  const arms = [0, 90, 180, 270].map((a) => {
    const tip = point(16, 16, reach, a), at = (r, side) => {
      const [x, y] = point(16, 16, r, a), [dx, dy] = point(0, 0, side, a + 90);
      return [round(x + dx), round(y + dy)];
    };
    return `M16 16L${tip.join(' ')}M${at(reach - head, -head).join(' ')}L${tip.join(' ')}L${at(reach - head, head).join(' ')}`;
  });
  return line(arms.join(''), w, border);
};
const forbidden = ({ w = 3, border = 2.4, stop = 'accent' }) => [
  { circle: [16, 16, 10.5], stroke: 'outline', width: w + border }, { d: 'M8.6 8.6L23.4 23.4', stroke: 'outline', width: w + border },
  { circle: [16, 16, 10.5], stroke: stop, width: w }, { d: 'M8.6 8.6L23.4 23.4', stroke: stop, width: w }];
const textBar = ({ w = 2, border = 2.4, serif = 3 }) =>
  line(`M16 5L16 27M${16 - serif} 5L${16 + serif} 5M${16 - serif} 27L${16 + serif} 27`, round(w * 0.85), border);
const crossHair = ({ w = 1.8, border = 2.2, gap = 0 }) =>
  line(gap ? `M16 4L16 ${16 - gap}M16 ${16 + gap}L16 28M4 16L${16 - gap} 16M${16 + gap} 16L28 16` : 'M16 4L16 28M4 16L28 16', w, border);
const spinner = ({ w = 3.4, border = 2.2 }) => [
  { circle: [16, 16, 10], stroke: 'outline', width: w + border }, { circle: [16, 16, 10], stroke: 'fill', width: w },
  { d: 'M16 6C21.5 6 26 10.5 26 16', stroke: 'accent', width: w, origin: [16, 16], animate: { spin: 360 } }];
const hand = ({ width = 2 }) => [
  body('M12.2 16.5L12.2 5.8C12.2 2.9 16.4 2.9 16.4 5.8L16.4 12.6L22.8 13.8C25.2 14.3 26.4 15.8 26.1 18.2L25.2 24.2C24.8 27.2 23 29 20 29L16 29C13.6 29 12 28 10.7 26.1L6 19.4C4.5 17.2 7.4 14.8 9.3 16.6L12.2 19.4Z', width),
  { d: 'M16.6 16.2L16.6 19.4M20.8 16.8L20.8 19.8', stroke: 'outline', width: 1.3, opacity: 0.55 }];
const questionMark = (x, y, k) => place([
  dot(0, 0, 8, 'accent', { stroke: 'outline', width: 2 }),
  { d: 'M-2.6 -2.2C-2.4 -5.4 3 -5.2 2.8 -1.9C2.6 0 0 0 0 2', stroke: 'fill', width: 1.9 }, dot(0, 4.9, 1.2)], x, y, k);
const pen = ({ width = 2 }) => [
  body('M4 4L13 8L27 22C28.6 23.6 28.6 25 27.4 26.4L26.4 27.4C25 28.6 23.6 28.6 22 27L8 13Z', width),
  { d: 'M4 4L8 13L13 8Z', fill: 'accent', stroke: 'outline', width: width * 0.8 }];
const upArrow = ({ width = 2 }) => [body('M16 3.5L25.5 14C26.6 15.4 25.8 17 24.2 17L20 17L20 26C20 29.4 12 29.4 12 26L12 17L7.8 17C6.2 17 5.4 15.4 6.5 14Z', width)];

/** Fills in every role; a set only says what it does differently. */
function makeSet(info, style, arrow, hotspot, own = {}) {
  const { badge = [23, 22.5, 0.62] } = style;
  const still = (shapes, spot = [16, 16], extra = {}) => ({ hotspot: spot, shapes: shapes.flat(), ...extra });
  const turned = (rotate) => still(own.resize ?? resizeArrow(style), [16, 16], { rotate });
  const wait = own.wait ?? { frames: 24, ms: 33, shapes: spinner(style) };
  const small = style.arrowScale ?? 0.8;
  const spot = hotspot.map((n) => round(n * small + 0.4));
  const roles = {
    Arrow: still(arrow, hotspot),
    Hand: own.hand ?? still(hand(style), [14.3, 4]),
    IBeam: still(own.text ?? textBar(style)),
    Wait: still(wait.shapes, [16, 16], { frames: wait.frames, ms: wait.ms }),
    AppStarting: still([place(arrow, 0.4, 0.4, small), place(wait.badge ?? wait.shapes, badge[0] - 16 * badge[2] * 0.8, badge[1] - 16 * badge[2] * 0.8, badge[2] * 0.8)], spot, { frames: wait.frames, ms: wait.ms }),
    Cross: still(own.cross ?? crossHair(style)),
    SizeNS: turned(0), SizeWE: turned(90), SizeNWSE: turned(-45), SizeNESW: turned(45),
    SizeAll: still(own.move ?? moveArrows(style.filled ? { ...style, head: 3.8, w: 2.2 } : style)),
    No: still(own.no ?? forbidden(style)),
    Help: still([place(arrow, 0.4, 0.4, small), questionMark(badge[0], badge[1], 0.8)], spot),
    UpArrow: own.up ?? still(upArrow(style), [16, 3.5]),
    NWPen: own.pen ?? still(pen(style), [4, 4]),
  };
  const clean = (s) => Object.fromEntries(Object.entries(s).filter(([, v]) => v !== undefined));
  for (const role of Object.values(roles)) role.shapes = role.shapes.map(clean);
  const text = JSON.stringify({ ...info, roles }, null, 1)
    .replace(/\[\s+([^[\]{}]*?)\s+\]/g, (_, inner) => `[${inner.replace(/\s+/g, ' ')}]`) // short arrays on one line
    .replace(/\{\s+([^{}]*?)\s+\}/g, (_, inner) => `{ ${inner.replace(/\n\s+/g, ' ')} }`);
  writeFileSync(new URL(`${info.id}.json`, OUT), `${text}\n`);
}

// ---- the sets -----------------------------------------------------------------

// Nimbus: a soft teardrop, the friendly default.
const nimbus = 'M6.4 3.7L25.2 13C27.2 14 27 16.4 24.9 17L17.2 19.2L13.6 26.6C12.7 28.5 10.2 28.2 9.7 26.2L3.9 6.2C3.4 4.3 4.8 2.9 6.4 3.7Z';
makeSet({ id: 'nimbus', name: 'Nimbus', description: 'Soft and round. A calm everyday pointer.', fill: '#FFFFFF', outline: '#1B1D2E', accent: '#7C5CFF' },
  {}, [body(nimbus)], [4.6, 3.8]);

// Facet: folded planes, light and shadow.
makeSet({ id: 'facet', name: 'Facet', description: 'Crisp edges with one shaded side, like cut stone.', fill: '#F8FAFC', outline: '#0F172A', accent: '#F97316' },
  { filled: true, head: 5.5, w: 3, border: 1.6, width: 1.6 },
  [body('M4 3L27 13L16.5 16.5L13 28Z', 1.8), solid('M4 3L16.5 16.5L13 28Z', 'outline', { opacity: 0.28 }), { d: 'M4 3L16.5 16.5', stroke: 'outline', width: 1.2 }], [4, 3],
  { up: { hotspot: [16, 3], shapes: [body('M16 3L27 17L20 17L20 28L12 28L12 17L5 17Z', 1.6), solid('M16 3L16 28L12 28L12 17L5 17Z', 'outline', { opacity: 0.28 })] },
    wait: { frames: 24, ms: 40, shapes: [
      { ...body(poly([0, 60, 120, 180, 240, 300].map((a) => point(16, 16, 11, a))), 1.8), animate: { spin: 60 } },
      { d: `M16 16L${point(16, 16, 11, 0).join(' ')}L${point(16, 16, 11, 60).join(' ')}ZM16 16L${point(16, 16, 11, 120).join(' ')}L${point(16, 16, 11, 180).join(' ')}ZM16 16L${point(16, 16, 11, 240).join(' ')}L${point(16, 16, 11, 300).join(' ')}Z`, fill: 'accent', animate: { spin: 60, opacity: 0.45 } }] } });

// Pixel: hand-placed blocks.
const pixels = (rows, size, x0, y0) => {
  const at = (r, c) => rows[r]?.[c] ?? ' ';
  const blocks = (inks) => {
    let d = '';
    rows.forEach((row, r) => {
      for (let c = 0; c < row.length; c++) {
        if (!inks.includes(at(r, c))) continue;
        let end = c;
        while (inks.includes(at(r, end + 1))) end++;
        const [l, t, rr, b] = [x0 + c * size, y0 + r * size, x0 + (end + 1) * size, y0 + (r + 1) * size].map(round);
        d += `M${l} ${t}L${rr} ${t}L${rr} ${b}L${l} ${b}Z`;
        c = end;
      }
    });
    return d;
  };
  return [['#', 'outline'], ['o', 'fill'], ['a', 'accent']].map(([ink, fill]) => ({ d: blocks(ink), fill })).filter((s) => s.d);
};
const pixelArrow = pixels(['##', '#o#', '#oo#', '#ooo#', '#oooo#', '#ooooo#', '#oooooo#', '#ooooooo#', '#oooo####', '#oo#oo#', '#o##oo#', '##  #oo#', '    #oo#', '     ##'], 2, 4, 2);
const pixelHand = pixels(['    ##', '   #oo#', '   #oo#', '   #oo#', '   #oo###', '   #oo#oo###', '## #oo#oo#oo#', '#oo#oooooooo#', '#ooooooooooo#', ' #oooooooooo#', '  #ooooooooo#', '  #oooooooo#', '   #ooooooo#', '   #########'], 2, 3, 2);
const pixelSize = pixels(['     ##', '    #oo#', '   #oooo#', '  #oooooo#', '  ###oo###', '    #oo#', '    #oo#', '    #oo#', '  ###oo###', '  #oooooo#', '   #oooo#', '    #oo#', '     ##'], 2, 4, 3);
const pixelGlass = pixels(['##########', '#oooooooo#', ' #oooooo# ', ' #aaaaaa# ', '  #aaaa#  ', '   #aa#   ', '   #oo#   ', '  #ooao#  ', ' #ooaaoo# ', ' #oaaaao# ', '#aaaaaaaa#', '##########'], 2, 6, 4);
makeSet({ id: 'pixel', name: 'Pixel', description: 'Chunky blocks from the arcade days.', fill: '#FFFFFF', outline: '#141414', accent: '#FF4D6D' },
  { badge: [23.5, 22.5, 0.6] }, pixelArrow, [5, 3],
  { hand: { hotspot: [11, 3], shapes: pixelHand }, resize: pixelSize,
    text: pixels(['### ###', '#oo#oo#', '###o###', '  #o#', '  #o#', '  #o#', '  #o#', '  #o#', '  #o#', '  #o#', '###o###', '#oo#oo#', '### ###'], 2, 9, 3),
    cross: pixels(['     ###', '     #o#', '     #o#', '     #o#', '     #o#', '######o######', '#ooooooooooo#', '######o######', '     #o#', '     #o#', '     #o#', '     #o#', '     ###'], 2, 3, 3),
    move: pixels(['      #', '     #o#', '    #ooo#', '    ##o##', '  ## #o# ##', ' #o###o###o#', '#ooooooooooo#', ' #o###o###o#', '  ## #o# ##', '    ##o##', '    #ooo#', '     #o#', '      #'], 2, 3, 3),
    no: pixels(['   #######', '  #aaaaaaa#', ' #aa#####aa#', '#aaaa#   #aa#', '#aa#aa#  #aa#', '#aa##aa# #aa#', '#aa# #aa##aa#', '#aa#  #aa#aa#', '#aa#   #aaaa#', ' #aa#####aa#', '  #aaaaaaa#', '   #######'], 2, 3, 4),
    wait: { frames: 8, ms: 120, shapes: pixelGlass.map((s) => ({ ...s, animate: { shift: [0, -2] } })) },
    up: { hotspot: [16, 3], shapes: pixels(['     ##', '    #oo#', '   #oooo#', '  #oooooo#', ' #oooooooo#', ' ####oo####', '    #oo#', '    #oo#', '    #oo#', '    #oo#', '    #oo#', '    ####'], 2, 4, 3) },
    pen: { hotspot: [5, 4], shapes: pixels(['##', '#a##', '#aaa#', ' #aoo#', ' #oooo#', '  #oooo#', '   #oooo#', '    #oooo#', '     #oooo#', '      #ooaa#', '       #aa#', '        ##'], 2, 4, 3) } });

// Bubble: thick, glossy and a little silly.
const gloss = (d, width = 2.2) => ({ d, stroke: '#FFFFFF', width, opacity: 0.85 });
makeSet({ id: 'bubble', name: 'Bubble', description: 'Plump, glossy and cheerful.', fill: '#FF7EB6', outline: '#5B1A4A', accent: '#7DE2FF' },
  { w: 4.4, head: 5, border: 2.8, width: 2.4, reach: 11.5, serif: 4 },
  [body('M8.6 3.4L24.6 10.8C28.8 12.8 28.4 17.6 24 18.6L19 19.8L16.8 25C15 29.2 9.9 28.8 8.9 24.4L4.2 8.4C3.1 4.6 5.4 2 8.6 3.4Z', 2.4), gloss('M8.4 7.6L15.5 10.9')], [5.4, 4.2],
  { wait: { frames: 24, ms: 40, shapes: [0, 1, 2].flatMap((i) => [
      { ...outlined(7 + i * 9, 18, 4, i === 1 ? 'accent' : 'fill', 2.2), animate: { shift: [0, -6], phase: 1 - i * 0.16 } },
      { ...dot(5.8 + i * 9, 16.8, 1.1, '#FFFFFF', { opacity: 0.85 }), animate: { shift: [0, -6], phase: 1 - i * 0.16 } }]) },
    up: { hotspot: [16, 3], shapes: [body('M13.4 4.4C15 2.8 17 2.8 18.6 4.4L26 12.4C28.4 15.2 26.8 18.6 23.4 18.6L21.4 18.6L21.4 24.4C21.4 30 10.6 30 10.6 24.4L10.6 18.6L8.6 18.6C5.2 18.6 3.6 15.2 6 12.4Z', 2.4), gloss('M10 12.6L14.6 7.6')] } });

// Paws: toe beans everywhere.
const paw = (x, y, k, ink = 'fill') => place([
  body('M16 14C21 14 25 18.4 25 22.6C25 27.6 20 28.4 16 27C12 28.4 7 27.6 7 22.6C7 18.4 11 14 16 14Z', 2, { fill: ink }),
  outlined(6.6, 14.4, 3.3, ink), outlined(12.2, 7.6, 3.6, ink), outlined(19.8, 7.6, 3.6, ink), outlined(25.4, 14.4, 3.3, ink)], x, y, k);
makeSet({ id: 'paws', name: 'Paws', description: 'For people whose cat already uses the mouse.', fill: '#FFF4E6', outline: '#4A2F27', accent: '#FF9BAA' },
  { w: 3, border: 2.6, width: 2.2 },
  [body(nimbus, 2.2), solid('M10.6 13.4C13 12.4 16.4 14 16.2 16.4C16 18.6 12.6 19.4 11.4 17.6C10.4 16.6 9.6 14 10.6 13.4Z', 'accent'), dot(8.6, 10, 1.5, 'accent'), dot(12.4, 9.8, 1.5, 'accent'), dot(16.4, 11.6, 1.5, 'accent')], [4.6, 3.8],
  { hand: { hotspot: [15, 4], shapes: [
      body('M10 29L10 13C7.4 8.6 10.6 3.4 16 3.4C21.4 3.4 24.6 8.6 22 13L22 29Z', 2.2), solid('M16 11.4C18.8 11.4 20 13.4 19.4 15.2C18.8 16.8 17.4 16.4 16 16.4C14.6 16.4 13.2 16.8 12.6 15.2C12 13.4 13.2 11.4 16 11.4Z', 'accent'),
      dot(12, 9, 1.4, 'accent'), dot(14.7, 6.9, 1.4, 'accent'), dot(17.4, 6.9, 1.4, 'accent'), dot(20, 9, 1.4, 'accent')] },
    wait: { frames: 24, ms: 45, shapes: [[2, 15, 0], [10, 2, 0.33], [17.5, 13, 0.66]].flatMap(([x, y, phase]) => paw(x, y, 0.42).map((s) => ({ ...s, opacity: 1, animate: { opacity: 0.12, phase } }))) } });

// Neon: a hollow glowing tube.
const tube = (d, width = 2.2, ink = 'fill') => [7, 4.6].map((extra) => ({ d, stroke: ink, width: width + extra, opacity: 0.16 })).concat(
  { d, stroke: 'outline', width: width + 1.4 }, { d, stroke: ink, width }, { d, stroke: '#FFFFFF', width: 0.8, opacity: 0.9 });
const ring = (r, ink) => { const k = round(r * 0.5523); return tube(`M16 ${16 - r}C${16 + k} ${16 - r} ${16 + r} ${16 - k} ${16 + r} 16C${16 + r} ${16 + k} ${16 + k} ${16 + r} 16 ${16 + r}C${16 - k} ${16 + r} ${16 - r} ${16 + k} ${16 - r} 16C${16 - r} ${16 - k} ${16 - k} ${16 - r} 16 ${16 - r}Z`, 2.2, ink); };
makeSet({ id: 'neon', name: 'Neon', description: 'Bent glass tube, switched on.', fill: '#22F3FF', outline: '#07131F', accent: '#FF3DCB' },
  { width: 2 }, tube('M5 4.5L25.5 13L16.6 16.6L13 25.8Z'), [4, 3.5],
  { hand: { hotspot: [14.4, 4], shapes: tube('M12.4 17L12.4 6.4C12.4 3.6 16.4 3.6 16.4 6.4L16.4 13L22.6 14.2C24.8 14.8 25.6 16.2 25.2 18.4L24.2 24.4C23.8 26.8 22.2 28 20 28L16 28C14 28 12.4 27.2 11.2 25.4L7 19.4C5.8 17.4 8 15.6 9.6 17L12.4 19.4', 2.2, 'accent') },
    text: tube('M16 6L16 26M12.5 5L19.5 5M12.5 27L19.5 27'), cross: tube('M16 4L16 13M16 19L16 28M4 16L13 16M19 16L28 16'),
    resize: tube('M16 5L16 27M11.5 9.5L16 5L20.5 9.5M11.5 22.5L16 27L20.5 22.5'),
    move: tube('M16 5L16 27M5 16L27 16M13 8L16 5L19 8M13 24L16 27L19 24M8 13L5 16L8 19M24 13L27 16L24 19'),
    no: [...ring(10, 'accent'), ...tube('M9 9L23 23', 2.2, 'accent')],
    wait: { frames: 24, ms: 33, shapes: [...ring(10).map((s) => ({ ...s, opacity: (s.opacity ?? 1) * 0.35 })), ...tube('M16 6C21.5 6 26 10.5 26 16', 2.6, 'accent').map((s) => ({ ...s, origin: [16, 16], animate: { spin: 360 } }))] },
    up: { hotspot: [16, 4], shapes: tube('M16 4.5L25 15L20 15L20 27L12 27L12 15L7 15Z') },
    pen: { hotspot: [4.5, 4.5], shapes: tube('M5 5L12 8L27 23L23 27L8 12ZM12 8L8 12') } });

// Orbit: a ring and a dot, nothing else.
makeSet({ id: 'orbit', name: 'Orbit', description: 'A dot in a ring. Precise and out of the way.', fill: '#FFFFFF', outline: '#111111', accent: '#FF5A36' },
  { w: 2, border: 2, reach: 11, head: 4, arrowScale: 0.75, badge: [24, 23.5, 0.55] },
  [{ circle: [13, 13, 9], stroke: 'outline', width: 3.8 }, { circle: [13, 13, 9], stroke: 'fill', width: 1.8 }, outlined(13, 13, 2.6, 'accent', 1.6)], [13, 13],
  { hand: { hotspot: [13, 13], shapes: [{ circle: [13, 13, 10], fill: 'accent', opacity: 0.3 }, { circle: [13, 13, 10], stroke: 'outline', width: 4.2 }, { circle: [13, 13, 10], stroke: 'accent', width: 2.2 }, outlined(13, 13, 3.4, 'fill', 1.6)] },
    wait: { frames: 30, ms: 33, shapes: [{ circle: [16, 16, 10], stroke: 'outline', width: 3.8 }, { circle: [16, 16, 10], stroke: 'fill', width: 1.8 }, outlined(16, 16, 2.4, 'fill', 1.6), { ...outlined(16, 6, 3.4, 'accent', 1.8), origin: [16, 16], animate: { spin: 360 } }] } });

// Marksman: open crosshairs for steady aim.
makeSet({ id: 'marksman', name: 'Marksman', description: 'An open crosshair that never hides the target.', fill: '#5CFF8F', outline: '#06210F', accent: '#FF4545' },
  { w: 2.4, border: 2, gap: 5, arrowScale: 0.75, badge: [25, 24.5, 0.5] },
  [...line('M16 4L16 11M16 21L16 28M4 16L11 16M21 16L28 16', 2.4, 2), outlined(16, 16, 1.7, 'accent', 1.2)], [16, 16],
  { hand: { hotspot: [16, 16], shapes: [...line('M5 11L5 5L11 5M21 5L27 5L27 11M27 21L27 27L21 27M11 27L5 27L5 21', 2.4, 2), outlined(16, 16, 3.2, 'accent', 1.6)] },
    cross: [...line('M16 3L16 29M3 16L29 16', 1.2, 1.8)],
    wait: { frames: 24, ms: 40, shapes: [...line('M5 11L5 5L11 5M21 5L27 5L27 11M27 21L27 27L21 27M11 27L5 27L5 21', 2.4, 2).map((s) => ({ ...s, animate: { spin: 90, scale: 0.75 } })), outlined(16, 16, 2, 'accent', 1.4)] } });

// Paper plane.
const plane = [body('M3 3L29 12L17.6 17.6L12 29Z', 1.8), solid('M3 3L17.6 17.6L12 29Z', 'accent', { stroke: 'outline', width: 1.4 }), solid('M11.4 11.4L17.6 17.6L12.6 22.4Z', 'outline', { opacity: 0.35 })];
makeSet({ id: 'paper', name: 'Paper Plane', description: 'Folded once, thrown well.', fill: '#FFFDF6', outline: '#2B3A55', accent: '#8FB8FF' },
  { filled: true, w: 3.2, head: 5.4, border: 1.8, width: 1.8 }, plane, [3.4, 3.4],
  { wait: { frames: 36, ms: 33, shapes: [
      { d: 'M16 4C22.6 4 28 9.4 28 16C28 22.6 22.6 28 16 28C9.4 28 4 22.6 4 16', stroke: 'outline', width: 1.8, opacity: 0.6, origin: [16, 16], animate: { spin: 360 } },
      ...place(plane, 2.4, 2.4, 0.42).map((s) => ({ ...s, rotate: 0, origin: [16, 16], animate: { spin: 360 } }))] } });

// Blade: for quests.
makeSet({ id: 'blade', name: 'Blade', description: 'A small sword for big quests.', fill: '#E8EEF7', outline: '#1D2333', accent: '#E0A526' },
  { filled: true, w: 3, head: 5, border: 1.8, width: 1.8 },
  [body('M3 3L9 4.6L22 17.6L17.6 22L4.6 9Z', 1.8), solid('M3 3L9 4.6L22 17.6L19.8 19.8Z', 'outline', { opacity: 0.2 }), { d: 'M6 6L18.4 18.4', stroke: 'outline', width: 1, opacity: 0.6 },
    ...line('M24 14.6L14.6 24', 3, 2, 'accent'), ...line('M21.4 21.4L26 26', 3, 2, '#8A4B2A'), outlined(27.2, 27.2, 2.2, 'accent', 1.6)], [3.2, 3.2],
  { hand: { hotspot: [9, 4], shapes: [ // a gauntlet
      body('M10 16.5L7.4 6C6.8 3.4 10.4 2.4 11.4 5L14 12.4L22.4 12.4C25 12.4 26 14 26 16.4L25.4 22L11.6 22C8.4 20.4 6.6 18 5.4 15.6C4.4 13.4 7 12 8.4 13.8Z', 1.8), { d: 'M14.4 12.8L14.4 17M18.2 12.8L18.2 17M22 13L22 17', stroke: 'outline', width: 1.3, opacity: 0.6 },
      { d: 'M10.6 22L26.4 22L27.4 29L9.6 29Z', fill: 'accent', stroke: 'outline', width: 1.8 }, dot(14, 25.5, 1, 'outline'), dot(18.5, 25.5, 1, 'outline'), dot(23, 25.5, 1, 'outline')] },
    wait: { frames: 24, ms: 50, shapes: [ // a potion
      body('M13 5L13 12C8 13.8 5.6 17.4 5.6 20.6C5.6 25.6 10 28.6 16 28.6C22 28.6 26.4 25.6 26.4 20.6C26.4 17.4 24 13.8 19 12L19 5Z', 1.8), solid('M7.4 19.6C10 18 13 21.4 16 19.8C19 18.2 22 18.2 24.6 19.6C25.4 24 21.4 27 16 27C10.6 27 6.6 24 7.4 19.6Z', 'accent'),
      { d: 'M11.6 4.6L20.4 4.6', stroke: '#8A4B2A', width: 3.6 }, { ...dot(12.4, 24, 1.3, '#FFFFFF', { opacity: 0.8 }), animate: { shift: [0, -4], opacity: 0.1 } }, { ...dot(18.6, 25, 1, '#FFFFFF', { opacity: 0.8 }), animate: { shift: [0, -5], opacity: 0.1, phase: 0.5 } }] },
    pen: { hotspot: [4, 28], shapes: [ // a quill
      body('M7 25C7 14 14 5 28 4C27 9 25.6 11 22.6 12.4L25 12.6C22.4 17.6 17 21.4 9.6 22.4Z', 1.6), { d: 'M4 28L20 11.4', stroke: 'outline', width: 1.5 }] } });

// Wand: sparkles at the tip.
const wand = [...line('M11 11L27 27', 3.4, 2, 'outline'), { d: 'M23.6 23.6L27 27', stroke: 'accent', width: 3.4 }, body(star(9, 9, 7, 3.4, 5, -45), 1.8)];
makeSet({ id: 'wand', name: 'Wand', description: 'Point, click, make something vanish.', fill: '#FFE27A', outline: '#33205C', accent: '#C08BFF' },
  { w: 2.6, border: 2.2 }, wand, [4.2, 4.2],
  { hand: { hotspot: [4.2, 4.2], shapes: [...wand, body(sparkle(22, 7, 5), 1.2, { fill: 'accent' }), body(sparkle(7, 22, 4), 1.2, { fill: 'accent' })] },
    wait: { frames: 30, ms: 40, shapes: [{ ...body(star(16, 16, 9, 4.4), 1.8), animate: { spin: 72 } },
      ...[[5, 7, 4], [27, 9, 3.4], [25, 26, 4], [7, 26, 3]].map(([x, y, r], i) => ({ ...body(sparkle(x, y, r), 1.2, { fill: 'accent' }), origin: [x, y], animate: { scale: 0.2, phase: i / 4 } }))] } });

// Nib: a fountain pen that points.
makeSet({ id: 'nib', name: 'Nib', description: 'A fountain pen nib for careful people.', fill: '#F3E3C3', outline: '#2A2118', accent: '#B4552D' },
  { w: 2, border: 2.2, serif: 4.5 },
  [body('M3 3C11 4.4 18 7.4 21.6 11.4C23.4 13.6 22.6 15.4 20.4 17.6L17.6 20.4C15.4 22.6 13.6 23.4 11.4 21.6C7.4 18 4.4 11 3 3Z', 1.8), { d: 'M3.6 3.6L12.6 12.6', stroke: 'outline', width: 1.2 }, dot(13.6, 13.6, 1.7, 'outline'),
    { d: 'M22.4 17L29 23.6L23.6 29L17 22.4Z', fill: 'accent', stroke: 'outline', width: 1.8 }], [3.2, 3.2],
  { wait: { frames: 30, ms: 45, shapes: [ // an ink drop filling a ring
      { d: 'M16 4C21 11 25 15.4 25 20C25 25 21 28.4 16 28.4C11 28.4 7 25 7 20C7 15.4 11 11 16 4Z', fill: 'fill', stroke: 'outline', width: 1.8 },
      { d: 'M16 12.6C19 17 21.4 19 21.4 21.4C21.4 24.2 19 25.8 16 25.8C13 25.8 10.6 24.2 10.6 21.4C10.6 19 13 17 16 12.6Z', fill: 'accent', origin: [16, 25.8], animate: { scale: 0.35 } }] } });

// Leaf.
const leaf = [{ d: 'M15 15L27.4 27.4', stroke: 'outline', width: 4.2 }, { d: 'M15 15L27.4 27.4', stroke: 'accent', width: 2.2 }, body('M3 3C14 2.4 24.4 6.4 24.6 15.6C24.7 21 21 24.7 15.6 24.6C6.4 24.4 2.4 14 3 3Z', 1.8),
  { d: 'M4.6 4.6L18.6 18.6M10.4 10.4L17.4 9.4M10.4 10.4L9.4 17.4M14.6 14.6L20.8 14M14.6 14.6L14 20.8', stroke: 'accent', width: 1.3 }];
makeSet({ id: 'leaf', name: 'Leaf', description: 'Fresh, green and slightly windswept.', fill: '#8FD16A', outline: '#1E3B22', accent: '#3D7A35' },
  { w: 2.6, border: 2.2, stop: '#E0533D' }, leaf, [3.2, 3.2],
  { wait: { frames: 36, ms: 40, shapes: place(leaf, 2.8, 2.8, 0.825).map((s) => ({ ...s, animate: { spin: 360 } })) },
    hand: { hotspot: [3.2, 3.2], shapes: [...leaf, outlined(24, 8, 4, '#FFFFFF', 1.6), dot(24, 8, 1.7, '#FFC93C')] } });

// Rocket.
const flame = { d: 'M20.6 25.4C24 25.6 27.6 27 29.4 29.4C27 27.6 25.6 24 25.4 20.6Z', fill: '#FFB020', stroke: 'outline', width: 1.4 };
const rocket = [flame, { d: 'M9 14.6L4.4 18.6L6.6 23L13 20.4ZM14.6 9L18.6 4.4L23 6.6L20.4 13Z', fill: 'accent', stroke: 'outline', width: 1.8 },
  body('M3 3C11.6 2.6 19 7 26.4 19.4C25.6 23 23 25.6 19.4 26.4C7 19 2.6 11.6 3 3Z', 1.8), outlined(13.4, 13.4, 3, '#8FD8FF', 1.6)];
makeSet({ id: 'rocket', name: 'Rocket', description: 'Every click is a launch.', fill: '#F5F7FB', outline: '#1B2140', accent: '#FF5252' },
  { filled: true, w: 3.2, head: 5.2, border: 1.8, width: 1.8 }, rocket, [3.2, 3.2],
  { wait: { frames: 30, ms: 33, shapes: [dot(16, 16, 6.4, 'accent', { stroke: 'outline', width: 1.8 }), solid('M10.4 14C14 16 18 16 21.6 14C21.8 15.4 21.8 16.6 21.6 18C18 20 14 20 10.4 18C10.2 16.6 10.2 15.4 10.4 14Z', '#FFFFFF', { opacity: 0.4 }),
      ...place(rocket, 1.5, 1.5, 0.36).map((s) => ({ ...s, rotate: 45, origin: undefined })).map((s) => ({ ...s, rotate: 0, origin: [16, 16], animate: { spin: 360 } }))] } });

// Frost: see-through glass.
const glass = (d) => [{ d, fill: 'fill', opacity: 0.42 }, { d, stroke: 'outline', width: 3, opacity: 0.55 }, { d, stroke: '#FFFFFF', width: 1.5 }];
makeSet({ id: 'frost', name: 'Frost', description: 'Clear glass with a bright rim.', fill: '#BFE3FF', outline: '#15324D', accent: '#5AB8FF' },
  { w: 2, border: 2.4 }, [...glass('M5.6 3.6L25.6 12.4C27 13 27 14.8 25.6 15.4L17.4 18.4L14 26.6C13.4 28 11.6 28 11 26.6L3.8 5.6C3.4 4.2 4.4 3 5.6 3.6Z'), { d: 'M7.6 7L17 11.4', stroke: '#FFFFFF', width: 1.4, opacity: 0.9 }], [4.4, 3.8],
  { hand: { hotspot: [14.3, 4], shapes: glass('M12.2 16.5L12.2 5.8C12.2 2.9 16.4 2.9 16.4 5.8L16.4 12.6L22.8 13.8C25.2 14.3 26.4 15.8 26.1 18.2L25.2 24.2C24.8 27.2 23 29 20 29L16 29C13.6 29 12 28 10.7 26.1L6 19.4C4.5 17.2 7.4 14.8 9.3 16.6L12.2 19.4Z') },
    up: { hotspot: [16, 3.5], shapes: glass('M16 3.5L25.5 14C26.6 15.4 25.8 17 24.2 17L20 17L20 26C20 29.4 12 29.4 12 26L12 17L7.8 17C6.2 17 5.4 15.4 6.5 14Z') },
    wait: { frames: 30, ms: 33, shapes: [0, 60, 120, 180, 240, 300].map((a, i) => ({ d: 'M16 4L16 14M12.8 6.4L16 9.4L19.2 6.4', stroke: 'accent', width: 2.2, rotate: a, animate: { opacity: 0.25, phase: 1 - i / 6 } })).flatMap((s) => [{ ...s, stroke: 'outline', width: 4, opacity: 0.6, animate: undefined }, s]) } });

// Sweetheart.
makeSet({ id: 'sweetheart', name: 'Sweetheart', description: 'Hearts, but tasteful. Mostly.', fill: '#FFFFFF', outline: '#8B1E4B', accent: '#FF4F81' },
  { w: 2.6, border: 2.2 }, [body(nimbus, 2), solid(heart(12, 14, 4.6), 'accent')], [4.6, 3.8],
  { hand: { hotspot: [16, 8], shapes: [{ d: heart(16, 16, 11), fill: 'accent', stroke: 'outline', width: 2.2 }, { d: 'M9.4 12.4C9.8 10.4 11.2 9.6 12.4 9.8', stroke: '#FFFFFF', width: 2, opacity: 0.85 }] },
    wait: { frames: 24, ms: 40, shapes: [{ d: heart(16, 16, 10), fill: 'accent', stroke: 'outline', width: 2.2, animate: { scale: 0.72 } }] },
    cross: [...crossHair({ w: 1.8, border: 2.2, gap: 5 }), solid(heart(16, 16, 3), 'accent')] });
