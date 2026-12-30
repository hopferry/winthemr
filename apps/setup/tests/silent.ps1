# Installs, upgrades, breaks and removes WinThemr for real, with stand-in programs.
# Only for throw-away PCs: it uses the real folders and registry of the user.
param([Parameter(Mandatory)][string]$Setups)
$ErrorActionPreference = 'Stop'
$v1, $v2 = '0.1.0', '0.2.0' | ForEach-Object { (Resolve-Path "$Setups/setup-$_.exe").Path }
$dir = "$env:LOCALAPPDATA\Programs\WinThemr"
$data = "$env:LOCALAPPDATA\WinThemr"
$startLink = "$([Environment]::GetFolderPath('Programs'))\WinThemr.lnk"
$deskLink = "$([Environment]::GetFolderPath('Desktop'))\WinThemr.lnk"
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\WinThemr'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$env:WT_DUMMY_LOG = "$env:RUNNER_TEMP\dummy.log"
$script:failed = 0

function Check([string]$What, $Ok) {
  if ($Ok) { Write-Host "  ok    $What" } else { Write-Host "  FAIL  $What" -ForegroundColor Red; $script:failed++ }
}
function Part([string]$Name) { Write-Host "`n$Name"; Remove-Item $env:WT_DUMMY_LOG -ErrorAction SilentlyContinue }
# Not Start-Process -Wait: that would also wait for the engine that setup starts.
function Invoke-Exe([string]$Exe, [string]$Arguments) {
  $p = Start-Process $Exe $Arguments -PassThru
  $null = $p.Handle
  if (-not $p.WaitForExit(90000)) { $p.Kill(); throw "$Exe $Arguments hangs" }
  $p.ExitCode
}
function Get-Notes { if (Test-Path $env:WT_DUMMY_LOG) { Get-Content $env:WT_DUMMY_LOG } }
function Get-Engine { Get-Process winthemr-engine -ErrorAction SilentlyContinue }
function Get-RunValue { (Get-ItemProperty $runKey -ErrorAction SilentlyContinue).WinThemr }
# Every file with its hash and every registry value, as text that can be compared.
function Get-State {
  $files = if (Test-Path $dir) { Get-ChildItem $dir -Recurse -File -Force | Where-Object FullName -notlike '*\.setup-*' | Sort-Object FullName | ForEach-Object { "$($_.FullName) $((Get-FileHash $_.FullName).Hash)" } }
  $keys = foreach ($k in 'Software\Microsoft\Windows\CurrentVersion\Uninstall\WinThemr', 'Software\Classes\.winthemr', 'Software\Classes\WinThemr.Theme') { reg query "HKCU\$k" /s 2>$null }
  $links = foreach ($l in $startLink, $deskLink) { if (Test-Path $l) { (Get-FileHash $l).Hash } }
  @($files; $keys; $links; Get-RunValue) -join "`n"
}
# Settings a theme changes, as text.
function Get-Look {
  @(foreach ($k in 'Control Panel\Cursors', 'Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'Software\Microsoft\Windows\DWM', 'AppEvents\Schemes') { reg query "HKCU\$k" /ve 2>$null; reg query "HKCU\$k" }) -join "`n"
}
function Wait-Until([scriptblock]$Condition) { foreach ($i in 1..150) { if (& $Condition) { return $true }; Start-Sleep -Milliseconds 200 }; $false }
function Test-NothingLeft {
  Check 'registry is clean' (-not (Test-Path $uninstallKey) -and -not (Test-Path HKCU:\Software\Classes\.winthemr) -and -not (Test-Path HKCU:\Software\Classes\WinThemr.Theme) -and -not (Get-RunValue))
  Check 'shortcuts are gone' (-not (Test-Path $startLink) -and -not (Test-Path $deskLink))
  Check 'nothing still runs' (-not (Get-Process WinThemr, winthemr-engine, winthemr-hook -ErrorAction SilentlyContinue))
  Check 'temporary files are gone' (Wait-Until { -not (Get-ChildItem $env:TEMP -Filter 'WinThemr*' -Force) })
}

Part 'The exe itself'
Check 'has a version for Properties' ((Get-Item $v1).VersionInfo.ProductVersion -like '0.1.0*')

Part 'Wrong options'
Check 'unknown option gives 2' ((Invoke-Exe $v1 '--silent --nonsense') -eq 2)
Check 'unknown look gives 2' ((Invoke-Exe $v1 '--silent --theme no-such-look') -eq 2)
Check 'a used folder gives 2' ((Invoke-Exe $v1 "--silent --dir `"$env:USERPROFILE`"") -eq 2)
Check 'nothing was installed' (-not (Test-Path $dir) -and -not (Test-Path $uninstallKey))

Part 'First install'
Check 'exit code 0' ((Invoke-Exe $v1 '--silent') -eq 0)
foreach ($f in 'WinThemr.exe', 'winthemr-engine.exe', 'winthemr-hook.exe', 'winthemr_shell.dll', 'theme-file.ico', 'uninstall.exe', 'install.json', 'extra\only-in-0.1.0.txt') { Check "has $f" (Test-Path "$dir\$f") }
Check 'no work folder left' (-not (Get-ChildItem $dir -Force -Filter '.setup-*'))
Check 'uninstaller has no payload' ((Get-Item "$dir\uninstall.exe").Length -lt (Get-Item $v1).Length)
$entry = Get-ItemProperty $uninstallKey
Check "version is 0.1.0" ($entry.DisplayVersion -eq '0.1.0')
$size = (Get-ChildItem $dir -Recurse -File | Measure-Object Length -Sum).Sum / 1KB
Check "size $($entry.EstimatedSize) KB is right" ([math]::Abs($entry.EstimatedSize - $size) -lt 5)
Check 'uninstall commands are quoted' ($entry.UninstallString -eq "`"$dir\uninstall.exe`" --uninstall" -and $entry.QuietUninstallString -eq "`"$dir\uninstall.exe`" --uninstall --silent")
Check 'Start menu shortcut' ((New-Object -ComObject WScript.Shell).CreateShortcut($startLink).TargetPath -eq "$dir\WinThemr.exe")
Check 'no desktop shortcut or autostart unasked' (-not (Test-Path $deskLink) -and -not (Get-RunValue))
Check 'engine was not started unasked' (-not (Get-Engine))
$theme = "$env:RUNNER_TEMP\my look.winthemr"; Set-Content $theme 'x'
Start-Process $theme
Check 'double-clicking a theme opens WinThemr' (Wait-Until { (Get-Notes) -contains "WinThemr: $theme" })

Part 'Upgrade while the engine runs and the DLL is loaded'
Set-Content "$dir\mine.txt" 'my own file'
Start-Process "$dir\winthemr-engine.exe"
[void](Wait-Until { Get-Engine }); $old = (Get-Engine).Id
$holder = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command', "Add-Type -Name L -Namespace N -MemberDefinition '[DllImport(\`"kernel32\`",CharSet=CharSet.Unicode)] public static extern IntPtr LoadLibrary(string p);'; [void][N.L]::LoadLibrary('$dir\winthemr_shell.dll'); Start-Sleep 300"
Check 'the DLL is in use' (Wait-Until { Get-Process -Id $holder.Id -Module -ErrorAction SilentlyContinue | Where-Object FileName -eq "$dir\winthemr_shell.dll" })
Check 'exit code 0' ((Invoke-Exe $v2 '--silent --autostart --desktop-shortcut') -eq 0)
Check 'hook was detached, engine asked to quit' ((Get-Notes) -contains 'winthemr-hook: detach' -and (Get-Notes) -contains 'winthemr-engine: quit')
Check 'engine runs again' ((Wait-Until { Get-Engine }) -and (Get-Engine).Id -ne $old)
Check 'version is 0.2.0' ((Get-ItemProperty $uninstallKey).DisplayVersion -eq '0.2.0')
Check 'old file gone, new file there' (-not (Test-Path "$dir\extra\only-in-0.1.0.txt") -and (Test-Path "$dir\extra\only-in-0.2.0.txt"))
Check 'my own file is still there' ((Get-Content "$dir\mine.txt") -eq 'my own file')
Check 'autostart and desktop shortcut, as asked' ((Get-RunValue) -eq "`"$dir\winthemr-engine.exe`"" -and (Test-Path $deskLink))
Stop-Process $holder; $holder.WaitForExit()

Part 'Older setup over a newer version'
$before = Get-State
Check 'exit code 3' ((Invoke-Exe $v1 '--silent') -eq 3)
Check 'nothing changed' ((Get-State) -eq $before)
Check 'the DLL that was in use is cleaned up' (-not (Get-ChildItem $dir -Force -Filter '.setup-*'))

foreach ($point in 'files', 'registry') {
  Part "Failure in the middle ($point)"
  $before = Get-State
  Check 'exit code 1' ((Invoke-Exe $v1 "--silent --allow-downgrade --test-fail-at $point") -eq 1)
  Check 'everything is as before' ((Get-State) -eq $before)
  Check 'engine runs again' (Wait-Until { Get-Engine })
}

Part 'Setup is killed in the middle'
Check 'it crashed' ((Invoke-Exe $v1 '--silent --allow-downgrade --test-fail-at crash') -notin 0, 1)
Check 'half-done files are there' (Get-ChildItem $dir -Force -Filter '.setup-*')
Check 'the next setup still sees 0.2.0' ((Invoke-Exe $v1 '--silent') -eq 3)
Check 'and has repaired the files' ((Get-State) -eq $before)

Part 'WinThemr stays open'
$open = Start-Process "$dir\WinThemr.exe" '--hang' -PassThru
Check 'exit code 4' ((Invoke-Exe $v2 '--silent') -eq 4)
Check 'nothing changed' ((Get-State) -eq $before)
Stop-Process $open; $open.WaitForExit()

Part 'Allowed downgrade keeps the choices'
Check 'exit code 0' ((Invoke-Exe $v1 '--silent --allow-downgrade') -eq 0)
Check 'version is 0.1.0' ((Get-ItemProperty $uninstallKey).DisplayVersion -eq '0.1.0')
Check 'autostart and shortcut are kept' ((Get-RunValue) -and (Test-Path $deskLink))

Part 'First look'
$ownLook = Get-Look
Check 'exit code 0' ((Invoke-Exe $v2 '--silent --theme northern-lights') -eq 0)
Check 'engine was asked to show it' ((Get-Notes) -contains 'winthemr-engine: apply northern-lights')
Check 'a look starts with Windows without asking' ([bool](Get-RunValue))
Check 'Windows settings really changed' ((Get-Look) -ne $ownLook -and (Test-Path "$data\restore\original.json"))

Part 'Uninstall with a broken engine, from Settings'
New-Item -ItemType Directory -Force "$data\library\mine", "$data\hook", "$data\webview" | Out-Null
Set-Content "$data\library\mine\theme.json" '{}'
Set-Content "$data\state.json" '{}'
Remove-Item "$dir\mine.txt"
$env:WT_DUMMY_BROKEN = '1'
$command = (Get-ItemProperty $uninstallKey).QuietUninstallString
$exe, $rest = [regex]::Match($command, '^"(.+?)" (.+)$').Groups[1, 2].Value
Check 'exit code 0' ((Invoke-Exe $exe $rest) -eq 0)
Remove-Item Env:WT_DUMMY_BROKEN
$notes = @(Get-Notes)
Check 'hook detached first, then the engine restores' ($notes.IndexOf('winthemr-hook: detach') -ge 0 -and $notes.IndexOf('winthemr-hook: detach') -lt $notes.IndexOf('winthemr-engine: restore'))
Check 'setup itself put the settings back' ((Get-Look) -eq $ownLook)
Check 'program folder is gone' (-not (Test-Path $dir))
Check 'themes are kept' (Test-Path "$data\library\mine\theme.json")
Check 'working data is gone' (-not (Test-Path "$data\hook") -and -not (Test-Path "$data\logs") -and -not (Test-Path "$data\state.json") -and -not (Test-Path "$data\webview"))
Test-NothingLeft

Part 'Settings that can not be put back'
Check 'install' ((Invoke-Exe $v2 '--silent --theme grand-hotel') -eq 0)
[void](New-Item -ItemType Directory -Force "$data\applied")
Copy-Item "$data\restore" "$env:RUNNER_TEMP\restore" -Recurse
Remove-Item "$data\restore\journal.json"; Set-Content "$data\restore\original.json" 'damaged'
Check 'exit code 8' ((Invoke-Exe "$dir\uninstall.exe" '--uninstall --silent --remove-data') -eq 8)
Check 'WinThemr is gone' (-not (Test-Path $dir) -and -not (Test-Path $uninstallKey))
Check 'undo records and files in use are kept' ((Test-Path "$data\restore\original.json") -and (Test-Path "$data\applied"))
Remove-Item "$data\restore" -Recurse; Copy-Item "$env:RUNNER_TEMP\restore" "$data\restore" -Recurse
Check 'a new install can still put them back' ((Invoke-Exe $v2 '--silent') -eq 0 -and (Invoke-Exe "$dir\uninstall.exe" '--uninstall --silent') -eq 0 -and (Get-Look) -eq $ownLook)

Part 'Odd folder name, then remove everything'
# Written as a code so that Windows PowerShell reads it right.
$odd = "$env:SystemDrive\Some & Where ($([char]0xE9))\100% mine"
Check 'install' ((Invoke-Exe $v2 "--silent --dir `"$odd`"") -eq 0)
Check 'files are there' (Test-Path "$odd\WinThemr.exe")
Set-Content "$odd\keep me.txt" 'x'
Check 'uninstall' ((Invoke-Exe "$odd\uninstall.exe" '--uninstall --silent --remove-data') -eq 0)
Check 'only my own file is left' ((Get-ChildItem $odd -Recurse -Force).Name -eq 'keep me.txt')
Check 'all data is gone' (-not (Test-Path $data))
Test-NothingLeft
Check 'a second uninstall says so' ((Invoke-Exe $v2 '--uninstall --silent') -eq 1)

if ($script:failed) { throw "$($script:failed) checks failed" }
Write-Host "`nAll good."
