// Helps with sheets of pictures: finds how one is cut, and takes a flat
// background away.
interface Pixels { width: number; height: number; data: Uint8ClampedArray }

const far = (d: Uint8ClampedArray, i: number, c: number[]) => Math.max(Math.abs(d[i] - c[0]), Math.abs(d[i + 1] - c[1]), Math.abs(d[i + 2] - c[2]));

/** The colour of all four corners, if they agree and are not see-through. */
export function flatColor(p: Pixels): [number, number, number] | null {
  const { width: w, height: h, data: d } = p, corners = [0, w - 1, (h - 1) * w, h * w - 1].map((i) => i * 4);
  if (corners.some((i) => d[i + 3] < 200)) return null;
  const c = [0, 1, 2].map((k) => Math.round(corners.reduce((s, i) => s + d[i + k], 0) / 4));
  return corners.every((i) => far(d, i, c) < 24) ? (c as [number, number, number]) : null;
}

/** Clears the colour, also inside gaps, and takes its tint off soft edges. */
export function clearColor(p: Pixels, color: [number, number, number], reach = 60): void {
  const d = p.data;
  for (let i = 0; i < d.length; i += 4) {
    const a = Math.min(1, Math.max(0, (far(d, i, color) - reach * 0.45) / (reach * 0.9)));
    if (a >= 1) continue;
    // What is left of an edge pixel once the background is taken out of it.
    if (a > 0) for (let k = 0; k < 3; k++) d[i + k] = Math.max(0, Math.min(255, (d[i + k] - color[k] * (1 - a)) / a));
    d[i + 3] = Math.round(d[i + 3] * a);
  }
}

/** Counts the pictures in a row and in a column by the empty gaps between them. */
export function guessCells(p: Pixels): { columns: number; rows: number } {
  const { width: w, height: h, data: d } = p, flat = flatColor(p);
  const empty = (x: number, y: number) => { const i = (y * w + x) * 4; return d[i + 3] < 20 || (flat !== null && far(d, i, flat) < 40); };
  // How full each line is, 0..1.
  const fill = (length: number, across: number, at: (a: number, b: number) => boolean) => Array.from({ length }, (_, a) => { let n = 0, all = 0; for (let b = 0; b < across; b += Math.max(1, Math.floor(across / 400))) { all++; if (!at(a, b)) n++; } return n / all; });
  /** Pictures that touch have no gap, but cells are mostly square and thin out at their edges. */
  const touching = (n: number, full: number[]) => {
    const mean = full.reduce((a, b) => a + b, 0) / full.length;
    for (let k = 1; k < n; k++) { const at = Math.round((k * full.length) / n), near = full.slice(Math.max(0, at - Math.ceil(full.length / 100)), at + Math.ceil(full.length / 100)); if (Math.min(...near) > mean * 0.35) return 1; }
    return Math.min(32, n);
  };
  const runs = (length: number, across: number, at: (a: number, b: number) => boolean) => {
    let n = 0, inside = false, gap = 0;
    const least = Math.max(1, Math.round(length / 200));
    for (let a = 0; a < length; a++) {
      let full = false;
      for (let b = 0; b < across && !full; b += Math.max(1, Math.floor(across / 400))) full = !at(a, b);
      if (full) { if (!inside) { n++; inside = true; } gap = 0; } else if (++gap >= least) inside = false;
    }
    return Math.max(1, Math.min(32, n));
  };
  let columns = runs(w, h, (x, y) => empty(x, y)), rows = runs(h, w, (y, x) => empty(x, y));
  if (rows === 1 && columns > 1) rows = touching(Math.max(1, Math.round(h / (w / columns))), fill(h, w, (y, x) => empty(x, y)));
  else if (columns === 1 && rows > 1) columns = touching(Math.max(1, Math.round(w / (h / rows))), fill(w, h, (x, y) => empty(x, y)));
  return { columns, rows };
}

export function pixelsOf(img: HTMLImageElement): { ctx: OffscreenCanvasRenderingContext2D; pixels: ImageData; canvas: OffscreenCanvas } {
  const k = Math.min(1, 4096 / Math.max(img.naturalWidth, img.naturalHeight)), canvas = new OffscreenCanvas(Math.max(1, Math.round(img.naturalWidth * k)), Math.max(1, Math.round(img.naturalHeight * k)));
  const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
  ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
  return { ctx, canvas, pixels: ctx.getImageData(0, 0, canvas.width, canvas.height) };
}
