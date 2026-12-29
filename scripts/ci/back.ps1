# Whatever a look does to Windows has to go away again, and Windows has to work
# afterwards. Uses the finished setup exe on a real desktop, one part at a time:
#   start    the Windows Start menu opens, by key and by click, after every way back
#   icons    "Windows' own" icons are exactly the ones from before
#   floating what can be seen around a floating taskbar is the desktop
param([Parameter(Mandatory)][string]$Setup, [ValidateSet('start', 'icons', 'floating')][string]$Part = 'start', [string]$Out = 'back-out')
$ErrorActionPreference = 'Stop'
$Setup = (Resolve-Path $Setup).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$dir = "$env:LOCALAPPDATA\Programs\WinThemr"; $Exe = "$dir\winthemr-engine.exe"
$env:WINTHEMR_DATA = "$env:LOCALAPPDATA\WinThemr"
. $PSScriptRoot/tools.ps1
Add-Type -AssemblyName System.Windows.Forms, UIAutomationClient, UIAutomationTypes
$size = [Windows.Forms.SystemInformation]::PrimaryMonitorSize
$glass = @{ type = 'glass'; blur = 20; tint = '#1E2A2ECC' }; $flat = @{ type = 'solid'; color = '#C2410CFF' }
$pack = @{ builtin = 'builtin:iconpack/linen' }
$paint = @{ source = @{ type = 'color'; color = '#2FA36B' } }

Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Bar {
  [DllImport("user32", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
}
'@
function Get-StartButton {
  $bar = [Windows.Automation.AutomationElement]::FromHandle([Bar]::FindWindowW('Shell_TrayWnd', $null))
  $is = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty, 'StartButton')
  $bar.FindFirst('Descendants', $is).Current.BoundingRectangle
}
function Get-StartPid { "$((Get-Process StartMenuExperienceHost -ErrorAction SilentlyContinue).Id)" }
function Wait-Start([bool]$Open, [int]$Ms = 5000) {
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while ($clock.ElapsedMilliseconds -lt $Ms) { if ([WtDesktop]::StartOpen() -eq $Open) { return [int]$clock.ElapsedMilliseconds }; Start-Sleep -Milliseconds 50 }
  -1
}
# One press and one click, without second tries: that is all a person does.
function Test-Start([string]$When) {
  Write-Host "$When (Start is process $(Get-StartPid))"
  foreach ($how in 'key', 'click') {
    if ([WtDesktop]::StartOpen()) { [Win]::Keys(0x1B); [void](Wait-Start $false 2000); Start-Sleep -Milliseconds 400 }
    if ($how -eq 'key') { [Win]::Move(300, 300); [Win]::Keys(0x5B) }
    else { $r = Get-StartButton; [Win]::Move([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2)); Start-Sleep -Milliseconds 200; [Win]::Mouse(2); [Win]::Mouse(4) }
    $ms = Wait-Start $true
    $name = "$($When -replace '\W+', '-')-$how"
    if ($ms -ge 0) { Start-Sleep -Milliseconds 900 }
    if ($ms -lt 0 -or $how -eq 'key') { Save-Screenshot "$Out\$name.png" }
    Check "$When`: Start opens by $how ($ms ms)" ($ms -ge 0)
    [Win]::Keys(0x1B); [void](Wait-Start $false 2000); Start-Sleep -Milliseconds 500
  }
  [Win]::Move(300, 300)
}
function Test-Part-Start {
  Test-Start 'before'
  $normal = New-Theme 'normal' @{ wallpaper = $paint }
  $bar = @{ styled = $true; mode = 'floating'; margin = 10; radius = 16; background = $glass; text = '#F2EFE6FF' }
  $looks = [ordered]@{
    recoloured = @{ mode = 'styled'; background = $flat; radius = 20; text = '#FFFFFFFF' }
    brandnew = @{ mode = 'replacement'; background = $flat; radius = 20 }
  }
  foreach ($name in $looks.Keys) {
    foreach ($dark in $true, $false) {
      $mode = if ($dark) { 'dark' } else { 'light' }
      $theme = New-Theme "$name-$mode" @{ wallpaper = $paint; start = $looks[$name]; taskbar = $bar; windows = @{ darkSystem = $dark; darkApps = $dark }; icons = @{ pack = $pack } }
      Engine apply $theme | Out-Null; Start-Sleep 2; [Win]::Keys(0x5B); Start-Sleep -Milliseconds 1500; Save-Screenshot "$Out\$name-$mode-on.png"; [Win]::Keys(0x1B); Start-Sleep 1
      # Start set to Normal, the rest of the look stays.
      $back = New-Theme "$name-$mode-back" @{ wallpaper = $paint; taskbar = $bar; windows = @{ darkSystem = $dark; darkApps = $dark }; icons = @{ pack = $pack } }
      Engine apply $back | Out-Null; Test-Start "$name $mode, then Start normal"
      Engine apply $theme | Out-Null; Start-Sleep 2; Engine restore | Out-Null; Test-Start "$name $mode, then back to normal"
      # Still open while it changes.
      Engine apply $theme | Out-Null; Start-Sleep 2; [Win]::Keys(0x5B); Start-Sleep 1; Engine restore | Out-Null; Test-Start "$name $mode, back while open"
      # Left alone for long enough that Windows puts Start to sleep.
      Engine apply $theme | Out-Null; Start-Sleep 25; Engine restore | Out-Null; Start-Sleep 12; Test-Start "$name $mode, back after a rest"
    }
    # The studio shows every change at once.
    1..12 | ForEach-Object { Engine preview "$env:WINTHEMR_DATA\themes\$name-$(if ($_ % 2) { 'dark' } else { 'light' })" | Out-Null; Start-Sleep -Milliseconds 150; Engine preview $normal | Out-Null }
    Engine cancel | Out-Null; Start-Sleep 3; Test-Start "$name, many quick changes"
    Engine apply "$env:WINTHEMR_DATA\themes\$name-dark" | Out-Null; Start-Sleep 2; (Get-Engine) | Stop-Process -Force; Start-Sleep 1
    Engine restore | Out-Null; Start-Sleep 1; Test-Start "$name, engine killed, then back to normal"
  }
}
function Get-Apps {
  $found = [ordered]@{}
  $bar = [Windows.Automation.AutomationElement]::FromHandle([Bar]::FindWindowW('Shell_TrayWnd', $null))
  foreach ($e in $bar.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition)) { if ($e.Current.AutomationId -like 'Appid: *') { $found[$e.Current.AutomationId.Substring(7)] = $e.Current.BoundingRectangle } }
  $found
}
function Test-Part-Icons {
  # Things people have on a desktop of their own.
  $desk = [Environment]::GetFolderPath('Desktop'); $shell = New-Object -ComObject WScript.Shell
  foreach ($l in @('Notes', 'notepad.exe'), @('Paint', 'mspaint.exe'), @('Edge', "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"), @('Terminal', 'cmd.exe')) { $s = $shell.CreateShortcut("$desk\$($l[0]).lnk"); $s.TargetPath = $l[1]; $s.Save() }
  New-Item -ItemType Directory -Force "$desk\Things" | Out-Null
  Engine apply (New-Theme 'plain' @{ wallpaper = $paint }) | Out-Null; Start-Sleep 4; Clear-Screen; [Win]::Move(700, 300); Start-Sleep 2
  $before = Shot 'icons-before'; $apps = Get-Apps
  $ways = [ordered]@{ 'on the Windows taskbar' = @{}; 'on a tinted taskbar' = @{ taskbar = @{ styled = $true; mode = 'full'; background = $glass; text = '#F2EFE6FF' } } }
  foreach ($way in $ways.Keys) {
    $id = $way -replace '\W+', '-'
    Engine apply (New-Theme "with-$id" (@{ wallpaper = $paint; icons = @{ pack = $pack } } + $ways[$way])) | Out-Null; Start-Sleep 5; [Win]::Move(700, 300)
    $on = Shot "icons-$id-on"
    # What the studio does for "Windows' own": the same look without the pack.
    Engine apply (New-Theme "without-$id" (@{ wallpaper = $paint } + $ways[$way])) | Out-Null; Start-Sleep 5; [Win]::Move(700, 300)
    $off = Shot "icons-$id-off"
    $w = [int]($size.Width * 0.6); $h = $size.Height - 60
    Write-Host "  $way`: desktop differs $([math]::Round([Pic]::DiffIn($before, $on, 0, 0, $w, $h, 24), 3))% with the pack, $([math]::Round([Pic]::DiffIn($before, $off, 0, 0, $w, $h, 24), 3))% without"
    Check "$way`: the desktop's own icons are back" ([Pic]::DiffIn($before, $off, 0, 0, $w, $h, 24) -lt 0.02)
    foreach ($app in $apps.Keys) {
      $r = $apps[$app]; $cell = [int]($r.X + $r.Width / 2 - 10), [int]($r.Y + $r.Height / 2 - 10)
      $with = [Pic]::DiffIn($before, $on, $cell[0], $cell[1], 20, 20, 60); $without = [Pic]::DiffIn($before, $off, $cell[0], $cell[1], 20, 20, 60)
      Write-Host "  $app`: $([int]$with)% other with the pack, $([int]$without)% without"
      Check "$way`: $app has its own icon" ($without -lt $(if ($ways[$way].Count) { 45 } else { 6 }))
    }
    Engine restore | Out-Null; Start-Sleep 5; [Win]::Move(700, 300)
    Engine apply (New-Theme 'plain' @{ wallpaper = $paint }) | Out-Null; Start-Sleep 3
  }
}
# How much of the strip beside and above the bar is black.
function Get-Black([string]$Name) {
  $shot = Shot $Name -AsIs; $h = $size.Height
  $left = [Pic]::Share($shot, 0, 0, $h - 44, 6, 40); $top = [Pic]::Share($shot, 0, 100, $h - 48, 200, 2); $green = [Pic]::Share($shot, 0x2FA36B, 0, $h - 44, 6, 40)
  Write-Host "  $Name`: beside the bar $([int]$left)% black and $([int]$green)% desktop, above it $([int]$top)% black"
  $left + $top
}
function Test-Part-Floating {
  $bar = @{ styled = $true; mode = 'floating'; margin = 12; radius = 16; background = $flat; text = '#FFFFFFFF' }
  foreach ($clear in $null, $true, $false) { foreach ($dark in $true, $false) { foreach ($mode in 'floating', 'islands') {
    $id = "$mode-$(if ($dark) { 'dark' } else { 'light' })-$(if ($null -eq $clear) { 'asis' } elseif ($clear) { 'clear' } else { 'opaque' })"
    $w = @{ darkSystem = $dark; darkApps = $dark }; if ($null -ne $clear) { $w.transparency = $clear }
    Engine apply (New-Theme $id @{ wallpaper = $paint; taskbar = $bar + @{} | ForEach-Object { $_.mode = $mode; $_ }; windows = $w }) | Out-Null
    Start-Sleep 4; Clear-Desktop; [Win]::Move(500, 300)
    Check "$id`: the desktop shows around the bar" ((Get-Black "bar-$id") -lt 5)
  } } }
  # Things that make Explorer draw its bar again.
  $w = @{ darkSystem = $true; darkApps = $true; transparency = $true }
  Engine apply (New-Theme 'events' @{ wallpaper = $paint; taskbar = $bar; windows = $w }) | Out-Null; Start-Sleep 4
  $note = Start-Process notepad -PassThru; Start-Sleep 3
  (New-Object -ComObject WScript.Shell).AppActivate($note.Id) | Out-Null; [Win]::Keys(0x5B, 0x26); Start-Sleep 3
  Get-Black 'bar-maximised' | Out-Null
  Get-Process notepad | Stop-Process -Force; Start-Sleep 2; Clear-Desktop
  Check 'after a maximised window the desktop shows around the bar' ((Get-Black 'bar-after-maximised') -lt 5)
  [Win]::Keys(0x5B); Start-Sleep 2; [Win]::Keys(0x1B); Start-Sleep 1
  Check 'after Start the desktop shows around the bar' ((Get-Black 'bar-after-start') -lt 5)
  Get-Process explorer | Stop-Process -Force; Start-Sleep 12; if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 8 }; Clear-Desktop
  Check 'after Explorer restarted the desktop shows around the bar' ((Get-Black 'bar-after-explorer') -lt 5)
  Get-CimInstance Win32_VideoController | ForEach-Object { Write-Host "  screen: $($_.Name) $($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" }
  if (Get-Command Set-DisplayResolution -ErrorAction SilentlyContinue) {
    Set-DisplayResolution -Width 1280 -Height 720 -Force; Start-Sleep 5; $script:size = [Windows.Forms.SystemInformation]::PrimaryMonitorSize; Clear-Desktop
    Check 'after another resolution the desktop shows around the bar' ((Get-Black 'bar-after-resolution') -lt 5)
  }
}

$p = Start-Process $Setup '--silent' -PassThru -Wait; Check "setup installs ($($p.ExitCode))" ($p.ExitCode -eq 0)
Clear-Screen
try { & "Test-Part-$Part" } catch { Check "stopped: $_ $($_.ScriptStackTrace)" $false }
Get-ChildItem $env:WINTHEMR_DATA -Recurse -Include engine.log, hook-*.log -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "--- $($_.Name)"; Get-Content $_ -Tail 90 | Write-Host }
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Id = 1000, 1002 } -MaxEvents 10 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "crash: $($_.TimeCreated) $(($_.Message -split "`n")[0..3] -join ' ')" }
Write-Host "$script:failed failed"; exit [int]($script:failed -gt 0)
