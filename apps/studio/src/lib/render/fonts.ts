// The fonts that ship with WinThemr, by the family names themes use. The engine
// finds the same files in `content/fonts`; docs/THEMES.md says what they are for.
import { assets } from './images';

type Face = [file: string, weight: string, italic?: boolean];
const FILES: Record<string, Face[]> = {
  'Averia Serif Libre': [['averiaseriflibre/AveriaSerifLibre-Light', '300'], ['averiaseriflibre/AveriaSerifLibre-LightItalic', '300', true], ['averiaseriflibre/AveriaSerifLibre-Regular', '400'], ['averiaseriflibre/AveriaSerifLibre-Italic', '400', true], ['averiaseriflibre/AveriaSerifLibre-Bold', '700']],
  'IM FELL Double Pica': [['imfelldoublepica/IMFELLDoublePica-Regular', '400'], ['imfelldoublepica/IMFELLDoublePica-Italic', '400', true]],
  'Grenze Gotisch': [['grenzegotisch/GrenzeGotisch-Variable', '100 900']],
  Shrikhand: [['shrikhand/Shrikhand-Regular', '400']],
  'League Gothic': [['leaguegothic/LeagueGothic-Variable', '400']],
  Antonio: [['antonio/Antonio-Variable', '100 700']],
  B612: [['b612/B612-Regular', '400'], ['b612/B612-Italic', '400', true], ['b612/B612-Bold', '700']],
  'Zilla Slab': [['zillaslab/ZillaSlab-Light', '300'], ['zillaslab/ZillaSlab-Regular', '400'], ['zillaslab/ZillaSlab-Medium', '500'], ['zillaslab/ZillaSlab-Bold', '700']],
  'Cutive Mono': [['cutivemono/CutiveMono-Regular', '400']],
  'Jersey 15': [['jersey15/Jersey15-Regular', '400']],
  'Grand Hotel': [['grandhotel/GrandHotel-Regular', '400']],
  Federo: [['federo/Federo-Regular', '400']],
  Mynerve: [['mynerve/Mynerve-Regular', '400']],
  'Hammersmith One': [['hammersmithone/HammersmithOne-Regular', '400']],
  'Londrina Solid': [['londrinasolid/LondrinaSolid-Thin', '100'], ['londrinasolid/LondrinaSolid-Light', '300'], ['londrinasolid/LondrinaSolid-Regular', '400'], ['londrinasolid/LondrinaSolid-Black', '900']],
};
export const BUILTIN_FONTS = Object.keys(FILES);

const asked = new Set<string>();
/** Fetches a built-in family the first time something is written in it. */
export function wantFont(family: string) {
  if (asked.has(family) || !(family in FILES)) return;
  asked.add(family);
  for (const [file, weight, italic] of FILES[family]) {
    const url = assets.url(`builtin:font/${file}`, '');
    if (!url) continue;
    const face = new FontFace(family, `url("${url}")`, { weight, style: italic ? 'italic' : 'normal' });
    face.load().then(() => { document.fonts.add(face); assets.changed(); }, () => {});
  }
}
