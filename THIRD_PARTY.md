# Third-party code

WinThemr is GPL-3.0. Code adapted from other projects is listed here with its licence.

## Shell hook (`native/shellhook`)

- **Windows 11 Taskbar Styler and Start Menu Styler** by m417z (Ramen Software), from
  [windhawk-mods](https://github.com/ramensoftware/windhawk-mods), GPL-3.0. We read these to learn how the taskbar's and
  Start's XAML trees are laid out and how to work with XAML diagnostics safely. Adapted from them: handing element
  references back to the diagnostics, switching off the unsafe composition tracker (`dll/import_patch.*`), and restoring
  bound and template-bound property values (`dll/styler.cpp`). No theme from there is included.
- **TranslucentTB** (ExplorerTAP) by the TranslucentTB contributors,
  [TranslucentTB](https://github.com/TranslucentTB/TranslucentTB), GPL-3.0. The Windhawk mods base their tree watcher and
  blur brush on it, and ours follows the same design (`dll/diagnostics.cpp`, `dll/brushes.cpp`), written anew.

## Fonts of the studio (`apps/studio`)

**National Park** and **Atkinson Hyperlegible Next**, both SIL Open Font License 1.1, unchanged, through the npm packages
`@fontsource-variable/national-park` and `@fontsource-variable/atkinson-hyperlegible-next`, which hold the licences.

## Fonts (`content/fonts`)

Fifteen typefaces under the SIL Open Font License 1.1, unchanged, from [google/fonts](https://github.com/google/fonts).
Each folder holds the font's own `OFL.txt` with its copyright; `docs/THEMES.md` lists them.

## Sound decoding (`crates/engine`)

**[Symphonia](https://github.com/pdeljanov/Symphonia)** by Philip Deljanov and contributors, Mozilla Public License 2.0,
unchanged, as a Rust crate. It decodes ogg and wav.
