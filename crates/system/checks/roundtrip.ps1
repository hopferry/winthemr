# Proves on a real PC that a theme takes effect and can be undone exactly.
# Only for throw-away machines: it changes the settings of the current user.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'This changes Windows settings, so it only runs in CI.' }
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'winthemr-data'
$script:failed = 0

function Check([string]$What, $Actual, $Expected) {
  $a = ConvertTo-Json $Actual -Compress -Depth 5; $e = ConvertTo-Json $Expected -Compress -Depth 5
  if ($a -eq $e) { Write-Host "  ok    $What" } else { $script:failed++; Write-Host "  WRONG $What`n        is  $a`n        not $e" }
}
function Invoke-Settings {
  # Every step is a new process, so nothing can be remembered in memory.
  $ErrorActionPreference = 'Continue'
  $lines = & $Exe @args 2>&1 | ForEach-Object { "$_" }
  $script:exit = $LASTEXITCODE
  $lines | ForEach-Object { Write-Host "  | $_" }
  , @($lines | Where-Object { $_ })
}
function Compare-Snapshot([string]$What, $Before, $After, [string]$Except = '^$') {
  foreach ($area in $Before.Registry.Keys) {
    $diff = Compare-Object $Before.Registry[$area] $After.Registry[$area] | Where-Object { $_.InputObject -notmatch $Except }
    Check "$What $area" @($diff | ForEach-Object { "$($_.SideIndicator) $($_.InputObject)" }) @()
  }
  foreach ($name in $Before.Live.Keys -notmatch $Except) { Check "$What $name" $After.Live[$name] $Before.Live[$name] }
}

