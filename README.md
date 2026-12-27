<div align="center">

<img src="assets/brand/logo.svg" width="120" alt="Drip, the WinThemr mascot: a smiling drop of paint">

# WinThemr

### Make Windows yours.

Moving wallpapers, living widgets, a taskbar with taste, docks, Start menus, cursors, sounds.<br>
One app, one click to apply, one file to share, one click to go back.

[![App](https://github.com/hopferry/winthemr/actions/workflows/app.yml/badge.svg)](https://github.com/hopferry/winthemr/actions/workflows/app.yml)
[![Licence: GPL-3.0](https://img.shields.io/badge/licence-GPL--3.0-7C5CFF)](LICENSE)
![Windows 11](https://img.shields.io/badge/Windows%2011-24H2%20and%20newer-22D3EE)

**[Download](https://github.com/hopferry/winthemr/releases)** · [Gallery](#pick-a-world) · [Features](#what-you-can-change) · [Share a theme](#share-your-desktop-as-one-file) · [Is it safe?](#is-it-safe) · [Build it](#build-it-yourself)

</div>

> [!NOTE]
> WinThemr is in early testing. If the download page is empty, the first test version isn't out yet. Watch this repository to hear when it is.

| | |
| --- | --- |
| ![Night Drive: a neon sun over a pink grid, a glowing clock and an outlined taskbar](docs/media/desktop-night-drive.png) | ![Dunes: soft desert hills, a large serif clock and a taskbar split into cream pills](docs/media/desktop-dunes.png) |

<div align="center"><sub>Real screenshots from an automated test PC. That is the actual Windows taskbar.</sub></div>

## Pick a world

Fourteen complete looks come built in. Each has its own wallpaper, widgets, colours and character.

| | | |
| --- | --- | --- |
| ![Northern Lights](content/images/preview/theme/northern-lights.jpg)<br>**Northern Lights**<br>Thin type and clear glass under a moving sky. | ![Late Shift](content/images/preview/theme/late-shift.jpg)<br>**Late Shift**<br>Rain on the window, a record on, nowhere to be. | ![Paper Hills](content/images/preview/theme/paper-hills.jpg)<br>**Paper Hills**<br>Cut paper, warm light and a dock in reach. |
| ![Bubblegum](content/images/preview/theme/bubblegum.jpg)<br>**Bubblegum**<br>Plump clouds, soft corners and a cat with no job. | ![Pixel Parlor](content/images/preview/theme/pixel-parlor.jpg)<br>**Pixel Parlor**<br>Level 1. You have mail and three lives. | ![Mission Control](content/images/preview/theme/mission-control.jpg)<br>**Mission Control**<br>All systems nominal. Snacks on deck two. |
| ![Abyss](content/images/preview/theme/abyss.jpg)<br>**Abyss**<br>Round, slow and lit from above. | ![Form & Colour](content/images/preview/theme/form-and-colour.jpg)<br>**Form & Colour**<br>Circles, squares and a very firm grid. | ![Midnight Library](content/images/preview/theme/midnight-library.jpg)<br>**Midnight Library**<br>Dark ink, gold lines and somewhere to write. |
| ![Garden After Dark](content/images/preview/theme/garden-after-dark.jpg)<br>**Garden After Dark**<br>Fireflies follow the pointer. | ![Phosphor](content/images/preview/theme/phosphor.jpg)<br>**Phosphor**<br>One font, one colour, no rounded corners. | ![Quiet](content/images/preview/theme/quiet.jpg)<br>**Quiet**<br>One line of text. The rest waits until you ask. |

Can't decide? **Surprise me** mixes a new one. Lock the parts you love and roll again.

## What you can change

- **Wallpapers.** Pictures, videos, live shaders, particles, gradients and slideshows, on each monitor. Many react to your pointer or your music.
- **Widgets.** Clocks, weather, music, system meters, notes, calendars, launchers, visualisers and small animals. Every widget is made of layers you can open up and redraw.
- **Taskbar.** Floating, split into islands, glass, outlined, tiny or gone.
- **Start menu.** Restyle the Windows one, or swap it for a grid, list, launchpad, tiles, spotlight or radial menu.
- **Dock.** Any edge, with magnification, labels, pins and running apps.
- **Mouse.** 16 recolourable cursor sets, a cursor maker, sizes, trails and click effects.
- **Windows.** Accent colours, window borders and corners, light and dark, sounds, desktop icons, the lock screen picture and Windows Terminal.

### Easy when you want it, deep when you don't

| Level | For when you want to |
| --- | --- |
| **Easy** | Pick a look, change the colours, move a few sliders |
| **Studio** | Set everything: layers, fonts, fills, animations, live data, hotkeys |
| **Code** | Edit the theme file, write [shaders](content/shaders/README.md), [script widgets](docs/SCRIPTING.md) and target single taskbar parts |

## Share your desktop as one file

Export your whole look as a single `.winthemr` file and send it to anyone. They double-click it, see what it changes, and choose whether to apply it.

A theme is data, not a program. It can't contain apps, files are checked before they are opened, and widget scripts run in a sandbox and must ask before they use the internet or open anything. Want to make one by hand? Read [Making themes](docs/THEMES.md).

## Is it safe?

A fair question for something that touches this much of Windows. Here is exactly how it works.

- **You can always go back.** WinThemr records your original settings before it changes anything. *Back to normal* restores them, and so does uninstalling. This is tested on real Windows, including after crashes halfway through.
- **Panic button.** <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>Shift</kbd> <kbd>Z</kbd> puts Windows back at any time.
- **No admin rights.** It installs for you only.
- **It does load code into Explorer.** That is the only way to restyle the real taskbar and Start menu. It goes into Explorer and Start only, never into games or other apps, and it switches itself off if Explorer keeps crashing. Only looks that restyle the taskbar or Start use it.
- **No tracking.** No account and no telemetry. A weather widget asks [Open-Meteo](https://open-meteo.com) about the city you typed, and nothing else.
- **Windows may warn you.** Downloads aren't code-signed yet, so SmartScreen can say it "protected your PC". Every release lists SHA-256 checksums.

What it can't do: restyle the sign-in screen beyond its picture, or the inside of other people's apps. Hiding shortcut arrows needs admin rights, so WinThemr leaves them alone.

## Light on your PC

The editor closes completely when you close it. What stays is one small native process that only draws when something changes, and stops when a window covers the desktop, a game is in full screen or the PC is locked.

Our limits for a still wallpaper and five widgets are **under 1% CPU and 80 MB of memory**, measured by the [engine tests](.github/workflows/engine.yml). A meter in the studio shows what each widget costs you.

## Build it yourself

You need Windows 11, [Rust](https://rustup.rs), Node 24, and Visual Studio 2022 or newer with C++.

```powershell
git clone https://github.com/hopferry/winthemr
cd winthemr
cargo build --release -p winthemr-engine
cmake -S native/shellhook -B build -A x64; cmake --build build --config Release
npm --prefix apps/studio ci; npm --prefix apps/studio run build
cargo build --release --manifest-path apps/studio/src-tauri/Cargo.toml
```

| Part | What it is |
| --- | --- |
| [`crates/engine`](crates/engine) | Draws wallpapers, widgets, dock, Start and mouse effects (Rust, Direct2D/3D) |
| [`crates/system`](crates/system) | Changes Windows settings and puts them back |
| [`crates/theme`](crates/theme) | The theme format and all built-in content |
| [`native/shellhook`](native/shellhook) | Restyles the real taskbar and Start (C++) |
| [`apps/studio`](apps/studio) | The editor (Tauri, Svelte) |
| [`apps/setup`](apps/setup) | The installer |

More in [Architecture](docs/ARCHITECTURE.md).

## Join in

Themes, widgets, shaders, translations, bug reports: all welcome. Start with [Working on WinThemr](docs/WORKING.md). If something looks wrong, open an [issue](https://github.com/hopferry/winthemr/issues) with a screenshot and your Windows version.

## Thanks

To [Windhawk](https://windhawk.net) and [TranslucentTB](https://github.com/TranslucentTB/TranslucentTB), whose open code taught us how the Windows 11 taskbar is put together. Details in [THIRD_PARTY.md](THIRD_PARTY.md).

WinThemr is free software under the [GPL-3.0](LICENSE). It isn't made by or connected to Microsoft.
