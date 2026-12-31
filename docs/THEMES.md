# Making themes

A theme is one `theme.json` plus the pictures, sounds and shaders it uses. You never have to write it by hand: the studio does that. This page is for people who like to look under the hood.

## The file
Every field is in [`crates/theme/src/model.rs`](../crates/theme/src/model.rs), with a comment. All of them have a default, so the smallest theme that works is:

```json
{
  "meta": { "id": "my-theme", "name": "My Theme" },
  "palette": { "accent": "#3DF0A6", "bg": "#0A1230", "text": "#F2F6FF" },
  "wallpapers": [{ "source": { "type": "shader", "asset": "builtin:shader/aurora" } }]
}
```

Anything about Windows that you leave out stays as it is on the user's PC.

## Colours
Write `#RRGGBB`, `#RRGGBBAA`, or `$name` for a colour from the palette. Use the names `accent`, `accent2`, `bg`, `surface`, `text` and `muted`, and widgets from other people will fit right in. Add your own names if you need more. `bg` should be close to the main colour of the wallpaper, because text without a card is checked against it.

## Day and night
One look can have two sides. The theme itself is one of them, and `dayNight.other` holds only what is different on the other.

```json
"dayNight": {
  "on": true, "when": "sun", "dayFrom": "07:00", "nightFrom": "20:00", "main": "day", "windows": true,
  "other": { "palette": { "bg": "#0D1117", "text": "#F2F7FA" }, "wallpapers": [], "dim": 0.35 }
}
```

- `when` is `sun` or `times`. With `sun`, the set times are used on a PC that doesn't know where it is. A theme never says where: that belongs to the PC.
- `main` says which side the theme itself is. An older WinThemr shows only that one.
- An empty `wallpapers` keeps the same ones. `dim` puts black over them, from 0 to 1. Each wallpaper also has a `dim` of its own.
- With `windows`, Windows' light and dark mode follows `bg` on each side.
- Only colours and wallpapers can differ. If a panel needs two colours, give its colour a name in both palettes.

## Files
Put files in `assets/` and name them as `assets/picture.jpg`. Built-in things need no file:

| Reference | What |
| --- | --- |
| `builtin:shader/aurora` | A shader from `content/shaders` |
| `builtin:image/linen/wallpaper` | A picture from `content/images` |
| `builtin:icon/files` | The picture of a role from the theme's icon pack, or a plain one without a pack |
| `builtin:iconpack/<id>/<role>` | One picture of an icon pack |
| `builtin:sound/glass/notify` | One sound from a pack |
| `builtin:preview/theme/linen` | A small gallery picture |

