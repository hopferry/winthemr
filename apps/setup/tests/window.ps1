# Photographs every screen, then installs and uninstalls through the real window.
param([Parameter(Mandatory)][string]$Setups, [string]$Out = 'screens')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../../../scripts/ci/desktop.ps1"
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class SetupWindow {
  public struct Rect { public int L, T, R, B; }
  [DllImport("user32", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, out Rect r);
  [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr h);
}
'@
[void][WtDesktop]::SetProcessDPIAware()
$setup = (Resolve-Path "$Setups/setup-0.1.0.exe").Path
$dir = "$env:LOCALAPPDATA\Programs\WinThemr"
New-Item -ItemType Directory -Force $Out | Out-Null

function Wait-Window([string]$Title = 'WinThemr Setup') {
  foreach ($i in 1..150) {
    $h = [SetupWindow]::FindWindow([NullString]::Value, $Title)
    if ($h -ne [IntPtr]::Zero -and [SetupWindow]::IsWindowVisible($h)) { return $h }
    Start-Sleep -Milliseconds 200
  }
  throw 'The setup window did not appear'
}
# The window with a little of the desktop around it, to see shadow and corners.
function Save-Window([string]$Name) {
  $h = Wait-Window
  [void][SetupWindow]::SetForegroundWindow($h)
  $r = New-Object SetupWindow+Rect; [void][SetupWindow]::GetWindowRect($h, [ref]$r)
  $full = "$Out/full.png"; Save-Screenshot $full
  $all = [Drawing.Image]::FromFile((Resolve-Path $full))
  $edge = 24
  $area = [Drawing.Rectangle]::Intersect((New-Object Drawing.Rectangle ($r.L - $edge), ($r.T - $edge), ($r.R - $r.L + 2 * $edge), ($r.B - $r.T + 2 * $edge)), (New-Object Drawing.Rectangle 0, 0, $all.Width, $all.Height))
  $part = $all.Clone($area, $all.PixelFormat); $part.Save("$Out/$Name.png"); $part.Dispose(); $all.Dispose()
  Remove-Item $full
}
function Invoke-Page([string]$Action, [string]$Text) { node "$PSScriptRoot/page.mjs" $Action $Text; if ($LASTEXITCODE) { Save-Window 'stuck'; throw "Page: $Action '$Text' failed" } }
function Stop-Setup($p) { if (-not $p.HasExited) { Stop-Process $p -Force }; $p.WaitForExit(); Start-Sleep -Milliseconds 700 }

Clear-Desktop
# The ARM runner starts with its Start menu open, on top of everything.
Stop-Process -Name StartMenuExperienceHost, SearchHost -Force -ErrorAction SilentlyContinue
Start-Sleep 2
foreach ($screen in 'welcome', 'looks', 'installing', 'done', 'failed', 'remove', 'removing', 'removed') {
  $extra = if ($screen -like 'remov*') { '--uninstall' }
  $p = Start-Process $setup "--test-screen $screen $extra" -PassThru
  [void](Wait-Window); Start-Sleep -Milliseconds 1900
  Save-Window $screen
  Stop-Setup $p
}

Write-Host 'Without WebView2'
$env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER = 'C:\no-such-folder'
$p = Start-Process $setup -PassThru
[void](Wait-Window); Start-Sleep 1; Save-Window 'no-webview2'
Stop-Setup $p
Remove-Item Env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER

$env:WT_DUMMY_LOG = "$env:RUNNER_TEMP\dummy.log"
Write-Host 'Install through the window'
$p = Start-Process $setup '--test-port 9222' -PassThru; $null = $p.Handle
Invoke-Page click "Let's go"
Invoke-Page click 'Keep my desktop'
Invoke-Page click 'Night Drive'
Invoke-Page click 'Desktop shortcut'
Start-Sleep 1; Save-Window 'real-choice'
Invoke-Page click 'Install with Night Drive'
Invoke-Page see "You're all set."
Start-Sleep 2; Save-Window 'real-done'
Invoke-Page click 'Start with Windows'
Invoke-Page click 'Close'
if (-not $p.WaitForExit(15000) -or $p.ExitCode) { throw "Setup ended with $($p.ExitCode)" }
if (-not (Test-Path "$dir\WinThemr.exe") -or -not (Test-Path "$([Environment]::GetFolderPath('Desktop'))\WinThemr.lnk")) { throw 'Nothing was installed' }
if ((Get-Content $env:WT_DUMMY_LOG) -notcontains 'winthemr-engine: apply night-drive') { throw 'The look was not applied' }

if (-not (Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run).WinThemr) { throw 'The autostart switch did nothing' }

Write-Host 'Offer an update'
$p = Start-Process (Resolve-Path "$Setups/setup-0.2.0.exe").Path '--test-port 9222' -PassThru
Invoke-Page see 'A fresh coat of paint.'; Start-Sleep 1; Save-Window 'update'
Stop-Setup $p

Write-Host 'Uninstall through the window'
$p = Start-Process "$dir\uninstall.exe" '--uninstall --test-port 9222' -PassThru; $null = $p.Handle
Invoke-Page click 'Remove'
Invoke-Page see 'All clean.'; Start-Sleep 2; Save-Window 'real-removed'
Invoke-Page click 'Close'
if (-not $p.WaitForExit(15000) -or $p.ExitCode) { throw "Uninstall ended with $($p.ExitCode)" }
if (Test-Path $dir) { throw 'The program folder is still there' }
foreach ($i in 1..50) { $left = Get-ChildItem $env:TEMP -Filter 'WinThemr*' -Force; if (-not $left) { break }; Start-Sleep -Milliseconds 300 }
# Killed windows above can't tidy up after themselves; this run must.
if ($left | Where-Object Name -eq "WinThemr-Setup-$($p.Id)") { throw 'Temporary files are left behind' }
Write-Host 'All good.'
