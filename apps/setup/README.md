# WinThemr Setup

One exe that installs, updates and removes WinThemr for the current user, without admin rights.

| Part | Job |
| --- | --- |
| `src/` | The window (Svelte). `npm run dev` shows it in a browser with sample data, e.g. `?screen=looks`, `?installed=0.0.9`, `?uninstall` |
| `src-tauri/core` | All the work: payload, file swap with rollback, registry, shortcuts, uninstall. Has no window |
| `src-tauri/src` | The window's commands, the silent mode and a plain fallback for PCs without WebView2 |
| `src-tauri/dummy` | Stand-in programs for the tests |
| `tests/` | Real installs in CI. They change the PC they run on |

## Building
`scripts/ci/package.ps1 -Payload <folder> -Arch x64 -Version 0.1.0 -Out WinThemr-Setup.exe` builds the empty setup exe and puts the programs into it as a Windows resource. Sign the result afterwards; the uninstaller in the program folder is a copy without the payload, so it doesn't carry that signature.

## How an install works
1. Unpack into a hidden work folder inside the program folder and check every file's SHA-256.
2. Close the studio, detach the shell hook, ask the engine to quit.
3. Swap files one by one with renames. Old files wait in the work folder.
4. Write the registry entries and shortcuts, keeping what was there before.
5. Delete the old files, start the engine again if it was running, apply the chosen look.

If anything up to step 4 fails, all of it is undone. If setup itself is killed, the next run undoes it.

Uninstalling first detaches the hook and runs `winthemr-engine.exe restore`. If the engine fails, or `restore\journal.json` still lists changed settings afterwards, setup restores Windows itself through `crates/system`. Only then are files deleted: the ones listed in `install.json`, and the data folder except the themes. If some settings can't be put back, `restore\` and `applied\` stay, because the settings still point there and a new install can try again.

## Silent mode
```
WinThemr-Setup.exe --silent [--dir X] [--theme id] [--autostart] [--desktop-shortcut] [--allow-downgrade]
uninstall.exe --uninstall --silent [--remove-data]
```
With `--theme`, WinThemr always starts with Windows, because a look only lasts while the engine runs.

| Exit code | Meaning |
| --- | --- |
| 0 | Done |
| 1 | Failed, and undone |
| 2 | Bad arguments |
| 3 | A newer version is installed |
| 4 | WinThemr is still open |
| 5 | Not enough disk space |
| 6 | Uninstalled, but some files are still in use |
| 7 | Setup is already running |
| 8 | Uninstalled, but some Windows settings could not be put back |

The log is `%LOCALAPPDATA%\WinThemr\logs\setup.log`, or `%TEMP%\WinThemr-uninstall.log` when an uninstall fails. `--log <file>` puts it elsewhere.
