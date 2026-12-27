# Reloads, bad input, idle cost and the crash guard, on the real Explorer.
param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"; . "$PSScriptRoot/styles.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-stability'
$hook = Join-Path $env:WINTHEMR_DATA 'hook'
New-Item -ItemType Directory -Force $Out | Out-Null
Disable-FirstRun; Close-Messages; Clear-Desktop
$explorer = [WtShell]::TaskbarPid()
function Get-Usage { $p = Get-Process -Id $explorer; $p.Refresh(); [pscustomobject]@{ MB = [Math]::Round($p.PrivateMemorySize64 / 1MB, 1); Handles = $p.HandleCount; Cpu = $p.TotalProcessorTime.TotalMilliseconds } }
function Measure-Idle { $a = (Get-Usage).Cpu; Start-Sleep 5; [Math]::Round(((Get-Usage).Cpu - $a) / 50, 2) }

Write-Host '== idle cost'
$idleBefore = Measure-Idle
Set-Style $script:Styles.neon
$before = Get-Usage
Invoke-Hook attach | Out-Null
Assert-That ($script:HookExit -eq 0) 'attached'
Start-Sleep 2
$idle = Measure-Idle
Assert-That ($idle -lt $idleBefore + 3) "idle Explorer uses $idle% of one core, $idleBefore% without the hook"

Write-Host '== bad input'
$file = Join-Path $hook 'style.json'
foreach ($bad in '{', '[]', ('[' * 5000), ('{"taskbar":"' + 'x' * 3MB + '"}')) {
  Set-Content -NoNewline -Encoding utf8NoBOM $file $bad
  $r = Invoke-Hook reload
  Assert-That ($script:HookExit -eq 1 -and -not $r.ok) "refused: $($bad.Substring(0, [Math]::Min(12, $bad.Length)))"
}
Assert-That ([WtShell]::TaskbarPid() -eq $explorer) 'Explorer did not notice'

Write-Host '== 30 reloads'
$names = @($script:Styles.Keys)
function Invoke-Reloads([int]$Count) { foreach ($i in 1..$Count) { Set-Style $script:Styles[$names[$i % 5]]; & $script:HookExe reload | Out-Null; if ($LASTEXITCODE) { $script:Failures += "reload $i failed" } } }
Invoke-Reloads 5; Start-Sleep 2
$warm = Get-Usage
Invoke-Reloads 30; Start-Sleep 3
$after = Get-Usage
Write-Host "before $before`nwarm   $warm`nafter  $after"
Assert-That ($after.MB - $warm.MB -lt 8) "memory grew by $([Math]::Round($after.MB - $warm.MB, 1)) MB"
Assert-That ($after.Handles - $warm.Handles -lt 60) "handles grew by $($after.Handles - $warm.Handles)"
Assert-That ([WtShell]::TaskbarPid() -eq $explorer) 'Explorer is the same process'
Invoke-Hook detach | Out-Null
Assert-That ($script:HookExit -eq 0) 'detached'
Start-Sleep 2
$loaded = @((Get-Process -Id $explorer).Modules | Where-Object ModuleName -eq 'winthemr_shell.dll')
Assert-That ($loaded.Count -eq 0) 'the DLL left Explorer'

Write-Host '== crash guard'
Set-Style @{ taskbar = $script:Styles.aurora.taskbar }
foreach ($round in 1, 2) {
  Invoke-Hook attach | Out-Null
  Assert-That ($script:HookExit -eq 0) "attach before crash $round"
  $old = [WtShell]::TaskbarPid()
  # Killed from outside, which looks the same to the guard as a crash.
  Stop-Process -Id $old -Force
  Wait-Taskbar $old
}
$r = Invoke-Hook attach
Assert-That ($script:HookExit -eq 3) 'refuses after the second crash'
Assert-That (Test-Path "$hook/disabled") 'left a note'
Write-Host (Get-Content -Raw "$hook/disabled" -ErrorAction SilentlyContinue)
Invoke-Hook attach | Out-Null
Assert-That ($script:HookExit -eq 3) 'keeps refusing'
Remove-Item "$hook/disabled"
Invoke-Hook attach | Out-Null
Assert-That ($script:HookExit -eq 0) 'works again once the note is removed'
Save-Screenshot "$Out/after-guard.png"
Invoke-Hook detach | Out-Null
Complete-Test $Out $Bin
