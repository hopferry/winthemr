// A look made from one picture. It belongs to nobody until it is applied or
// edited, so looking at pictures leaves no themes behind.
import { backend, type Held } from '$lib/backend';
import { defaultOf, type Theme } from '$lib/model';
import { setPalette } from '$lib/theme/mix';
import { nameOf, setsFrom, type ColourSet } from '$lib/theme/picture';
import { pixelsOf } from '$lib/theme/pixels';

/** The picture and its colours; everything else in Windows stays as it is. */
export function lookFrom(held: Pick<Held, 'root' | 'asset' | 'name'>): Theme {
  const t = defaultOf<Theme>('Theme');
  Object.assign(t.meta, { id: held.root, name: nameOf(held.name), description: 'Your picture, with colours to match.', tags: ['picture'] });
  t.wallpapers = [{ monitor: null, source: { type: 'image', asset: held.asset, fit: 'cover', parallax: 0, blur: 0, dim: 0 } }];
  t.windows.accent = '$accent';
  return t;
}

class PictureLook {
  theme = $state.raw<Theme | null>(null);
  sets = $state.raw<ColourSet[]>([]);
  chosen = $state(0);
  reading = $state(false);
  private latest = 0;

  /** Takes the picture that was just dropped, or asks for one. False when nothing was chosen. */
  async make(pick: boolean): Promise<Held | null> {
    const mine = ++this.latest;
    try {
      const held = await backend.holdPicture(pick);
      if (!held) return null;
      this.reading = true;
      const theme = lookFrom(held), sets = setsFrom(await pixelsOf(theme));
      // Somebody who drops two pictures in a row wants the second.
      if (mine !== this.latest) return null;
      if (!sets.length) throw new Error('There is nothing to see in that picture.');
      this.sets = sets;
      this.theme = theme;
      this.choose(0);
      return held;
    } finally { if (mine === this.latest) this.reading = false; }
  }
  choose(i: number) {
    if (!this.theme) return;
    this.chosen = i;
    const t = { ...this.theme, palette: {}, windows: { ...this.theme.windows } };
    setPalette(t, this.sets[i].colors, this.sets[i].dark);
    this.theme = t;
  }
  clear() { this.latest++; this.theme = null; this.sets = []; }
}
export const fromPicture = new PictureLook();
