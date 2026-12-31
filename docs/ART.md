# Art direction

The first version of the built-in art looked cheap: scenes stitched together from vector shapes, flat glyph icons on coloured tiles, a card in every corner. This page is how we avoid that. It wins over convenience.

## The bar
Would somebody pay for this wallpaper, or set this icon set without a joke? If not, make it again. Fewer, better things.

## How art is made
- Pictures, sprites and icons are painted with GPT-6 Luna's image tool through Codex, then cut, cleaned and checked by us: `art/tools/generate.sh <folder>` reads `prompt.txt` there. Raw files stay in `art/raw/` (not in git); finished files go to `content/`.
- **Never** stand in for a picture with SVG shapes, CSS or shader blobs. Shaders are for light, water, mist and grain on top of painted art, or for truly abstract looks.
- One theme is one world, by one hand: the same medium, light, palette and level of detail in wallpaper, icons, sprites and widget parts. Generate later pieces with the first approved piece attached (`codex exec -i`) as the style reference.
- Look at every picture at full size **and** in place: on a 1366x768 and a 1920x1080 desktop with the real icons and taskbar; icons also at 24 and 32 pixels.

## Prompts that work
Name a real medium and how it is made (gouache on rough paper, two-colour risograph, linocut, felt and wire stop-motion, 16-bit pixel art with a fixed grid), the light, a short palette, the composition with a calm area for icons, and lived-in details. Then list what must not be there. Never name living artists, brands, games or characters.

### What we learned
- Paint a key picture first and approve it. Everything else gets it as reference, small (1024 px): `generate.sh` shrinks it, because large uploads time out.
- Ask for parts on one perfectly flat #FF00FF, or #00FF00 when the art is pink. Green and cream art keeps a violet rim: use `--despill`.
- Icons: nine per sheet, first sheet as second reference for the others. `art/tools/iconprompts.mjs` writes the prompts. Ask for large simple parts and one object with a character of its own (a singing bird for music), or the set gets generic.
- A calm key picture plus a few cut-out pieces that move in front of it looks alive and stays one picture. Give paper pieces a soft shadow (`art/tools/worldart.mjs`).
- Name wear and imperfection: chips, folds, misregistered ink. It is what makes a dial look real.
- Moving parts of a widget (hands, needles, reels) are separate pictures with the pivot in the middle: `art/tools/widgetart.mjs`.
- Pencil strokes, clouds or branches under text are patched away in the picture, not hidden with a card.
- Shadows on turning layers are cheap: the engine blurs them once (`crates/engine/src/widgets/kept.rs`). A shadow on text that changes every second is not.
- Look while you work, in `content/tools/preview` (set `CHROME` to a Chrome): `node widgets.mjs out.png station-clock,shelf 2`, `node themes.mjs out.png linen 1366x768 1`, and `node film.mjs out.png star-atlas 1,5,20 723,300` for a scene in motion with the pointer at a place. Then start the `worlds` workflow with your ids: it shows them on a real desktop.

## Slop, and what to do instead
| Avoid | Instead |
| --- | --- |
| Plastic gloss, bloom, rim light on everything, "cinematic" haze | Matte materials, one believable light source |
| Purple-to-blue gradients, neon on black, glowing orbs, synthwave suns | A palette taken from the medium |
| Yellow-brown wash over the whole picture | Clean whites and true neutrals; correct the colour balance |
| Perfect symmetry, everything centred, detail everywhere | One focal point, asymmetry, large quiet areas |
| Melted details, fake writing, six-legged animals, broken perspective | Zoom in, reject, and generate again |
| Pixel art with mixed pixel sizes, blur or gradients | Snap to one grid and a fixed palette before use |
| Glyph on a rounded square | A real object with its own silhouette, no tile |
| Cream page with a big serif clock; Inter, Space Grotesk, Poppins, Playfair, Fraunces, Orbitron, Press Start 2P | A typeface with a reason, from the theme's world |
| Letter-spaced capital labels, coloured stripe on a card, pill badges, emoji as icons | Plain words, or no label |

## Widgets
- Many looks have **none**. Most have one. Two is a lot, three needs a reason. Never one per corner.
- Simple to read, lovely to look at: one idea, one piece of information, made from the theme's material (an enamel dial, a paper tag, a painted sign), not another translucent rounded card.
- Text sits straight on the wallpaper when it can be read there.

- The music player in particular must be a lovely object: large cover art, title and artist set well, hidden when nothing plays. No fake vinyl, no pill, no row of tiny grey buttons.

## Taskbar and icons
- The normal, detailed Windows taskbar is a good default. Tint it to fit, and swap the app icons for the theme's icon pack. Restyle it heavily only where it is part of the idea.
- A built-in icon pack covers all of `iconpack::ROLES`: files, browser, mail, music, photos, video, notes, terminal, settings, store, games, chat, code, calendar, calculator, camera, documents, downloads, folder, trash, trashFull, map, clock, paint, weather, start, other, search, taskView, widgets, assistant, computer, network, access, snip, recorder, phone, help, news, todo, cloud, security, monitor, tools, remote.
- Same viewing angle, light and visual weight; distinct silhouettes; nothing that imitates a company's logo.

## What the owner said about the first version
Wallpapers "look like trashy SVGs stitched together". Icons are "basic and simple" and "always look bad". Widgets are "boring and cheap"; make them beautiful, not complicated. Some fonts look like AI. Sometimes there are too many widgets: "sometimes you just want it beautiful and clean". Night Drive was messy. In Northern Lights the sky and the clock are beautiful, but the taskbar, the icons and the bottom row of widgets are not. The music player looked bad.

## Fonts and sounds
Only fonts under the SIL Open Font License or similar, with the licence file in `content/fonts/`. Only sounds and music we made or that are CC0, each with its source in `content/sounds/CREDITS.md`. Listen for clicks, clipping and uneven loudness by measuring, and keep interface sounds under half a second and quiet.

## The built-in worlds
| Theme | Medium | Life | Widgets |
| --- | --- | --- | --- |
| Pocket Harbour | Light 16-bit pixel art, a sunny seaside town | Interactive: gulls, a harbour cat, crates and boats to pick up | 0 or 1 |
| Tide Pool | Gouache, seen from above | Interactive: crabs to carry, anemones that close, ripples | 1 |
| Toy Shelf | Felt, wood and tin, photographed like stop-motion | Interactive: wind-up toys to lift, throw and wind | 1 |
| Grand Hotel | 1930s travel-poster lobby | Interactive menu with pages: pigeonholes, bell and lift open apps | 0 |
| Slow Train | Gouache countryside from a train window | Animated only | 1 |
| Rooftop Rain | Ink and watercolour city at night | Animated only | 1 |
| Paper Garden | Real cut paper, photographed | Animated gently, leaves react to the pointer | 1 or 2 |
| Linocut Woods | Two-colour block print | Animated: a fox passes by now and then | 1 |
| Star Atlas | Antique engraved sky chart | Animated, constellations answer the pointer | 1 |
| Riso Club | Risograph poster, loud and happy | Animated | 2 |
| Northern Lights | Keeps its moving sky and its thin time and date, which people love | Animated | Only the clock; new icons, plain Windows taskbar |
| Linen | Quiet still life in daylight | Still | 0 |
| Basalt | Dark stone, close up | Still | 0 or 1 |
