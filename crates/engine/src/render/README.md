# render: windows, drawing and the frame loop

Everything runs on one UI thread with one graphics device (D3D11 + Direct2D + DirectWrite + DirectComposition, WARP when there is no graphics card). The loop sleeps until Windows, a worker thread or a component's own deadline needs it.

## Registering a component
`crates/engine/src/extras.rs` belongs to the extras part. Declare modules there and return them:
```rust
#[path = "dock/mod.rs"] pub mod dock;
pub fn components() -> Vec<Box<dyn Component>> { vec![Box::new(dock::Dock::default())] }
```
`main.rs` does `use extras::*`, so `crate::dock` resolves everywhere. Names must be unique: `wallpaper` and `widgets` are taken.

## Component
| Method | When |
| --- | --- |
| `start` | once, before the first `apply` |
| `apply` | new theme, monitors, scale or graphics device. Rebuild windows from `cx.theme`; drop them if the feature is off |
| `on_window` | input for a window you made with `cx.create_window` |
| `on_system` | Explorer restarted, power, lock, focus, hotkey, tray, colours (`SystemEvent`) |
| `on_command` | things between components (`Command`), for example `ToggleStart`, `ApplyTheme` |
| `on_message` | what a worker thread sent with `cx.poster.to("name", value)` |
| `frame` | after `apply`, after `cx.redraw()`, or when your `Wake` is due. Draw what changed, return the next `Wake` |
| `stop` | put everything back, drop windows |
| `costs` | drawing time per widget, only if you hold several |
| `preview` | draw yourself into a theme preview picture (gallery thumbnails). Uses only the painter and `p.theme` |

`Wake`: `Idle` (nothing to do), `At(instant)`, `Frame` (ambient animation at the theme's fps limit), `Smooth` (60 fps, only while something follows the user). Return `Idle` as soon as nothing moves. `cx.hidden(monitor)` says nobody can see that desktop.

Rules: never block, never sleep, never keep a timer of your own. Errors returned from `apply` are logged and stay inside your component. After device loss `apply` runs again with a new `cx.gfx`: do not keep bitmaps across `apply`.

## Windows
```rust
let win = cx.create_window(&WindowOptions { name: "WinThemr Dock", rect, z: Z::Top, ..Default::default() })?;
win.show();                                   // never steals focus
win.paint(&cx.theme, None, |p| { ... })?;     // everything
win.paint(&cx.theme, Some(dirty), |p| { ... })?; // only this part; the rest stays
```
`rect` is physical pixels, everything inside `paint` is DIPs (`win.scale()`). The window keeps its picture until the next `paint`; the area starts transparent. `z`: `Desktop` (above icons, below windows, follows Win+D), `Normal`, `Top`. `click_through`, `focusable` (takes keyboard input), `parent`. `set_opacity` and `set_offset` are done by the compositor and cost almost nothing: use them for fades and slides instead of repainting. The mouse is captured between button down and up.

## Painter
- Shapes: `Shape::{Rect, Round, Ellipse, Path}` with `fill(&shape, &Fill)`, `fill_color`, `stroke`, `panel` (background + border + shadow), `line`, `arc`, `polyline`, `path`.
- `Fill::Glass` shows the blurred wallpaper behind that exact screen position. Repaint when `cx.gfx.backdrops.version()` changes.
- Text: `text` (one line, ellipsis), `text_wrapped`, `text_size`, `icon("E774", rect, color)` for Segoe Fluent Icons.
- Pictures: `image(asset_ref, rect, fit, radius, tint)` (cached, SVG too), `bitmap(&bitmap, ...)` with `gfx.bitmap_from_bgra(w, h, premultiplied)` for shell icons.
- Groups: `with_transform`, `with_spin`, `with_offset`, `with_opacity`, `with_clip`, `with_shadow`, `with_hue`.
- Colours: `p.theme.color("$accent")`, `with_alpha`, `mix`. Gradient angles are CSS degrees: 0 up, 90 right, 180 down.
- `curve::{ease_out, back_out}` and `curve::Tween`.

## Actions
Clicks and hotkeys go through `cx.run(&action)`. The runtime asks the user before a shared theme opens something. `System { command: "startMenu" }` becomes `Command::ToggleStart` when `start.mode` is `replacement`. `cx.host_window` owns `RegisterHotKey`; ids 1..99 are the runtime's, use 100 and up. `SystemEvent::Hotkey(id)` goes to every component.
