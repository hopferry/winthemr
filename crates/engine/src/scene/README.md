# Living wallpapers in the engine

| Part | Where | Job |
| --- | --- | --- |
| Stage | `crates/theme/src/stage` | Positions, behaviour, animation choice, pages, the pointer. Pure, no Windows |
| Rules | `crates/theme/src/rules.rs` | When, if, do |
| Play | `crates/theme/src/stage/play.rs` | Stage and rules together. The engine and the studio run exactly this |
| Browser | `crates/stage-wasm` | The same Play for the studio, as WebAssembly |
| Engine | here | Pictures, drawing, input on the desktop, scripts, memory |

## Behaviour

Time moves in steps of 1/60 s. The same seed and input give the same scene at any frame rate. All distances are stage units.

**Standing.** `x`, `y` is the middle of the bottom edge. Pictures are drawn facing right; `flip` mirrors one that was painted facing left. Sprites and pictures turn round when they walk the other way, layers never do.

**Moves** combine. Of the ones that walk, the first that applies wins: flee, follow, path, wander. Drift, loops, look and dance come on top.
- Walking speeds up and slows down over about 0.12 s and slows before it arrives. Before walking the other way an animal turns and waits 0.22 s.
- Wander picks places it can reach in a straight line, about a third of the zone away, rather sideways than up or down and not on top of others. It rests for `rest` to twice `rest` seconds, sometimes looks round, and waits while the pointer is over it. Without a zone it stays near its start.
- Follow stops at `distance` and starts again when the target is 12% + 10 units further. Flee starts at `distance` and stops at 1.3 times that. Both stay inside the actor's zone, or on the stage.
- Path walks from where the actor stands to the first point. Corners are rounded, ends are exact.
- Drift leaves the stage completely before it comes back on the other side.
- Loop: `float`, `bounce`, `orbit` and `shake` move by `amount` units, `sway` leans by `amount` degrees around the feet, `spin` turns once in `seconds`, `pulse` grows by `amount` percent. `shake` lasts 0.5 s, once in `seconds`. Copies run out of step.
- Look with `amount` 0 turns towards the pointer (painted facing right); otherwise it shifts by up to `amount`.
- Dance hops by up to `amount` with the loudness.

**Pointer.** Moving more than 4 DIPs or holding for 0.22 s picks up; anything shorter is a click. A second click within 0.4 s is a double click, but only where a rule wants one. Grabbed things dangle by up to 16 degrees.
- With `gravity`: held 16% of its height above the ground. It falls with 2.4 stage heights/s², onto the place where it was let go inside its zone, onto the zone's edge below it, or without a zone onto the ground it stood on. `bounce` is the speed it keeps.
- Without `gravity`: a throw glides to a stop within about a second.
- `throw` uses the hand's speed over the last 0.09 s. Nothing leaves the stage sideways.
- Outside its zone it goes back to where it was picked up, in 0.25 to 0.8 s.
- `Dropped` comes when it is let go; `on` holds everything below: zones, actors and their tags. `Landed` comes when it first touches the ground or stops gliding.

**Animations** by themselves, first match wins: `held`, one a rule plays, `land` (once), `happy` (after a click), the hover animation, `walk`, `sleep`, `idle`. Missing ones fall back to `idle`, then to the first one. Walking feet keep pace with the real speed. A rule's animation stops its walking; one that repeats plays until it is picked up or a rule plays another one or `""`. With `"then": "idle"` the choice is automatic again.
Animals with `sleep` doze off after 2.5 to 6 minutes without company, between 22:00 and 6:00 after 20 to 60 seconds. They wake up by themselves, or when touched.

**Names in rules** mean an id or a tag. If the actor that set the rule off fits the name, only that copy is meant, otherwise all of them. `this`, or no name, is always the one that set it off.

**Pages** change in 0.45 s and take no clicks meanwhile. `next` and `previous` work as page names. Actors on other pages wait.

**Speech** fades over 0.18 s. A new one replaces the old one. **Copies** pop in over 0.35 s and leave in 0.22 s.

**Light** is one colour with its transparency over the whole stage, blended in a straight line between entries, also over midnight.

**Switches.** `animated` off: no moves, no weather, no idle or sleep pictures; what the pointer or a rule starts still plays. `interactive` off: the pointer does nothing, not even parallax.

**Limits.** 500 actors, 600 copies in all, 200 per actor, 400 burst parts, 240 characters per speech bubble. Everything beyond is left out.

## In the engine

`Theatre` (`mod.rs`) belongs to `wallpaper/` and keeps one `Show` per scene; monitors with the same scene share it. A frame: `Hand` looks at the pointer, every visible `Show` moves on, then each `SceneWall` draws its monitor.

**Rules** run in `crate::rules` through a `RuleSet`, which also plays sounds and runs actions. The stage carries out the rest.

**Drawing** (`wall.rs`). Every actor gets a mark: its area and what it looks like. Areas whose mark changed are drawn again, up to 8 of them; from 60% of the screen on, or with weather, everything is. Light and glass lie over that. `Next::Never` when nothing will change.

**Pictures** (`art.rs`) are decoded once, at the size they have on screen, with an empty pixel around every cell and a coarse map of visible places for the pointer; gaps enclosed on all four sides count as visible. 32 million pixels per scene at most. With `pixelated`, one stage unit becomes a whole number of pixels if that is at most 1.34 times too large.

**The pointer** (`hand.rs`). The wallpaper lies behind the icons and gets no input, and there is no system-wide hook. Raw input wakes us once when the mouse moves; from then on we look once per frame until it rests, or eight times a second while it is over other windows. Over a visible place of something that reacts, a 24 DIP invisible window lies under the pointer, right above the desktop and below all other windows. It is not there over a desktop icon, while any button is down, or before we know where the icons are. A right click on it is handed on to the desktop. Touch and pen reach the desktop, not the actors.

**Memory** (`memory.rs`) is `%LOCALAPPDATA%\WinThemr\scenes\<theme>.json`, written at most every five seconds.

**In the studio's live preview** a changed scene is built anew, and everybody whose place, zone and moves are the same goes on from where they were.

Tests: `cargo test -p winthemr-theme`, and `scripts/ci/scenes.ps1` with a real mouse on a real desktop.
