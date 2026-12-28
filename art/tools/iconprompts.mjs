// Writes the prompts for a world's three icon sheets (nine objects each):
//   node art/tools/iconprompts.mjs <theme>        then generate.sh art/raw/<theme>/icons-{1,2,3}
// A world is described once below; `objects` replaces the usual thing for a role.
import sharp from 'sharp';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';

const small = (from, to) => sharp(from).resize({ width: 1024 }).jpeg({ quality: 86 }).toFile(to);

export const SHEETS = [
  ['files', 'browser', 'mail', 'music', 'photos', 'video', 'notes', 'terminal', 'settings'],
  ['store', 'games', 'chat', 'code', 'calendar', 'calculator', 'camera', 'documents', 'downloads'],
  ['folder', 'trash', 'trashFull', 'map', 'clock', 'paint', 'weather', 'start', 'other'],
];
const USUAL = {
  files: 'a small two-drawer filing cabinet, the upper drawer open with papers standing in it',
  browser: 'a globe on a simple stand', mail: 'one envelope, seen from the back, with a round seal',
  music: 'a small portable radio with a speaker and one dial', photos: 'a framed little landscape picture',
  video: 'a film clapperboard, slightly open, without any writing', notes: 'a small notebook with a pencil lying across it',
  terminal: 'a chunky little desktop computer with a dark screen that shows only a ">" mark and one short dash', settings: 'one big cog wheel with a spanner leaning on it',
  store: 'a tiny shop front with a striped awning', games: 'a game controller with a cross pad and two round buttons', chat: 'two overlapping speech bubbles, without writing',
  code: 'a pair of large angle brackets "<" and ">" with a slash between them, made as solid objects', calendar: 'a wall calendar page with two binding rings and an empty grid, one square filled in',
  calculator: 'a pocket calculator with a blank display and big square keys', camera: 'a compact camera with one large lens', documents: 'three sheets of paper, fanned, with a few plain lines',
  downloads: 'a thick arrow pointing straight down into an open tray', folder: 'a closed folder with a tab', trash: 'an empty waste-paper basket',
  trashFull: 'the same waste-paper basket, overflowing with crumpled paper', map: 'a folded map with a location pin standing in it', clock: 'a round alarm clock with two bells, hands at ten past ten, no numerals',
  paint: 'a painter\'s palette with a brush', weather: 'a sun half behind a cloud', other: 'a closed cardboard box tied with string', start: 'a simple four-pane window, open',
};
const WORLDS = {
  'paper-garden': { key: '#FF00FF magenta', look: 'Every object is built from layers of thick matte art paper, cut with a scalpel and stacked, photographed from the front: small true contact shadows inside the object, slightly irregular cuts, visible paper grain. Colours: butter-cream, sage, moss, bottle green, coral red. At least half of every object is butter-cream, pale sage or coral, so that it stands out on dark green.',
    objects: { start: 'a paper moth with open wings, cream and coral', other: 'a seed packet with a sprout on it, no writing', weather: 'a cream paper sun behind a pale sage cloud', store: 'a small garden-market stall with a scalloped coral awning', trash: 'an empty terracotta-coral paper flower pot used as a bin', trashFull: 'the same coral flower pot overflowing with crumpled cream paper and offcuts', music: 'a paper songbird with an open beak on a twig' } },
  'linocut-woods': { key: '#00FF00 green', look: 'Every object is a genuine two-colour linocut print: blue-black ink with bold carved lines and gouge marks, one flat rust-orange second colour with slight misregistration, on cool off-white paper. The off-white paper fills the whole inside of every object, and each object has a strong, slightly uneven blue-black outline. Flat inks only: no shading, no gradients, no grey.',
    objects: { start: 'a fox head seen from the front', other: 'an acorn with one oak leaf', music: 'a fiddle with its bow', files: 'a wooden chest with an open lid and papers in it', trash: 'an empty round woven basket', trashFull: 'the same woven basket full of crumpled paper', clock: 'a cuckoo clock with a small bird, no numerals', weather: 'a sun disc behind a cloud with three snowflakes' } },
  'star-atlas': { key: '#FF00FF magenta', look: 'Every object is drawn like an 18th-century copperplate engraving on ivory paper: fine dark Prussian-blue burin lines and cross-hatching, then hand-coloured with thin washes of dull vermilion, verdigris green and Prussian blue. The inside of each object is filled with ivory paper, never transparent, with a firm dark outline. No brown, no gold.',
    objects: { browser: 'a celestial globe on a wooden stand', start: 'an eight-pointed star with one long ray, half ivory and half vermilion', other: 'a small lidded instrument case, closed', music: 'a lute', settings: 'two interlocking clockwork gears', clock: 'a pocket watch with its case open, no numerals', camera: 'a wooden box camera on short legs', weather: 'a sun with a calm face, half behind an engraved cloud', terminal: 'a brass-framed slate tablet, dark blue, that shows only a ">" mark and one short dash', map: 'a rolled sky chart, half open, with a pin', calculator: 'a small abacus in a frame', games: 'two dice and a chess knight', video: 'a magic lantern projector with a chimney' } },
  'riso-club': { key: '#00FF00 pure green', look: 'Every object is a real three-colour risograph print cut out as a loose, wonky, hand-cut shape: fluorescent pink-red, bright cobalt blue and sunflower yellow inks that overprint, plus clean white paper. Bold flat areas, visible halftone grain and slight misregistration inside the object. Funny and characterful, uneven outlines without a black contour. No green ink. Each object has a clear border area of cobalt blue or white paper so that it stands out on any background.',
    objects: { start: 'a dancing bear with one arm up', other: 'a wobbly gift box with a bow', music: 'a trumpet blowing three round dots', chat: 'two overlapping speech bubbles with simple dot eyes', camera: 'a camera with one large round lens like an eye', trash: 'an empty striped bucket', trashFull: 'the same striped bucket overflowing with crumpled paper' } },
  linen: { key: '#00FF00 pure green', look: 'Every object is a small hand-made miniature, photographed in soft north light from the upper left: matte chalk-white and pale blue-grey stoneware with fine speckles, parts of pale ash wood, a little undyed linen thread, and rarely one small touch of quince-blossom pink. Slightly uneven, made by a potter. Calm, matte, plain, no shine. Clear dark-enough edges so that white objects are readable on a pale grey wall: blue-grey is the main colour.',
    objects: { start: 'a small blue-grey stoneware jug with one twig', other: 'a lidded round stoneware box', music: 'a small stoneware bell with a wooden handle', weather: 'a pale ash-wood sun disc behind a chalk-white stoneware cloud' } },
  basalt: { key: '#FF00FF magenta', look: 'Every object is a small heavy sculpture, photographed in overcast daylight from the upper left: honed pale-grey granite and white quartz for the main body, split dark basalt for some parts, and one part coated in flat ochre-yellow mineral pigment. Crisp simple geometry with a few natural chipped edges, matte stone, no polish. The main body is light so that it stands out on near-black stone.',
    objects: { start: 'a small cairn of four balanced stones, the top one ochre', other: 'a plain cube of split stone with one ochre face', music: 'a stone tuning-fork shape standing on a block', trash: 'an empty square stone bin', trashFull: 'the same square stone bin filled with crumpled white paper' } },
  'northern-lights': { key: '#FF00FF magenta', look: 'Every object belongs in a small polar cabin and is painted in matte gouache on smooth paper, with visible dry brush marks: snow-white enamelled tin with dark navy rims and small honest chips, cool grey wool, and accents in aurora green (#3DBE8B) and dusky blue-violet (#6E6FB8). One soft cold light from the upper left. Light bodies, so that they stand out on midnight blue. Restrained, sturdy, no shine.',
    objects: { start: 'a small enamel lantern with a calm green flame', other: 'an enamel lunch tin with a latch', music: 'a small expedition radio with an aerial and one dial', weather: 'a pale moon behind a cloud with two snowflakes', files: 'an enamel field chest with an open lid and papers in it', trash: 'an empty enamel bucket with a handle', trashFull: 'the same enamel bucket full of crumpled paper', browser: 'a small globe that shows the Arctic, on a stand' } },
};