A `.winthemr` file is a zip of the folder. The rules it must follow are in [ARCHITECTURE.md](ARCHITECTURE.md#a-winthemr-file).

## Icon packs
`icons.pack` gives apps new pictures on the taskbar, in the dock and Start (Windows' own or ours), in shortcut widgets and on the desktop. Each place can be switched off.

```json
"icons": { "pack": { "builtin": "builtin:iconpack/<id>", "files": { "browser": "assets/web.png", "spotify.exe": "assets/record.png" } } }
```

- A key in `files` is a role from [ART.md](ART.md#taskbar-and-icons) or a program. Pictures are square, transparent PNG files of 256 pixels.
- A program wins over its role, and `files` win over the built-in pack. Which app has which role is listed in [`iconpack.rs`](../crates/theme/src/iconpack.rs); missing ones are welcome.
- The taskbar's own buttons are roles too: `start`, `search`, `taskView` and `widgets`. A pack without one of the newer pictures borrows the nearest it has, see `STAND_INS` there.
- In the studio, **Icons** lists every place, every kind of app and every app on the PC, and turns any picture you pick into the right kind of file.
- Apps the pack does not know keep their own icon. With `"keepUnknown": false` they get `other`.
- On the desktop this covers shortcuts, folders, This PC and the Recycle Bin. Shortcuts to web addresses and those that belong to everybody on the PC stay as they are: Windows refreshes the first only at sign-in, and the second need an administrator. Everything goes back exactly.

To open the browser somebody has chosen in Windows, use `{"type": "open", "target": "browser:"}`.

## A taskbar that answers
`"taskbar": { "magnify": 1.4, "wheel": "volume" }` lets icons grow under the pointer, up to 1.6 times, and turns the volume with the mouse wheel. Both also work on Windows' own taskbar, without `styled`. Icons never grow past the bar or into their neighbours, so at a large `iconSize` there is little room. Nothing grows for touch, when animations are off in Windows, or on a bar that is small or at the side of the screen. Such a bar only takes colours and icons.

## Windows that move
`arrange` says how the windows of other apps stand and move. Everything is optional; without it Windows does what it always did.

```json
"arrange": {
  "layout": "main", "gap": 12, "margin": 16, "mainShare": 60,
  "travel": "spring", "travelSeconds": 0.5,
  "open": { "effect": "jelly", "seconds": 0.9, "strength": 0.6, "curve": "linear" },
  "close": { "effect": "burn", "seconds": 0.8, "from": "pointer" },
  "keepFree": ["spotify"]
}
```

- Layouts: `free` (as people put them), `columns`, `rows`, `grid`, `main`, `centre`, `spiral`, `single`. A layout moves the windows people have open, so only use one if your theme is about that.
- `open`, `close`, `minimise` and `restore` each take an effect: `windows` (Windows' own), `snap` (at once) or a file in [`content/moves`](../content/moves/README.md).
- Hotkeys can run `{"type": "system", "command": "nextLayout"}`, and `nextWindow`, `previousWindow`, `swapWindow`, `makeMain`, `freeWindow`, `widerMain` and `narrowerMain`.
- Corners are `windows.corners`. Windows offers three shapes and no radius in between.
- To play a closing window, the engine keeps one picture of the window in front, in memory only. Windows that forbid pictures of themselves just close. People who turned animations off in Windows see none.

## Placing widgets
A widget holds on to an `anchor` (a corner, an edge or the centre). `x` and `y` are added to that place, so on the right and at the bottom they are usually negative. Try your theme at 1366 x 768 as well as 1920 x 1080, and leave the bottom 60 or so pixels to the taskbar.

Live text is described in [BINDINGS.md](BINDINGS.md), shaders in [`content/shaders`](../content/shaders/README.md), and cursors in [`content/cursors`](../content/cursors/README.md).

## Fonts
Three kinds work anywhere a font name is asked for: fonts that come with Windows 11, the built-in ones below by their family name, and files you put in `assets/` if their licence lets you share them.

| Family | Weights | Character | At home in |
| --- | --- | --- | --- |
| Averia Serif Libre | 300, 400, 700, italic | The average of hundreds of serifs: soft edges, like ink on paper | Paper Garden, Tide Pool, long text |
| IM FELL Double Pica | 400, italic | A 17th-century type, with every dent of the original metal | Star Atlas |
| Grenze Gotisch | 100 to 900 | Half blackletter, half roman, as if cut with a knife | Linocut Woods |
| Shrikhand | 400 | Fat, happy sign painting | Riso Club |
| League Gothic | 400 | The narrow poster face of 1903 | Posters, headlines |
| Antonio | 100 to 700 | Tall and narrow with even figures | Clocks, Basalt |
| B612 | 400, 700, italic | Drawn for aircraft cockpits; even figures | Meters, dials, small numbers |
| Zilla Slab | 300 to 700 | A friendly slab | Calendars, tickets |
| Cutive Mono | 400 | An office typewriter with a light touch | Labels, letters |
| Jersey 15 | 400 | Pixels from sports shirts, easy to read | Pocket Harbour |
| Grand Hotel | 400 | One flowing line of sign lettering | Signs, names |
| Federo | 400 | Pen-drawn grotesque from 1909 | Grand Hotel |
| Mynerve | 400 | Neat, real handwriting | Notes |
| Hammersmith One | 400 | The tradition of British railway signs | Slow Train |
| Londrina Solid | 100, 300, 400, 900 | Street lettering that looks cut out with scissors | Toy Shelf |

All are under the SIL Open Font License, unchanged from [google/fonts](https://github.com/google/fonts), each with its licence in `content/fonts/<name>/OFL.txt`. Characters a font lacks, such as Cyrillic in most of them, come from Segoe UI. Set `tabular` on a clock with seconds, so it does not wobble.

## Adding to the built-in content
Everything in `content/` is written by small scripts, so shared parts stay the same everywhere:

```
node content/tools/worlds.mjs       themes made of one painted world, and their wallpapers
node content/tools/living.mjs       themes whose world is a living scene, and their wallpapers
node content/tools/widgets.mjs      widgets
node content/tools/wallpapers.mjs   wallpapers
node content/tools/docks.mjs        docks, taskbars and Start menus
node content/tools/cursors.mjs      cursor sets
content/tools/sounds                sounds, sound packs and music (see SOUNDS.md)
art/tools, art/build.sh             painted pictures and icon packs (see ART.md)
node content/tools/previews.mjs     lock screens and gallery pictures (needs Chrome)
```

`cargo test -p winthemr-theme` then checks that everything loads, that nothing overlaps or leaves the screen at four sizes, that live text can be read, and that contrast is high enough. The `theme` workflow also draws every theme, widget and wallpaper on Windows; download its `preview-…` files and look before you share. Only add work that is your own.
