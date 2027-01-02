# Architecture

WinThemr is a few small parts that share one data model.

| Part | Path | Job |
| --- | --- | --- |
| Theme | `crates/theme` | Theme model, `.winthemr` files, validation, built-in content |
| System | `crates/system` | Changes Windows settings, takes restore points, puts everything back |
| Engine | `crates/engine` | Background process: wallpapers, widgets, dock, Start, mouse effects, hotkeys, window layouts and their films |
| Scenes | `crates/theme/src/stage`, `crates/stage-wasm` | Behaviour of living wallpapers, the same code in the engine and in the studio. [How it behaves](../crates/engine/src/scene/README.md) |
| Shell hook | `native/shellhook` | C++ DLL that restyles the real taskbar and Start menu, plus its loader |
| Studio | `apps/studio` | The editor (Tauri 2 + Svelte 5). Closed when not in use |
| Setup | `apps/setup` | Branded per-user installer and uninstaller |
| Content | `content` | Built-in themes, widgets, wallpapers, shaders, window moves, cursors, docks, sounds, music, rule sets |

`crates/theme/src/model.rs` and `ipc.rs` are the contract. Change them only additively, with a default.

## Files on the user's PC
- Program: `%LOCALAPPDATA%\Programs\WinThemr\` (`WinThemr.exe` studio, `winthemr-engine.exe`, `winthemr-hook.exe`, `winthemr_shell.dll`)
- Data: `%LOCALAPPDATA%\WinThemr\` with `library\<theme id>\theme.json` + `assets\`, `state.json`, `restore\`, `hook\style.json`, `logs\`
- `WINTHEMR_DATA` overrides the data folder (tests use this).

## A look is all there or not at all
Colours, pointers, icons and sounds are Windows settings and outlive the engine; wallpapers, widgets and the dock do not. So whenever the engine ends for good, the settings go too (`crates/engine/src/runtime/whole.rs`):

| What happens | What we do |
| --- | --- |
| A look is applied | The studio or setup makes the engine start with Windows, unless the person switched that off |
| Somebody signs in | A scheduled task of that person runs `winthemr-engine.exe signing-in` at once (`runtime/early.rs`). Programs under `Run` have to wait until the PC is quiet, which takes minutes on a slow one. The engine may be there before Explorer and waits for it. The task is there while a look is on or rests |
| Sign out, restart, power cut | A `RunOnce` entry runs `winthemr-engine.exe signed-in` at the next sign-in. It starts the engine, or puts the settings back if the engine does not start with Windows |
| *Quit* at the clock, `quit` | Settings go back first. The look is kept as `resting` in `state.json` and returns with the next automatic start |
| The engine crashes, or somebody ends it | `--watch`, a small second process, starts it again after a crash, and puts the settings back otherwise |
| Three bad starts in a row | The engine starts without the look and puts the settings back |
| Cut off while applying or putting back | The next start finishes the job |
| The studio goes away during a preview | The engine ends the preview with the connection |

`quit` over the pipe is different: setup uses it for updates, and starts the engine again itself.

## Day and night
A look with two sides is kept whole in `state.json`, next to the side that is on (`night`). `Theme::side` in `crates/theme/src/daynight.rs` makes the theme that is shown and applied, and `sun.rs` works out sunrise and sunset without a network. Whoever goes through `theme.wallpapers` to check or pack a theme must also go through `dayNight.other.wallpapers`, even when it is switched off.

`crates/engine/src/runtime/daynight.rs` waits for the next change and looks again after sleep, unlocking and a clock change. It never changes sides during a full-screen app, an edit or another apply. Somebody who switches light and dark by hand keeps that until the next change. The place comes from Windows' region and time zone, or from a city in `place.json` in the data folder. `WINTHEMR_TEST_CLOCK` names a file with a pretend time, for tests only.

## A `.winthemr` file
A zip: `theme.json`, `assets/...`, optional `preview.png`. Allowed assets: png jpg jpeg webp gif bmp mp4 webm mkv hlsl ttf otf wav cur ani ico svg. Anything else is rejected. Limits: 512 MB unpacked, 2,000 files, no absolute paths, `..`, links, drive letters, reserved device names or duplicate names. A theme never contains or runs a program.

What a theme from someone else may do is decided in one place, `crates/theme/src/safe.rs`, by lists of what is fine: open apps by name or app id, known folders, settings pages and web addresses, and switch to a theme by its id. `Store::look_at` takes everything else out of a shared file before anything shows it. The engine does the same again in `state::context` for every theme without the `mine` marker, and `actions::run` checks once more before it asks the person. A new kind of action, or a new place for one, belongs in `safe::actions`. Pointers and icons are checked part by part (`safe::sound_picture`), because Windows itself reads those.

## Theme crate API
`pack(dir, out)`, `unpack(file, dest) -> Theme`, `load_dir(dir) -> Theme`, `validate(&Theme) -> Vec<Problem>`, `resolve_color(&Theme, &str) -> Rgba`, `resolve_asset(root, &str) -> Asset`, `builtin::{themes, widgets, wallpapers, shaders, moves, cursor_sets, docks, sounds, rule_sets, asset_ids}`.

## System crate API
`capture() -> RestorePoint`, `apply(&Theme, root) -> Vec<String>` (warnings in plain words), `restore(&RestorePoint) -> Vec<String>`. The first capture ever is kept as `restore\original.json` and never overwritten. Only per-user settings; no admin rights.

## Shader wallpapers
A shader is one HLSL file with `float4 main(float2 uv : TEXCOORD0) : SV_Target`. The engine puts this in front of it:
```hlsl
cbuffer Frame : register(b0) {
  float2 Resolution; float Time; float Audio;   // Audio: 0..1 loudness
  float2 Mouse; float2 _pad;                    // Mouse: 0..1, y down
  float4 C0, C1, C2, C3;                        // theme colours
  float P0, P1, P2, P3, P4, P5, P6, P7;         // parameters
};
```
Parameters are declared as `// @param name default min max` in P0.. order. Shaders stay in the subset that also works in WebGL2 through macros (`float2`->`vec2`, `lerp`->`mix`, `frac`->`fract`, `saturate`), so the studio can preview them: no textures, no `mul`, no static arrays, float literals with a decimal point.

## Shell hook
`winthemr-hook.exe attach|reload|detach|status` loads `winthemr_shell.dll` into `explorer.exe` and `StartMenuExperienceHost.exe` only. Styles come from `hook\style.json`: `{ "taskbar": Taskbar, "start": StartMenu, "palette": {...} }` with colours already resolved to `#RRGGBBAA`. `detach` restores the stock look without restarting Explorer. If Explorer crashes twice within two minutes of attaching, the hook writes `hook\disabled` with the reason and refuses to attach until that file is removed.

`dll/hover.cpp` lets pictures grow under the pointer and turns the wheel into volume; the sums are in `core/swell.cpp`, where they can be tested. It draws only while something moves, and every picture loses its transform as soon as it is at its normal size. Layouts are made for a bar 48 high along the top or bottom. On any other bar the hook changes colours and icons only, and the engine asks it to look again when the bar changes shape.

## Budgets
Engine, still wallpaper and 5 widgets: under 1% CPU and 80 MB private memory. Animated wallpaper: under 200 MB. Nothing renders unless something changed; animations stop when covered, in full screen, on lock, and slow down on battery.
