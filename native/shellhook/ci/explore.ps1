param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-data'
New-Item -ItemType Directory -Force $Out | Out-Null
Enable-CrashDumps "$Out/dumps"
Clear-Desktop; Close-Messages
Save-Screenshot "$Out/stock.png"
Open-Start; Save-Screenshot "$Out/stock-start.png"; Close-Start
Get-Process explorer, StartMenuExperienceHost | Format-Table Id, ProcessName, WS, Responding | Out-String | Write-Host
Set-Style @{ taskbar = @{ styled = $true; background = @{ type = 'linear'; stops = @('#7C5CFFFF', '#22D3EEFF'); angle = 90 }; text = '#ffffff'; indicatorColor = '#ff0000' }
             start = @{ mode = 'styled'; background = @{ type = 'glass'; blur = 30; tint = '#2B1D5EAA' }; radius = 20; text = '#ffd0ff' } }
notepad; Start-Sleep 2
Invoke-Hook attach | Out-Null
Start-Sleep 1
Save-Screenshot "$Out/styled.png"
Open-Start; Save-Screenshot "$Out/styled-start.png"
& $script:HookExe tree | Set-Content "$Out/tree.json"
Close-Start
Invoke-Hook status | Out-Null
Invoke-Hook detach | Out-Null
Start-Sleep 1
Save-Screenshot "$Out/detached.png"
Get-Process explorer, StartMenuExperienceHost | Format-Table Id, ProcessName, WS | Out-String | Write-Host
Copy-Item "$env:WINTHEMR_DATA/logs" "$Out/logs" -Recurse -ErrorAction SilentlyContinue
Get-Content "$Out/logs/*" -ErrorAction SilentlyContinue | Write-Host
Show-CrashDumps "$Out/dumps" $Bin
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Id = 1000, 1001 } -MaxEvents 5 -ErrorAction SilentlyContinue | Format-List TimeCreated, Message | Out-String | Write-Host
