import { newLayer, solid, type Actor, type Content, type TextStyle } from '$lib/model';
import { defaultOf } from '$lib/model';

/** A sign with live words on it. */
export function newText(text = '{time:HH:mm}'): Partial<Actor> {
  const style: TextStyle = { ...defaultOf<TextStyle>('TextStyle'), size: 90, align: 'center', valign: 'middle', fill: solid('$text') };
  return { width: 420, height: 130, look: { type: 'layers', layers: [newLayer({ type: 'text', text, style } as Content, { x: 0, y: 0, width: 420, height: 130 })] } };
}
