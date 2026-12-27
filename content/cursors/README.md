# Cursor sets

One JSON file per set. Everything is drawn on a **32 x 32** canvas, so one drawing gives sharp cursors from 32 to 256 pixels. `content/tools/cursors.mjs` writes the built-in sets; run it after changing a shape there.

To rasterise a set, use `winthemr_theme::cursor`: `CursorArt::draw(role, inks)` handles paths, colours, rotation and animation, and returns plain shapes per frame. To show one in a page, copy `content/tools/preview/cursor-svg.mjs`.

```json
{
  "id": "nimbus", "name": "Nimbus", "description": "Soft and round.",
  "fill": "#FFFFFF", "outline": "#1B1D2E", "accent": "#7C5CFF",
  "roles": {
    "Arrow": {
      "hotspot": [4.6, 3.8],
      "shapes": [{ "d": "M4 3L4 25L10 20Z", "fill": "fill", "stroke": "outline", "width": 2 }]
    }
  }
}
```

## Set
`fill`, `outline` and `accent` are the set's own colours. A theme can replace `fill` and `outline`; `accent` then stays, unless the caller passes one.

`roles` uses the Windows names: Arrow, Hand, IBeam, Wait, AppStarting, Cross, SizeNS, SizeWE, SizeNWSE, SizeNESW, SizeAll, No, Help, UpArrow, NWPen. Built-in sets draw all 15.

## Role
| Field | Meaning |
| --- | --- |
| `hotspot` | The point that clicks, `[x, y]` on the canvas |
| `shapes` | Drawn in order, first at the bottom |
| `rotate` | Turns the whole drawing around (16, 16), in degrees clockwise. The hotspot turns too |
| `frames`, `ms` | Animated cursor: number of frames and milliseconds for each |

## Shape
| Field | Meaning |
| --- | --- |
| `d` | SVG path data: M L H V C S Q T Z, absolute or relative. No arcs |
| `circle` | `[x, y, radius]`, instead of `d` |
| `fill`, `stroke` | `fill`, `outline`, `accent`, or a fixed `#RRGGBB`. Left out means none |
| `width` | Stroke width, centred on the path. Caps and joins are round |
| `opacity` | 0..1 |
| `rotate`, `origin` | Turns the shape around `origin` (default: the circle's centre, or the middle of the canvas) |
| `animate` | See below |

Fill uses the non-zero rule and is painted before the stroke.

## Animate
With `t` running 0..1 over the frames, plus `phase`: `spin` turns by that many degrees at an even speed. `scale`, `shift` and `opacity` go to the given value and back along `0.5 - 0.5 * cos(2 * pi * t)`. Every loop is seamless as long as `spin` lands on a look-alike position.
