# Puts five looks on the real taskbar and Start menu, takes pictures, and
# checks that detaching brings the Windows look back.
param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"; . "$PSScriptRoot/styles.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-looks'
Enable-CrashDumps "$Out/dumps"
Close-Messages; Clear-Desktop
notepad; Start-Sleep 2
[void][WtShell]::SetCursorPos(5, 300)
Set-WindowsMode
# The first time Start takes long to open, and programs from the runner's own
# start-up may still be closing.
Open-Start; Close-Start; Start-Sleep 5
$width = [Windows.Forms.SystemInformation]::PrimaryMonitorSize.Width
Save-Screenshot "$Out/stock.png"
foreach ($i in 1..15) {
  Close-Messages; Start-Sleep 2; Copy-Item "$Out/stock.png" "$Out/earlier.png" -Force; Save-Screenshot "$Out/stock.png"
  if ((Compare-Area "$Out/earlier.png" "$Out/stock.png" 0 -48 $width 48) -lt 0.5) { break }
}
Remove-Item "$Out/earlier.png"
Open-Start; Save-Screenshot "$Out/stock-start.png"; Close-Start
$explorer = [WtShell]::TaskbarPid()
$startPid = (Get-Process StartMenuExperienceHost).Id

function Assert-Stock([string]$Name, [string]$Stock = 'stock') {
  Start-Sleep 1
  [void][WtShell]::SetCursorPos(5, 300)
  Save-Screenshot "$Out/$Name.png"
  Open-Start; Save-Screenshot "$Out/$Name-start.png"; Close-Start
  # The clock moves on, so the tray gets some slack.
  $left = Compare-Area "$Out/$Stock.png" "$Out/$Name.png" 0 -48 ($width - 240) 48
  $tray = Compare-Area "$Out/$Stock.png" "$Out/$Name.png" ($width - 240) -48 240 48
  $menu = Compare-Area "$Out/$Stock-start.png" "$Out/$Name-start.png" ([int]($width / 2) - 300) 120 600 480
  Assert-That ($left -lt 0.3) "${Name}: stock taskbar is back ($left%)"
  Assert-That ($tray -lt 6) "${Name}: stock tray is back ($tray%)"
  Assert-That ($menu -lt 1) "${Name}: stock Start is back ($menu%)"
}

Write-Host '== there and back in light Windows'
Set-Style $script:Styles.neon
Invoke-Hook attach | Out-Null; Open-Start; Close-Start
Invoke-Hook detach | Out-Null
Assert-Stock 'back-light'

Write-Host '== attached in dark Windows, switched back and forth after detaching'
Set-WindowsMode -Dark
Save-Screenshot "$Out/stock-dark.png"; Open-Start; Save-Screenshot "$Out/stock-dark-start.png"; Close-Start
Invoke-Hook attach | Out-Null; Open-Start; Close-Start
Invoke-Hook detach | Out-Null
Set-WindowsMode
Assert-Stock 'back-later'
Set-WindowsMode -Dark
Assert-Stock 'back-later-dark' 'stock-dark'
Assert-That ((Compare-Area "$Out/stock.png" "$Out/stock-dark.png" 0 -48 $width 48) -gt 50) 'dark Windows looks different'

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
