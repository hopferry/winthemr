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

## Files
Put files in `assets/` and name them as `assets/picture.jpg`. Built-in things need no file:

| Reference | What |
| --- | --- |
| `builtin:shader/aurora` | A shader from `content/shaders` |
| `builtin:image/dunes` | A picture from `content/images` |
| `builtin:icon/files` | A launcher icon. Add `-light` or `-dark` for one without a tile |
| `builtin:sound/glass/notify` | One sound from a pack |
| `builtin:preview/theme/dunes` | A small gallery picture |

A `.winthemr` file is a zip of the folder. The rules it must follow are in [ARCHITECTURE.md](ARCHITECTURE.md#a-winthemr-file).

## Placing widgets
A widget holds on to an `anchor` (a corner, an edge or the centre). `x` and `y` are added to that place, so on the right and at the bottom they are usually negative. Try your theme at 1366 x 768 as well as 1920 x 1080, and leave the bottom 60 or so pixels to the taskbar.

Live text is described in [BINDINGS.md](BINDINGS.md), shaders in [`content/shaders`](../content/shaders/README.md), and cursors in [`content/cursors`](../content/cursors/README.md).

## Fonts
Use fonts that come with Windows 11, or put a font in `assets/` if its licence lets you share it. The built-in themes use Segoe UI Variable, Bahnschrift, Cascadia Mono, Georgia and Segoe Print.

## Adding to the built-in content
Everything in `content/` is written by small scripts, so shared parts stay the same everywhere:

```
node content/tools/themes.mjs       themes
node content/tools/widgets.mjs      widgets
node content/tools/wallpapers.mjs   wallpapers
node content/tools/docks.mjs        docks, taskbars and Start menus
node content/tools/cursors.mjs      cursor sets
node content/tools/icons.mjs        launcher icons
node content/tools/sounds.mjs       sound packs
node content/tools/images.mjs       pictures (needs Chrome)
node content/tools/previews.mjs     lock screens and gallery pictures (needs Chrome)
```

`cargo test -p winthemr-theme` then checks that everything loads, that nothing overlaps or leaves the screen at four sizes, that live text can be read, and that contrast is high enough. The `theme` workflow also draws every theme, widget and wallpaper on Windows; download its `preview-…` files and look before you share. Only add work that is your own.
