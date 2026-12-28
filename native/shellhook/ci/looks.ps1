# Puts five looks on the real taskbar and Start menu, takes pictures, and
# checks that detaching brings the Windows look back.
param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"; . "$PSScriptRoot/styles.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-looks'
Enable-CrashDumps "$Out/dumps"
Save-StockLook -SearchIcon
$explorer = [WtShell]::TaskbarPid()
$startPid = (Get-Process StartMenuExperienceHost).Id

foreach ($name in $script:Styles.Keys) {
  Write-Host "== $name"
  Set-Style $script:Styles[$name]
  Set-WindowsMode -Dark:($name -ne 'bubblegum')
  $r = Invoke-Hook attach
  Assert-That ($script:HookExit -eq 0 -and $r.ok) "${name}: attached"
  Start-Sleep -Milliseconds 900
  Save-Screenshot "$Out/$name.png"
  Open-Start; Save-Screenshot "$Out/$name-start.png"
  if ($name -eq 'aurora') { & $script:HookExe tree | Set-Content "$Out/tree.json" }
  Close-Start
  $bar = Compare-Area "$Out/stock.png" "$Out/$name.png" 0 -48 $width 48
  $menu = Compare-Area "$Out/stock-start.png" "$Out/$name-start.png" ([int]($width / 2) - 300) 120 600 480
  Assert-That ($bar -gt 25) "${name}: taskbar changed ($bar%)"
  Assert-That ($menu -gt 60) "${name}: Start changed ($menu%)"
  $s = (Invoke-Hook status)
  Assert-That ($s.explorer.matched.'bar.surface' -ge 1) "${name}: taskbar elements found"
}

Write-Host '== Windows changes mode while attached'
Set-WindowsMode; [void][WtShell]::SetCursorPos(5, 300)
Save-Screenshot "$Out/switched.png"
Open-Start; Save-Screenshot "$Out/switched-start.png"; Close-Start
# Some icons have a light and a dark version, so not everything can match.
# The search box goes back to the Windows one there, for its dark magnifier.
$bar = Compare-Area "$Out/phosphor.png" "$Out/switched.png" 480 -48 ($width - 720) 48
$menu = Compare-Area "$Out/phosphor-start.png" "$Out/switched-start.png" ([int]($width / 2) - 300) 120 600 480
Assert-That ($bar -lt 5) "the taskbar keeps its look ($bar%)"
Assert-That ($menu -lt 5) "Start keeps its look ($menu%)"
Set-WindowsMode -Dark

Write-Host '== hidden'
Set-Style $script:Hidden
Invoke-Hook reload | Out-Null; Start-Sleep 1
Save-Screenshot "$Out/hidden.png"
Assert-That ((Compare-Area "$Out/stock.png" "$Out/hidden.png" 0 -48 $width 48) -gt 50) 'hidden: taskbar is gone'

Write-Host '== detach'
Set-WindowsMode
$r = Invoke-Hook detach
Assert-That ($script:HookExit -eq 0) 'detached'
Assert-Stock 'detached'
Assert-That ([WtShell]::TaskbarPid() -eq $explorer) 'Explorer is the same process'
Assert-That ((Get-Process StartMenuExperienceHost).Id -contains $startPid) 'Start is the same process'
Complete-Test $Out $Bin
