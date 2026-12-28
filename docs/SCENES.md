# Living wallpapers

A scene is a stage with actors on it. It can be **still**, **animated**, **interactive**, or both animated and interactive. `interactive: false` keeps all movement but ignores the pointer.

The whole idea fits in one sentence: **when** something happens, **if** this is true, **do** that. The same sentence runs sounds and music anywhere in Windows. The full list of words is in [`scene.rs`](../crates/theme/src/scene.rs).

```json
{ "type": "scene", "background": "assets/pond.png", "interactive": true,
  "zones": [{ "id": "grass", "points": [[100,700],[1800,700],[1800,980],[100,980]] }],
  "actors": [{ "id": "duck", "x": 600, "y": 820, "width": 96, "height": 96,
    "look": { "type": "sprite", "asset": "assets/duck.png", "columns": 4, "rows": 3,
      "animations": { "idle": { "frames": [4,5], "fps": 2 }, "walk": { "frames": [0,1,2,3], "fps": 8 }, "held": { "frames": [9] } } },
    "moves": [{ "type": "wander", "zone": "grass" }],
    "grab": { "zone": "grass", "gravity": true } }],
  "rules": [{ "name": "Quack", "when": [{ "type": "click", "actor": "duck" }],
    "run": [{ "do": { "type": "sound", "sounds": ["builtin:sound/animals/duck-1", "builtin:sound/animals/duck-2"], "vary": 0.1 } },
            { "do": { "type": "burst", "actor": "duck", "style": "hearts" } }] }] }
```

## Behaviour the engine must keep
- Desktop icons, right click and drag-select keep working. Only an actor that can be clicked, hovered or grabbed takes the pointer, and only on its visible pixels.
- Nothing is recorded: no keys, no pointer history.
- An animated scene follows the theme's frame-rate limit, and stops completely when covered, locked or in full screen. A scene with nothing moving costs nothing.
- Pages, tiles and rules are enough to build a console-style home screen without a script.
- Missing pictures, unknown zones or a broken rule never stop the scene; they are reported in the studio.
- `Open` actions from a shared theme ask first, as everywhere.

## Sounds and music
`Theme.rules` plays things for events in Windows (an app opens, a window is minimised, the charger is plugged in, 6 o'clock). `Theme.audio` holds playlists, volume, quiet hours and what to do when other apps play. Assets may be wav, ogg, mp3, m4a or flac. Playing a sound for typed keys is left out on purpose: it would need WinThemr to watch the keyboard.

## One file
Everything a theme uses (scene, sprites, icons, fonts, sounds, music, cursors) is inside its `.winthemr` file.
