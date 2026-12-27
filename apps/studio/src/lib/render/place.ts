// Where widgets sit. Offsets are added to the anchored position, so on the
// right and bottom they are usually negative.
import type { Anchor, Widget } from '$lib/model';
import type { Box } from './scene';

const H: Record<Anchor, 0 | 0.5 | 1> = { topLeft: 0, left: 0, bottomLeft: 0, top: 0.5, center: 0.5, bottom: 0.5, topRight: 1, right: 1, bottomRight: 1 };
const V: Record<Anchor, 0 | 0.5 | 1> = { topLeft: 0, top: 0, topRight: 0, left: 0.5, center: 0.5, right: 0.5, bottomLeft: 1, bottom: 1, bottomRight: 1 };
export interface Screen { w: number; h: number }

export const sizeOfWidget = (w: Pick<Widget, 'width' | 'height' | 'scale'>) => ({ w: w.width * w.scale, h: w.height * w.scale });

/** The widget's box on the desktop, before turning. */
export function place(w: Widget, s: Screen): Box {
  const size = sizeOfWidget(w);
  return { x: (s.w - size.w) * H[w.anchor] + w.x, y: (s.h - size.h) * V[w.anchor] + w.y, ...size };
}

/** Moves the widget's box to `x`,`y`, keeping its anchor. */
export function moveTo(w: Widget, s: Screen, x: number, y: number) {
  const size = sizeOfWidget(w);
  w.x = round(x - (s.w - size.w) * H[w.anchor]);
  w.y = round(y - (s.h - size.h) * V[w.anchor]);
}

/** Switches anchor without moving the widget. */
export function reanchor(w: Widget, s: Screen, anchor: Anchor) {
  const at = place(w, s);
  w.anchor = anchor;
  moveTo(w, s, at.x, at.y);
}

const ROWS: Anchor[][] = [['topLeft', 'top', 'topRight'], ['left', 'center', 'right'], ['bottomLeft', 'bottom', 'bottomRight']];
export const ANCHORS = ROWS.flat();
/** The anchor a dropped widget should hold on to, by screen thirds. */
export function nearestAnchor(b: Box, s: Screen): Anchor {
  const third = (v: number, max: number) => (v < max / 3 ? 0 : v > (max * 2) / 3 ? 2 : 1);
  return ROWS[third(b.y + b.h / 2, s.h)][third(b.x + b.w / 2, s.w)];
}
export const round = (v: number) => Math.round(v * 10) / 10;
