# Widget scripts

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
