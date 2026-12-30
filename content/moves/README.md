# Moves: how windows open and close

Each file is a small pixel shader. It gets a picture of a window and says, for every point on the screen, which point of that picture to show. The engine plays it when a window of another app opens, closes, is minimised or comes back; the studio plays the same file through WebGL2.

```hlsl
// Pop: grows out of a small copy of itself.     name and one sentence, shown to people
// @reach 0.3        how far it goes past the window, in window sizes (default 0.1)
// @seconds 0.45     what suits it best (0.35)
// @curve spring     smooth, snappy, spring, bounce or linear (smooth)
// @from down        the side it comes from when people do not choose (down)
// @target taskbar   only when it ends in the taskbar
float4 move(float2 uv) {
  float k = max(lerp(0.85 - Strength * 0.75, 1.0, T), 0.02);
  return Win(Origin + (uv - Origin) / k) * saturate(T * 2.5);
}
```

`uv` is 0..1 inside the window's place, y down, and goes past that outside it. The answer is a premultiplied colour.

| Name | What it is |
| --- | --- |
| `T` | 0 = gone, 1 = there. Goes a little past 1 with `spring`. Closing runs it backwards |
| `Strength` | 0..1, chosen by people |
| `From` | direction it comes from, such as `(0, 1)` for below |
| `Origin` | the point it grows from, in `uv` |
| `Target` | its place in the taskbar, in `uv` |
| `Size` | the window in pixels |
| `C0`, `C1` | the two accent colours |
| `Win(uv)` | the window there, with its round corners and shadow |
| `Hash(p)`, `Noise(p)` | chance, 0..1; different for every window |

**At `T = 1` it must be exactly `Win(uv)`**, or the real window jumps when it takes over. The rules for wallpaper shaders in `content/shaders/README.md` count here too, because every file has to work in both places.
