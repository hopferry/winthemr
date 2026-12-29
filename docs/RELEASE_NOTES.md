The second test version of WinThemr. It fixes the first bugs people ran into, and from now on WinThemr updates itself. Please keep [telling us](https://github.com/hopferry/winthemr/issues) what goes wrong.

## Fixed

- **Start after going back.** WinThemr no longer ends Windows' own Start when it lets go of it, does everything strictly in the order you clicked, and keeps trying if Start doesn't let go at once. If WinThemr itself ever freezes, the Windows key opens Windows' own Start and WinThemr starts over within half a minute.
- **Windows' own icons.** The choice now covers every icon. Folder, bin and PC icons that came with a look used to stay.
- **Black behind a floating taskbar.** A wallpaper could be paused before its first picture (see below), and WinThemr now also asks Windows itself to keep that space see-through. Tell us if you see it again.
- **Wallpapers and widgets that never appeared.** A video or scene chosen while a window covered the desktop could stay black, also around a floating taskbar. With battery saver on, new widgets didn't show and clocks stopped.
- **Menus in the studio** stay inside the window.

## New

- **Updates.** A yellow *Update* button appears when there is a new version. It is checked against its checksum, installed, and WinThemr opens again. The check asks GitHub once a day, sends nothing about you, and can be turned off under *Options*.
- **Fix Start and taskbar**, under *Options* and in the menu of the icon by the clock, restarts them without restarting the PC.

## Install

You need Windows 11, version 24H2 or newer. Download **WinThemr-Setup-x64.exe**, or **arm64** for PCs with a Snapdragon or other ARM processor. No administrator rights needed. If you have 0.1.0, run the new one over it: your themes and settings stay.

Downloads aren't code-signed yet, so Windows may say it "protected your PC". Choose *More info*, then *Run anyway*. `SHA256SUMS.txt` lists the checksums.

## What's inside

- **13 worlds**, each with its own painted icons. Six are living scenes: carry the harbour cat, ring the hotel bell, balance a ball on a robot.
- **A scene editor** to make your own living wallpaper: still, animated, interactive or both. Reactions read like sentences.
- **Sounds and music**: about 200 sounds, 14 pieces of music and 19 ready-made sets.
- **23 widgets**, 16 cursor sets, docks, Start menus, and your normal taskbar with a tint and painted icons.
- **One file** to share a whole look, pictures, icons, fonts and sounds included.

## Going back

*Back to normal* in the app, or <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>Shift</kbd> <kbd>Z</kbd> anywhere, undoes everything. So does uninstalling.

## Known gaps

- Not tested yet: several monitors, touch and pen, and most display scales other than 100% and 125%.
- The sounds were measured, not listened to. If one is annoying, say so.
- Shortcuts shared by all users of a PC (often browsers) keep their own icons on the desktop, because changing them needs an administrator. They do change on the taskbar.
- On squarer screens, such as 3:2 laptops, the sides of a scene are cut off. In Grand Hotel that hides part of the last column of pigeonholes.
- The Start, Search and Task View buttons keep their Windows icons.
- Moving worlds cost more on PCs without a graphics card. Linen and Basalt are the lightest.
