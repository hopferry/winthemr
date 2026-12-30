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

## A `.winthemr` file
A zip: `theme.json`, `assets/...`, optional `preview.png`. Allowed assets: png jpg jpeg webp gif bmp mp4 webm mkv hlsl ttf otf wav cur ani ico svg. Anything else is rejected. Limits: 512 MB unpacked, 2,000 files, no absolute paths, `..`, links, drive letters, reserved device names or duplicate names. A theme never contains or runs a program.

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

## Budgets
Engine, still wallpaper and 5 widgets: under 1% CPU and 80 MB private memory. Animated wallpaper: under 200 MB. Nothing renders unless something changed; animations stop when covered, in full screen, on lock, and slow down on battery.
