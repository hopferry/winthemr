// Writes content/wallpapers/*.json from one table: node content/tools/wallpapers.mjs
import { writeFileSync } from 'node:fs';

const shader = (id, colors, params = {}) => ({ type: 'shader', asset: `builtin:shader/${id}`, params, colors });
const particles = (style, count, size, colors, background, extra = {}) => ({ type: 'particles', style, count, size, speed: 1, colors, background, mouse: 'none', audio: 0, ...extra });
const gradient = (stops, angle, animate = true) => ({ type: 'gradient', stops, angle, animate });

const LIST = {
  aurora: ['Northern Lights', 'Curtains of light above a quiet ridge.', 'nature night calm', shader('aurora', ['#0A1230', '#35F2A1', '#8A5CFF', '#E8F0FF'])],
  'aurora-ember': ['Solar Storm', 'The same sky on a wilder night.', 'nature night warm', shader('aurora', ['#160A1E', '#FF5E7E', '#FFB14A', '#FFE9D6'], { speed: 0.9, ridge: 0.1 })],
  silk: ['Violet Silk', 'Folds of cloth that never stop moving.', 'abstract calm', shader('silk', ['#120A2E', '#6D3BFF', '#FF4FA3', '#FFFFFF'])],
  'silk-pearl': ['Pearl', 'Pale satin for a bright desk.', 'abstract light calm', shader('silk', ['#B9B4C9', '#F6F1F4', '#DCE6F5', '#FFFFFF'], { folds: 0.8, sheen: 0.35 })],
  ridges: ['Morning Ridge', 'Mountains waking up in mist.', 'nature calm light', shader('ridges', ['#22354A', '#F3C9A8', '#8FB3CC', '#FFE3B8'])],
  'ridges-dusk': ['Blue Hour', 'The last light behind the hills.', 'nature night calm', shader('ridges', ['#0B1026', '#C86B85', '#2A2F6B', '#FFC48A'], { sunX: 0.3, sunY: 0.44 })],
  nightdrive: ['Night Drive', 'A striped sun and a road with no end.', 'retro neon music', shader('nightdrive', ['#12062E', '#FF2E9A', '#FFE14D', '#FF3D81'])],
  abyss: ['Abyss', 'Sunlight falling through deep water.', 'nature calm music', shader('abyss', ['#021023', '#0A5C86', '#7BE7F2', '#D9FBFF'])],
  nebula: ['Nebula', 'Gas, dust and a few thousand suns.', 'space night music', shader('nebula', ['#05060F', '#3E4BD8', '#FF7A59', '#FFFFFF'])],
  contours: ['Survey', 'A map of hills that do not exist yet.', 'abstract dark minimal', shader('contours', ['#0F1F1C', '#3F7F6E', '#D8B25A', '#1E4A40'])],
  'contours-paper': ['Survey, Paper', 'The same map, printed.', 'abstract light minimal', shader('contours', ['#F3EEE2', '#B9A98C', '#8A5A3C', '#DCE4CC'])],
  lavalamp: ['Lava Lamp', 'Warm wax, slow afternoon.', 'fun retro music', shader('lavalamp', ['#2A0B3F', '#6B1050', '#FFB03B', '#FF3F6E'])],
  pond: ['Rain on the Pond', 'Rings, ripples and a low moon.', 'nature calm night', shader('pond', ['#06141C', '#2B6070', '#F5E9C8', '#BFE6EC'])],
  shapes: ['Shapes', 'A poster that rearranges itself.', 'geometric light bold', shader('shapes', ['#F2EBDD', '#D8402B', '#1F4FA3', '#F0B429'])],
  marble: ['Gilded Marble', 'Dark ink with veins of gold.', 'abstract dark elegant', shader('marble', ['#0B1420', '#12344A', '#1D5A5C', '#E3B867'])],
  skyline: ['Late Shift', 'A city that still has some lights on.', 'city night calm', shader('skyline', ['#121530', '#6A4B8A', '#FFC76B', '#8FD3FF'])],
  halftone: ['Halftone', 'Printed dots that breathe.', 'geometric light bold music', shader('halftone', ['#FFF4DC', '#1E1B4B', '#FF6B4A', '#FFFFFF'])],
  hive: ['Hive', 'Cells that wake as you pass.', 'geometric dark interactive music', shader('hive', ['#07090F', '#141A26', '#1FA2B8', '#8CF3FF'])],
  daydream: ['Daydream', 'Round clouds with nowhere to be.', 'nature light fun', shader('daydream', ['#6FB7F2', '#D8EEFF', '#FFFFFF', '#BFD3F2'])],
  'daydream-peach': ['Cotton Candy', 'The same clouds, at sunset.', 'light fun pastel', shader('daydream', ['#B79CED', '#FFD3DE', '#FFF6FA', '#E9B7DA'], { clouds: 1.2 })],
  cutout: ['Paper Hills', 'Layers of coloured paper and soft shadows.', 'craft light calm', shader('cutout', ['#F7EFDF', '#8DB596', '#2F5D50', '#F2A65A'])],
  phosphor: ['Phosphor', 'An old terminal, thinking.', 'retro dark code', shader('phosphor', ['#030805', '#1FBF5B', '#D2FFE0', '#FFFFFF'])],
  pixelhills: ['Pixel Hills', 'A side-scrolling afternoon.', 'retro fun light', shader('pixelhills', ['#4B5FD6', '#FFC3A0', '#3E9B6B', '#FFE27A'])],
  dunes: ['Dunes', 'Wind-combed sand under a pale sun.', 'nature warm calm', shader('dunes', ['#8C3F2B', '#E9A26B', '#F2C6A0', '#FFF0D8'])],
  prism: ['Prism', 'Panes of light crossing in the dark.', 'abstract dark minimal music', shader('prism', ['#0B0C14', '#5B6CFF', '#FF5C8A', '#38E0C8'], { strength: 1.4 })],
  fireflies: ['Fireflies', 'A garden after dinner.', 'nature night calm', particles('fireflies', 70, 5, ['#FFD97A', '#C8F58A'], ['#0B1A1E', '#143029'], { speed: 0.5, mouse: 'attract' })],
  constellation: ['Constellation', 'Points that reach for each other.', 'geometric night interactive', particles('network', 150, 3.6, ['#8FB4FF', '#C9A6FF'], ['#0A0E1F', '#171A3A'], { speed: 0.5, mouse: 'link' })],
  snowfall: ['First Snow', 'Quiet, slow and never needs shovelling.', 'winter calm night', particles('snow', 220, 3, ['#FFFFFF', '#DCE8FF'], ['#1B2A4A', '#5C7599'], { speed: 0.6 })],
  autumn: ['Falling Leaves', 'October, on repeat.', 'autumn warm calm', particles('leaves', 60, 14, ['#D9622B', '#F0A63A', '#9E3B22'], ['#F6E3C5', '#E9C79A'], { speed: 0.6, mouse: 'repel' })],
  fizz: ['Fizz', 'Freshly poured bubbles.', 'fun light', particles('bubbles', 60, 14, ['#FFFFFF', '#FFE3EF'], ['#FF9EC4', '#FFC9A8'], { speed: 0.8, mouse: 'repel' })],
  daybreak: ['Daybreak', 'A gradient that slowly turns.', 'minimal light', gradient(['#FFD9C0', '#F7A8B8', '#8E9BEF'], 135)],
  graphite: ['Graphite', 'Nearly nothing, done well.', 'minimal dark', gradient(['#17181C', '#24262C', '#111215'], 160, false)],
  lagoon: ['Lagoon', 'Cool water in three colours.', 'minimal calm', gradient(['#0F3D4C', '#1F8A8A', '#A8E6CF'], 150)],
};

for (const [id, [name, description, tags, wallpaper]] of Object.entries(LIST)) {
  const preset = { id, name, description, tags: tags.split(' '), wallpaper };
  writeFileSync(new URL(`../wallpapers/${id}.json`, import.meta.url), `${JSON.stringify(preset, null, 2)}\n`);
}
