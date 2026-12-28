# Sounds, music and rules

One sentence runs it all: **when** something happens, **if** this is true, **do** that.

```json
"rules": [
  { "name": "Morning gull",
    "when": [{ "type": "system", "event": "unlock" }],
    "onlyIf": [{ "type": "between", "from": "06:00", "to": "10:00" }],
    "run": [{ "do": { "type": "sound", "sounds": ["builtin:sound/animals/gull-1", "builtin:sound/animals/gull-2"], "volume": 0.5, "vary": 0.05 } }],
    "chance": 0.5, "cooldown": 600 }
]
```

- `when`: one of these is enough. `onlyIf`: all must be true. `run`: every step, each `after` some seconds. With `pickOne` it is one step by chance.
- `chance` (0 to 1) lets a rule skip a turn; `cooldown` is the least time between two turns, in seconds.
- Several `sounds` in one step: one is picked by chance. `vary` changes its pitch a little, so a sound never gets old.
- `state.<name>` holds what `set` and `add` wrote. Rules can wait for it with `becomes`, and widgets can show it as `{state.<name>}`.
- `signal` lets one rule start another, also from a script or a scene.

Rules in a theme hear about Windows. Rules in a scene also hear about its characters; see [SCENES.md](SCENES.md).

## Events

| Event | When |
| --- | --- |
| `themeStart` | This theme appears, also after signing in |
| `themeChange` | You switch to this theme from another one |
| `signIn` | You sign in to Windows |
| `lock` | The PC is locked |
| `unlock` | The PC is unlocked |
| `sleep` | The PC goes to sleep |
| `wake` | The PC wakes up |
| `appOpen` | An app opens its first window |
| `appClose` | An app closes its last window |
| `windowFocus` | You switch to another window |
| `windowMinimize` | A window is minimised |
| `windowMaximize` | A window is maximised |
| `windowRestore` | A window comes back to its normal size |
| `startOpen` | The Start menu opens |
| `startClose` | The Start menu closes |
| `dockClick` | You click something in the dock |
| `dockHover` | The pointer reaches another dock icon |
| `widgetClick` | You click a widget |
| `volumeChange` | The volume changes |
| `chargerOn` | The charger is plugged in |
| `chargerOff` | The charger is unplugged |
| `batteryLow` | The battery falls to 20% |
| `batteryFull` | The battery is full |
| `networkOn` | The internet connection is back |
| `networkOff` | The internet connection is lost |
| `deviceOn` | A USB device or drive is connected |
| `deviceOff` | A USB device or drive is removed |
| `musicStart` | Music or video starts in an app |
| `musicStop` | Music or video stops |
| `trackChange` | The next song starts |
| `recycleBin` | The Recycle Bin is emptied |
| `idle` | Nobody touched the PC for five minutes |
| `idleEnd` | Somebody is back |
| `gameStart` | A game comes to the front |
| `gameEnd` | A game closes |
| `beat` | A beat in whatever is playing |

Also: `every` so many seconds, `at` a time, every `hour`, and a value that `becomes` something, such as `cpu.percent > 90`.

What Windows can't tell us:

- **Notifications.** Windows tells only store apps when one arrives. A sound pack covers it, because Windows plays that sound itself.
- **Bluetooth devices** do not count as devices here; USB devices and drives do.
- **Typed keys** are left out on purpose. WinThemr never watches the keyboard.
- A sound for `sleep` may be cut short, because the PC is already on its way.
- Store apps go by the name of their package, such as `WindowsCalculator`; others by their file, such as `notepad.exe`.

## Music

```json
"audio": {
  "volume": 0.7, "effects": 1, "musicVolume": 0.5,
  "whenOthersPlay": "pause", "muteInFullScreen": true, "quietFrom": "22:30", "quietTo": "07:00",
  "music": [{ "id": "evening", "name": "Evening", "tracks": ["builtin:music/seashell", "assets/mine.mp3"],
              "shuffle": true, "fade": 3, "gap": 10, "onlyIf": [{ "type": "between", "from": "18:00", "to": "23:00" }] }]
}
```

A playlist plays by itself while its `onlyIf` is true; with several, the first that fits wins. With `"auto": false` it waits for a rule (`{ "type": "music", "playlist": "evening", "command": "play" }`; also `stop` and `next`). A playlist with one track repeats it without a gap. That is how rain, waves and crickets work.

Files may be ogg, wav, mp3, m4a or flac. Ogg is best for loops: it repeats without a gap and works on every edition of Windows. The N editions and Windows Server need Microsoft's Media Feature Pack for the last three.

## Good manners

- When another app plays sound, our music pauses (`pause`), goes quiet (`lower`) or doesn't care (`off`).
- Nothing plays over a full-screen app or in quiet hours, and music stops while the PC is locked or the screen is off.
- The person has their own volume and mute, in the tray and the studio. A theme can't turn them up.
- The sound card is opened for the first sound and closed five seconds after the last.
- A rule can't lock the PC in the minute after unlocking or change the theme in the first ten seconds, and rules that keep setting each other off are held back.

## What comes with WinThemr

`builtin:sound/<set>/<name>` and `builtin:music/<name>`. Where each one comes from is in [CREDITS.md](../content/sounds/CREDITS.md); everything is CC0 or ours.

- **Interface sets**: wood, paper, glass, felt, brass, water, 8-bit, typewriter, toy, thumb-piano. Each has `click-1` to `click-3`, `hover`, `open`, `close`, `notify` and `error`, and some have more.
- **animals**, with several takes of most, and **chime** for the hour.
- **nature**: long loops for playlists.
- **Ready-made rules** in `content/rules`: a name, a description, `rules` and playlists. Switching a set on adds them to the theme; switching it off removes the rules and playlists of the same names.

### Making more

Everything is made by `content/tools/sounds`, on CI (the `sounds` workflow), because it needs ffmpeg and about a gigabyte of recordings:

1. `sources.json` names the recordings on archive.org. `fetch.py` checks that each item still says CC0 and downloads it.
2. `look.py` draws them and numbers the separate sounds, to choose without listening.
3. `recipe.json` says what is cut from where. `make.py` cuts, cleans, joins loops, evens out loudness, compresses and measures. Copy the `library` artifact over `content/`.

Clicks peak well below notifications, and every file is checked for clipping, clicks at its ends, clicks where it repeats, rumble and hiss. Numbers can't hear, though: listen before you ship a sound.