const [theme] = process.argv.slice(2), world = WORLDS[theme];
if (!world) { console.error(`Choose one of: ${Object.keys(WORLDS).join(', ')}`); process.exit(1); }
for (const [i, roles] of SHEETS.entries()) {
  const dir = `art/raw/${theme}/icons-${i + 1}`, key = `art/raw/${theme}/key/out.png`;
  mkdirSync(dir, { recursive: true });
  // Small references: large ones make a slow connection give up.
  if (existsSync(key)) await small(key, `${dir}/ref-key.jpg`);
  if (i && existsSync(`art/raw/${theme}/icons-1/out.png`)) await small(`art/raw/${theme}/icons-1/out.png`, `${dir}/ref-icons.jpg`);
  writeFileSync(`${dir}/prompt.txt`, `A sheet of nine separate computer icons, square picture, arranged in an exact 3 x 3 grid, each centred in its own cell with wide empty margins; nothing touches or crosses into another cell.
${world.look}
All nine: the same slight three-quarter view from the front, the same light, the same visual weight and size (each fills about 75 percent of its cell). Few, large, simple parts and a distinct chunky silhouette, so that it can still be recognised at 24 pixels.
The background is one perfectly flat, even ${world.key} colour everywhere, also inside holes. No cast shadow on the background, no floor, no glow. That background colour appears nowhere in the objects.
Row by row, left to right:
${roles.map((r, n) => `${n + 1}. ${world.objects[r] ?? USUAL[r]}`).join('\n')}
Must not have: letters, numbers, writing, logos, badges, rounded square tiles behind the objects, frames, grid lines, plastic gloss, extra objects.
`);
}
