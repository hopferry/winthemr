# Scenes in the browser

`stage.wasm` runs `winthemr_theme::stage::Play`: the same scene and rules as the engine. It imports nothing. After a change to `stage`, `scene.rs` or `rules.rs` run `scripts/check.sh crates/stage-wasm/build.sh` (needs the `wasm32-unknown-unknown` target) and commit the result; the scenes workflow checks that. Without room to build, push the change and take both files from the `stage-wasm` artifact of the workflow "Stage for the browser".

Exports: `memory`, `alloc(len) -> ptr`, `free(ptr, len)`, `call(ptr, len) -> u64`, which is `ptr << 32 | len` of the answer. Convert the result with `BigInt.asUintN(64, r)`. The caller frees its request and the answer. One instance holds one scene; make a second instance for a second one.

A request is JSON with a `call`. A mistake answers `{"error": "..."}`.

| `call` | Fields | Answer |
| --- | --- | --- |
| `create` | `scene`, `seed`, `memory` | The view at time 0, every actor at its set place |
| `advance` | `seconds`, `pointer: [x, y]` or null, `loudness` 0..1 | The view |
| `view` | | The view |
| `at` | `x`, `y` | What takes the pointer there, front to back: `uid`, `actor`, `cell`, `u`, `v` (place in the picture or cell, 0..1). Skip those with an empty pixel there |
| `hover` | `uid` or null | |
| `press` | `uid`, `x`, `y` | |
| `drag` | `x`, `y`, `slop` | Also once per frame while the hand holds still |
| `release` | `x`, `y` | |
| `cancel` | | Puts down what is held |
| `fire` | `what`, for example `{"type":"click","who":["duck"]}` | For "Try it" |
| `do` | `what`: any `Do` | For "Try it": the same as a rule with only this step, so texts are filled in, values change and other rules hear of it |
| `world` | `values: {"cpu.percent": 34}`, `clock: [year, month, day, hour, minute, second]` | Live values for rules and texts |

The view: `page`, `time`, `actors`, `sparks`, `quietFor` (seconds until something changes by itself, null = never), `state`, `events`.
- `actors`, back to front: `id`, `uid`, `actor` (number in the scene), `copy`, `x`, `y` (the **middle**), `width`, `height`, `rotation` in degrees around the middle, `opacity`, `mirrored`, `animation`, `cell`, `hover` 0..1 (for the glow), `bubble` (`text`, `x`, `y` = tip of the tail, `opacity`).
- `sparks`: `style`, `x`, `y`, `size`, `turn`, `opacity`, `color`.
- `events` since the last call: `rule`, `by`, `do`, `pitch`. These are for somebody else: sounds, music, actions, signals, changed values.

Page changes, parallax, bubbles' fading and the pop of new copies are already in the numbers. Weather, light and the background are drawn by the caller; for light see `stage/light.rs`.
