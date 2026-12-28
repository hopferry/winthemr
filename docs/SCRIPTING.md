# Scripts

For widgets, and further down for [living wallpapers](#scenes).

## Widgets

Most widgets need no script: [bindings](BINDINGS.md) already show live values. A script helps when a widget has to decide or remember something. Scripts are written in [Rhai](https://rhai.rs/book/), a small language that looks like JavaScript.

```rust
fn start() { this.cups = 0; }                 // once, when the widget appears
fn tick()  { set("hot", get("cpu.percent") > 80.0); }   // every second
fn click(layer) {                             // a layer without its own click action
    if layer == "cup" { this.cups += 1; set("label", `${this.cups} cups`); }
}
```

All three functions are optional. `this` is a map that is kept while the widget is on screen. Leave out `tick` when you do not need it: a widget without it sleeps.

`set` changes a widget setting, and layers show settings with `{prop.label}`, also in `visible` and in gauges. That is how a script draws.

| Function | What it does | Permission |
| --- | --- | --- |
| `get("cpu.percent")` | A live value, or `()` when unknown | |
| `text("{ram.used:size} used")` | A finished text, with every format from bindings | |
| `prop("label")`, `set("label", value)` | Read and change a widget setting | |
| `fetch(url, "got")` | Loads a web address, then calls `got(body)`. `body` is empty when it failed | `network` |
| `media("playPause")` | Same commands as the media click action | `media` |
| `open("https://...")` | Opens something | `launch` |
| `copy("text")` | Puts text on the clipboard | `clipboard` |

Write source names as plain strings. WinThemr reads them from the script to know what to measure.

## Limits

- A script cannot read files, start programs or load other code.
- Permissions are listed in the widget's `permissions`. For a theme from somebody else, WinThemr asks before it grants them.
- One call may take 40 ms and 300,000 steps. After three failures in a row the script is switched off; the reason is in `%LOCALAPPDATA%\WinThemr\logs\engine.log`.
- A widget may `fetch` once every 10 seconds, and gets at most 1 MB.

## Scenes

Rules do most things a scene needs; see [Scenes](SCENES.md). A script is for what they cannot say, such as a game with a score. It goes in the scene's `script`, with the same language, limits and permissions as above.

```rust
fn click(who) {                       // an actor's id
    if who != "duck" { return; }
    set("quacks", prop("quacks") + 1);          // {state.quacks} in texts and rules
    let duck = actor("duck");
    if duck.x > 900 { move_to("duck", 200, duck.y, 2.0); }
    if prop("quacks") % 10 == 0 { say("duck", "Enough!"); signal("angryDuck"); }
}
fn event(kind, who, what) {
    if kind == "dropped" && "pond" in what { play(who, "happy"); burst(who, "splash"); }
}
fn tick() { }                         // every second; leave it out when not needed
```

Write the names of actors that should take clicks as plain strings somewhere in the script, as `"duck"` here.

`kind` is one of `doubleClick`, `hoverStart`, `hoverEnd`, `grabbed`, `dropped` (`what` = list of everything below it: zones, actors, tags), `landed`, `meets` (`what` = the other one), `enters` (`what` = the zone), `pageOpened` (`what` = the page), `signal` (`what` = its name, from a rule). `meets`, `enters` and `doubleClick` come only for actors that a rule names with that trigger.

| Function | What it does |
| --- | --- |
| `prop("quacks")`, `set("quacks", 3)` | Read and change the scene's `state` |
| `actor("duck")` | `x`, `y`, `width`, `height`, `id`, `animation`, `left` (looks left), `held`, `hovered`; `()` when it is not on the open page |
| `actors("bird")` | A list with every actor and copy that has this id or tag |
| `pointer()` | `x` and `y` on the stage, or `()` |
| `play(actor, "sit")` | Plays an animation; `""` = automatic again |
| `move_to(actor, x, y, seconds)` | Glides there |
| `say(actor, text)`, `burst(actor, "hearts")` | Speech bubble, burst |
| `show(actor)`, `hide(actor)` | |
| `add(actor)`, `remove(actor)` | One more copy, at most 20 together; takes them away |
| `page()`, `open_page("menu")` | The open page; opens another |
| `signal("angryDuck")` | Sets off rules that wait for this signal, for example with a sound |

An actor's name means what it means in rules: an id or a tag, and after a click on one of several copies only that copy. A script may ask for 100 things per call, and sees the stage as it was when the call began.
