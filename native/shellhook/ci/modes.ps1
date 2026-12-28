# Windows changes between dark and light around attaching and detaching.
# Afterwards everything must look like Windows by itself, in both modes.
param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"; . "$PSScriptRoot/styles.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-modes'
Save-StockLook

Write-Host '== Windows alone, never attached'
Set-WindowsMode -Dark
Select-Notepad; [void][WtShell]::SetCursorPos(5, 300); Start-Sleep 1
Save-Screenshot "$Out/stock-dark.png"
Open-Start; Save-Screenshot "$Out/stock-dark-start.png"; Close-Start
Assert-That ((Compare-Area "$Out/stock.png" "$Out/stock-dark.png" 0 -48 $width 48) -gt 50) 'dark Windows looks different'
Set-WindowsMode
Assert-Stock 'alone'

Write-Host '== light theme, dark theme, then a light one without styles'
# Two bars of full width, so that Explorer has no reason to fold the search box.
# In the order and pace of the engine: the mode first, the hook right after.
Set-Style $script:Styles.sunset
Invoke-Hook attach | Out-Null; Open-Start; Close-Start
Set-WindowsMode -Dark -NoWait
Set-Style $script:Styles.phosphor
Invoke-Hook reload | Out-Null; Open-Start; Save-Screenshot "$Out/themed-dark-start.png"; Close-Start
Set-WindowsMode -NoWait
Invoke-Hook detach | Out-Null
Assert-That ($script:HookExit -eq 0) 'detached'
Assert-Stock 'after-themes'
Set-WindowsMode -Dark
Assert-Stock 'after-themes-dark' 'stock-dark'
Set-WindowsMode

Write-Host '== there and back in light Windows'
Set-Style $script:Styles.phosphor
Invoke-Hook attach | Out-Null; Open-Start; Close-Start
Invoke-Hook detach | Out-Null
Assert-Stock 'back-light'

Write-Host '== attached in dark Windows, light again after detaching'
Set-WindowsMode -Dark
Invoke-Hook attach | Out-Null; Open-Start; Close-Start
Invoke-Hook detach | Out-Null
Set-WindowsMode
Assert-Stock 'back-later'
Complete-Test $Out $Bin
