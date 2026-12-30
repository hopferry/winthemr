// What the Motion panel and its play area share. Not part of the theme.
import { app } from './app.svelte';
import { readEffect, type Effect } from '$lib/render/moves';
import type { When } from '$lib/theme/feels';

class MotionUi {
  /** Which of the four movements is being changed. */
  when = $state<When>('open');
  /** Goes up when the play area should show that movement. */
  plays = $state(0);
  show(when = this.when) { this.when = when; this.plays++; }
  get effects(): Effect[] { return known(app.content.moves); }
}

let from: unknown, list: Effect[] = [];
function known(moves: { id: string; source: string }[]) {
  if (moves !== from) { from = moves; list = moves.map(readEffect).sort((a, b) => a.name.localeCompare(b.name)); }
  return list;
}

export const motion = new MotionUi();
