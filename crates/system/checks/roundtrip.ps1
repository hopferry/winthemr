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
function Compare-Snapshot([string]$What, $Before, $After) {
  foreach ($area in $Before.Registry.Keys) {
    $diff = Compare-Object $Before.Registry[$area] $After.Registry[$area]
    Check "$What $area" @($diff | ForEach-Object { "$($_.SideIndicator) $($_.InputObject)" }) @()
  }
  foreach ($name in $Before.Live.Keys) { Check "$What $name" $After.Live[$name] $Before.Live[$name] }
}

Clear-Desktop
$terminal = "$env:LOCALAPPDATA\Microsoft\Windows Terminal\settings.json"
if (-not (Test-Path $terminal)) {
  New-Item -ItemType Directory -Force (Split-Path $terminal) | Out-Null
  [IO.File]::WriteAllText($terminal, "{`r`n    // my own notes`r`n    `"copyOnSelect`": true, // handy`r`n    `"profiles`": { `"defaults`": {}, `"list`": [] },`r`n    `"schemes`": []`r`n}`r`n")
}
$theme = Join-Path $env:RUNNER_TEMP 'everything'
New-EverythingTheme $theme

Write-Host 'Before'
$before = Get-Snapshot
Save-Screenshot "$Out\1-before.png"
$before.Live | ConvertTo-Json | Tee-Object "$Out\before.json"

Write-Host "pointer before $(Invoke-Settings pointer)"
Write-Host 'Apply everything'
$clock = [Diagnostics.Stopwatch]::StartNew()
$warnings = Invoke-Settings apply $theme
Write-Host "  took $($clock.ElapsedMilliseconds) ms"
Start-Sleep 2
$now = Get-Snapshot
$now.Live | ConvertTo-Json | Set-Content "$Out\applied.json"
Save-Screenshot "$Out\2-applied.png"
[WinSettings]::DrawCursor(32512, "$Out\arrow.png")
# DIAGNOSTIC
Write-Host "metric $([WinSettings]::GetSystemMetrics(13))"
Write-Host "pointer applied $(Invoke-Settings pointer)"
foreach ($f in 0, 1) { Write-Host "2029 flag $f : $([WinSettings]::Try(0x2029, 64, $f)) $([WinSettings]::Cursor(32512)) reload $([WinSettings]::Try(0x57, 0, 2)) $([WinSettings]::Cursor(32512)) $([WinSettings]::CursorOnScreen())"; Write-Host "pointer $(Invoke-Settings pointer)" }
Test-Everything $now
$expected = @('Windows only lets administrators hide the arrow on shortcuts, so WinThemr leaves it alone.')
# Windows protects this one on newer builds; saying so is the right answer.
$expected += @($warnings | Where-Object { $_ -match 'the widgets button' })
Check 'warnings' @($warnings | Sort-Object) @($expected | Sort-Object)

Write-Host 'Restore'
$notes = Invoke-Settings restore
Check 'notes' $notes @()
Start-Sleep 2
Compare-Snapshot 'restored' $before (Get-Snapshot)
Save-Screenshot "$Out\3-restored.png"
Check 'second restore' (Invoke-Settings restore) @()

foreach ($writes in 0, 1, 9, 25, 45, 60) {
  Write-Host "Crash after $writes changes"
  [void](Invoke-Settings crash $theme $writes)
  Check 'crashed' ($script:exit -ne 0) $true
  Check 'notes' (Invoke-Settings restore) @()
  Compare-Snapshot 'after crash' $before (Get-Snapshot)
}

Write-Host 'The user changes something after WinThemr did'
[void](Invoke-Settings apply $theme)
[WinSettings]::SetPointerSpeed(4)
$edited = [IO.File]::ReadAllText($terminal).Replace('"copyOnSelect": true', '"copyOnSelect": false')
[IO.File]::WriteAllText($terminal, $edited)
$notes = Invoke-Settings restore
Check 'says so' @($notes | Where-Object { $_ -match 'You changed the pointer speed|You edited the Windows Terminal' }).Count 2
$after = Get-Snapshot
Check 'kept the pointer speed' $after.Live.PointerSpeed 4
Check 'kept the terminal edit' ($after.Live.Terminal -eq $before.Live.Terminal.Replace('"copyOnSelect": true', '"copyOnSelect": false')) $true
[WinSettings]::SetPointerSpeed($before.Live.PointerSpeed)
[IO.File]::WriteAllText($terminal, $before.Live.Terminal)
Compare-Snapshot 'everything else' $before (Get-Snapshot)

Save-Screenshot "$Out\4-end.png"
Copy-Item "$env:WINTHEMR_DATA\restore" "$Out\restore" -Recurse -Force
if ($script:failed) { throw "$script:failed checks failed" }
Write-Host 'All good.'
