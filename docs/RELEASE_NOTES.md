A small update to the fifth test version of WinThemr: your look is there when you sign in. Please keep [telling us](https://github.com/hopferry/winthemr/issues) what goes wrong.

## Fixed in 0.5.1

- **No more plain Windows after signing in.** On a slow PC you could look at the normal Windows wallpaper and taskbar for a minute or two before your look arrived. Windows makes programs in its startup list wait until the PC is quiet. WinThemr now starts the moment you sign in, before the desktop is there.
- **The taskbar and Start get their style sooner**, because WinThemr uses what it worked out last time.
- **Signing out soon after signing in** no longer counts as a crash of the taskbar, which could switch its style off.

After the update, this works from the next time you sign in. It uses a scheduled task for your account only, named *WinThemr*. *Back to normal* and uninstalling remove it. If you switched WinThemr off under *Startup apps*, it stays off.

## New in 0.5: a look from your picture

Drop a photo on the home screen, or press *From a picture*. You get a finished look with up to four sets of matching colours to choose from. Nothing on your PC changes until you press *Apply*. In the editor, *Colours* has *From your wallpaper*.

## New in 0.5: day and night

- **One look with two sides.** Colours, wallpaper, taskbar and Windows' own dark mode change together in the evening and back in the morning.
- **With the sun or at set times.** The sun's times are worked out on your PC from your Windows region. If they are off, type a city near you.
- **It waits for a good moment.** Nothing changes in the middle of a full-screen game or film. If you switch dark mode by hand, that holds until the next change.

Off until you choose it, under *Colours* in the editor.

## New in 0.5: a taskbar that answers your hand

- **Icons grow under the pointer**, on the normal Windows taskbar too.
- **Turn the mouse wheel over the taskbar** to change the volume.

Both are off until you choose them, under *Taskbar*.

## Changed in 0.5

- On a small taskbar, or one at the side of the screen, WinThemr now changes only colours and icons, not the shape.

## Install

You need Windows 11, version 24H2 or newer. Download **WinThemr-Setup-x64.exe**, or **arm64** for PCs with a Snapdragon or other ARM processor. No administrator rights needed. If you have 0.2.0 or newer, press the yellow *Update* button. From 0.1.0, run the new one over it. Your themes and settings stay.

Downloads aren't code-signed yet, so Windows may say it "protected your PC". Choose *More info*, then *Run anyway*. `SHA256SUMS.txt` lists the checksums.

## What's inside

- **13 worlds**, each with its own painted icons. Six are living scenes: carry the harbour cat, ring the hotel bell, balance a ball on a robot.
- **A scene editor** to make your own living wallpaper: still, animated, interactive or both. Reactions read like sentences.
- **Sounds and music**: about 200 sounds, 14 pieces of music and 19 ready-made sets.
- **Motion** for the windows of all your apps: 16 effects and 7 layouts.
- **23 widgets**, 16 cursor sets, docks, Start menus, and your normal taskbar with a tint and painted icons.
- **One file** to share a whole look, pictures, icons, fonts and sounds included.

## Going back

*Back to normal* in the app, or <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>Shift</kbd> <kbd>Z</kbd> anywhere, undoes everything. So does uninstalling.

## Known gaps

- Motion was tested on PCs without a graphics card and with one monitor only. If windows act up, <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>Shift</kbd> <kbd>Z</kbd> stops it.
- Only the window in front plays its way out. Others just close.
- Some apps refuse to get as small as a crowded layout asks, and overlap their neighbour.
- Windows offers three corner shapes, so there is no slider for roundness.
- With *Animation effects* off in Windows, windows don't animate here either.
- Not tested yet: several monitors, touch and pen, and most display scales other than 100% and 125%. Nor a taskbar that is small or at the side of the screen, and the soft change from day to night on a PC with a graphics card.
- The sounds were measured, not listened to. If one is annoying, say so.
- Shortcuts shared by all users of a PC (often browsers) keep their own icons on the desktop, because changing them needs an administrator. They do change on the taskbar.
- On squarer screens, such as 3:2 laptops, the sides of a scene are cut off. In Grand Hotel that hides part of the last column of pigeonholes.
- In Start's search, apps from the Microsoft Store and those shared by all users keep their own icons. Windows draws that list where we can't reach it.
- The network, sound and battery signs keep their shape, because they show how things are. They do take your theme's colour.
- Moving worlds cost more on PCs without a graphics card. Linen and Basalt are the lightest.