Clear-Desktop
$terminal = "$env:LOCALAPPDATA\Microsoft\Windows Terminal\settings.json"
if (-not (Test-Path $terminal)) {
  New-Item -ItemType Directory -Force (Split-Path $terminal) | Out-Null
  [IO.File]::WriteAllText($terminal, "{`r`n    // my own notes`r`n    `"copyOnSelect`": true, // handy`r`n    `"profiles`": { `"defaults`": {}, `"list`": [] },`r`n    `"schemes`": []`r`n}`r`n")
}
New-DesktopThings
$theme = Join-Path $env:RUNNER_TEMP 'everything'
New-EverythingTheme $theme

Write-Host 'Before'
$before = Get-Snapshot
Save-Screenshot "$Out\1-before.png"
$before.Live | ConvertTo-Json | Tee-Object "$Out\before.json"

$pointer = Invoke-Settings pointer
Write-Host 'Apply everything'
$clock = [Diagnostics.Stopwatch]::StartNew()
$warnings = Invoke-Settings apply $theme
Write-Host "  took $($clock.ElapsedMilliseconds) ms"
Start-Sleep 2
$now = Get-Snapshot
$now.Live | ConvertTo-Json | Set-Content "$Out\applied.json"
Save-Screenshot "$Out\2-applied.png"
[WinSettings]::DrawCursor(32512, "$Out\arrow.png")
Check 'real pointer' (Invoke-Settings pointer) @('64px hotspot 6,6')
Test-Everything $now
$expected = @('Windows only lets administrators hide the arrow on shortcuts, so WinThemr leaves it alone.',
  'Some desktop shortcuts belong to everybody on this PC. Changing them takes an administrator, so they keep their icons.')
# Windows protects this one on newer builds; saying so is the right answer.
$expected += @($warnings | Where-Object { $_ -match 'the widgets button' })
Check 'warnings' @($warnings | Sort-Object) @($expected | Sort-Object)

Write-Host 'Restore'
$notes = Invoke-Settings restore
Check 'notes' $notes @()
Start-Sleep 2
Compare-Snapshot 'restored' $before (Get-Snapshot)
Save-Screenshot "$Out\3-restored.png"
Check 'real pointer' (Invoke-Settings pointer) $pointer
Check 'second restore' (Invoke-Settings restore) @()

foreach ($writes in 0, 1, 9, 25, 45, 60) {
  Write-Host "Crash after $writes changes"
  [void](Invoke-Settings crash $theme $writes)
  Check 'crashed' ($script:exit -ne 0) $true
  Check 'notes' (Invoke-Settings restore) @()
  Start-Sleep 1
  Compare-Snapshot 'after crash' $before (Get-Snapshot)
}

Write-Host 'Switch to a theme that sets almost nothing'
$little = Join-Path $env:RUNNER_TEMP 'little'
New-Item -ItemType Directory -Force $little | Out-Null
[IO.File]::WriteAllText("$little\theme.json", '{ "mouse": { "speed": 3 } }')
[void](Invoke-Settings apply $theme)
Check 'big theme is on' (Get-Snapshot).Live.IconSize 96
Check 'warnings' (Invoke-Settings apply $little) @()
Start-Sleep 2
$after = Get-Snapshot
Check 'its own setting' $after.Live.PointerSpeed 3
Compare-Snapshot 'no leftovers' $before $after 'PointerSpeed|MouseSensitivity'
Check 'real pointer' (Invoke-Settings pointer) $pointer
Save-Screenshot "$Out\4-switched.png"
Check 'notes' (Invoke-Settings restore) @()
Start-Sleep 1
Compare-Snapshot 'restored after switching' $before (Get-Snapshot)

Write-Host 'Crash while switching'
[void](Invoke-Settings apply $theme)
[void](Invoke-Settings crash $little 20)
Check 'crashed' ($script:exit -ne 0) $true
Check 'notes' (Invoke-Settings restore) @()
Start-Sleep 1
Compare-Snapshot 'after that crash' $before (Get-Snapshot)

Write-Host 'Icon pack'
$icons = Join-Path $env:RUNNER_TEMP 'icons'
$pack = New-Pack $icons
[IO.File]::WriteAllText("$icons\theme.json", (@{ icons = @{ pack = $pack } } | ConvertTo-Json -Depth 6))
Check 'warnings' @(Invoke-Settings apply $icons).Count 1
Check 'pictures on the desktop' (Wait-Roles "$Out\6-icon-pack.png" @('files', 'folder', 'trash', 'notes', 'terminal')) @('files', 'folder', 'trash', 'notes', 'terminal')
$shell = New-Object -ComObject WScript.Shell; $desk = [Environment]::GetFolderPath('Desktop')
Check 'Windows reads the shortcut' @($shell.CreateShortcut("$desk\Notes.lnk") | ForEach-Object { $_.TargetPath -match 'notepad.exe$'; $_.IconLocation -match '\.ico,0$' }) @($true, $true)
Check 'a script keeps its icon' ($shell.CreateShortcut("$desk\My script.lnk").IconLocation) ',0'
Check 'icons stay where they are' @([WinSettings]::IconPlaces() | Sort-Object) $before.Live.IconPlaces
# Windows itself may give a file with a new name another place.
Rename-Item "$desk\Notes.lnk" 'Renamed.lnk'; Start-Sleep 3; $places = @([WinSettings]::IconPlaces() | Sort-Object)
Check 'notes' (Invoke-Settings restore) @(); Start-Sleep 1
Check 'restoring pictures moves no icon' @([WinSettings]::IconPlaces() | Sort-Object) $places
Rename-Item "$desk\Renamed.lnk" 'Notes.lnk'
Check 'no scratch folder stays' @(Get-ChildItem $env:TEMP -Filter 'winthemr-look-*').Count 0
Check 'pictures are gone' (Wait-Roles "$Out\7-icons-back.png" @()) @()
Compare-Snapshot 'after the pack' $before (Get-Snapshot) 'IconPlaces'
$before.Live.IconPlaces = @([WinSettings]::IconPlaces() | Sort-Object)

Write-Host 'Colours on the screen'
# The first Start menu after signing in can take seconds to open.
[void](Get-ShellColors); $shell = Get-ShellColors
foreach ($look in '{ "windows": { "accent": "#1F8A4C" } }', '{ "windows": { "accent": "#1F8A4C", "darkSystem": true, "accentOnTaskbar": true } }') {
  [IO.File]::WriteAllText("$little\theme.json", $look)
  [void](Invoke-Settings apply $little); Start-Sleep 1
  $now = Get-ShellColors
  Write-Host "  was $(ConvertTo-Json $shell -Compress), now $(ConvertTo-Json $now -Compress)"
  if ($look -match 'dark') {
    Check 'taskbar and Start follow' (($now.Taskbar -ne $shell.Taskbar) -and ($now.Start -ne $shell.Start)) $true
  } else {
    Check 'underline follows' ($now.Underline -and $now.Underline -ne $shell.Underline) $true
  }
  [void](Invoke-Settings restore); Start-Sleep 1
  $now = Get-ShellColors
  if ("$($now.Values)" -ne "$($shell.Values)") { Write-Host "  not yet: $(ConvertTo-Json $now -Compress)"; Save-Screenshot "$Out\8-late-colours.png"; Start-Sleep 5; $now = Get-ShellColors }
  Check 'back on the screen' $now $shell
  Compare-Snapshot 'after colours' $before (Get-Snapshot)
}

Write-Host 'On and off in a hurry'
foreach ($round in 1..5) {
  [void](Invoke-Settings apply $theme)
  [void](Invoke-Settings restore)
  Start-Sleep 1
  Check 'taskbar colour' ((Get-PixelBrightness 800 766) -ge 0.5) $true
}

Write-Host 'The user changes something after WinThemr did'
[void](Invoke-Settings apply $theme)
[WinSettings]::SetPointerSpeed(4)
$edited = [IO.File]::ReadAllText($terminal).Replace('"copyOnSelect": true', '"copyOnSelect": false')
[IO.File]::WriteAllText($terminal, $edited)
$notes = Invoke-Settings restore
Start-Sleep 1
Check 'says so' @($notes | Where-Object { $_ -match 'You changed the pointer speed|You edited the Windows Terminal' }).Count 2
$after = Get-Snapshot
Check 'kept the pointer speed' $after.Live.PointerSpeed 4
Check 'kept the terminal edit' ($after.Live.Terminal -eq $before.Live.Terminal.Replace('"copyOnSelect": true', '"copyOnSelect": false')) $true
[WinSettings]::SetPointerSpeed($before.Live.PointerSpeed)
[IO.File]::WriteAllText($terminal, $before.Live.Terminal)
Compare-Snapshot 'everything else' $before (Get-Snapshot)

Save-Screenshot "$Out\5-end.png"
Copy-Item "$env:WINTHEMR_DATA\restore" "$Out\restore" -Recurse -Force
if ($script:failed) { throw "$script:failed checks failed" }
Write-Host 'All good.'
