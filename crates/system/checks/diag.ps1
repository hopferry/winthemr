# TEMPORARY: what makes the taskbar repaint after going from dark to light?
param([string]$Exe, [string]$Out)
$ErrorActionPreference = 'Continue'
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
$Exe = (Resolve-Path $Exe).Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'winthemr-diag'
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Nudge {
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, out IntPtr r);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
  public static void Setting(string s) { IntPtr r; SendMessageTimeout(new IntPtr(0xffff), 0x1A, IntPtr.Zero, s, 2, 300, out r); }
  public static void Tray(uint m, string s) { IntPtr r; SendMessageTimeout(FindWindow("Shell_TrayWnd", null), m, IntPtr.Zero, s, 2, 300, out r); }
  public static void All(uint m) { IntPtr r; SendMessageTimeout(new IntPtr(0xffff), m, IntPtr.Zero, IntPtr.Zero, 2, 300, out r); }
}
'@
Add-Type -AssemblyName System.Drawing
function Shade { $b = New-Object Drawing.Bitmap 1, 1; $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(800, 766, 0, 0, $b.Size); $g.Dispose(); $b.GetPixel(0, 0).Name }
$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$dir = Join-Path $env:RUNNER_TEMP 'diag'; New-Item -ItemType Directory -Force $dir | Out-Null
function Theme($json) { [IO.File]::WriteAllText("$dir\theme.json", $json); & $Exe apply $dir | Out-Null }
Write-Host "start $(Shade)"
$fixes = [ordered]@{
  again = { [Nudge]::Setting('ImmersiveColorSet') }
  trayAgain = { [Nudge]::Tray(0x1A, 'ImmersiveColorSet') }
  theme = { [Nudge]::All(0x31A) }
  dwm = { [Nudge]::All(0x320) }
  traySettings = { [Nudge]::Setting('TraySettings') }
  transparency = { $v = (Get-ItemProperty $p).EnableTransparency; Set-ItemProperty $p EnableTransparency (1 - $v); [Nudge]::Setting('ImmersiveColorSet'); Start-Sleep -Milliseconds 300; Set-ItemProperty $p EnableTransparency $v; [Nudge]::Setting('ImmersiveColorSet') }
}
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Mouse2 { [DllImport("user32")] public static extern bool SetCursorPos(int x, int y); [DllImport("user32")] public static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e); }
'@
function Reveal { [void][Mouse2]::SetCursorPos(800, 700); foreach ($i in 1..12) { [Mouse2]::mouse_event(1, 0, 10, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80 }; Start-Sleep 1; $s = Shade; [void][Mouse2]::SetCursorPos(800, 300); [Mouse2]::mouse_event(1, 0, -5, 0, [IntPtr]::Zero); Start-Sleep 2; $s }
foreach ($round in 1, 2) {
  Theme '{"windows":{"darkSystem":true},"taskbar":{"autoHide":true}}'; Start-Sleep 2
  Write-Host "DIAG $round dark+hide hidden=$(Shade) revealed=$(Reveal) hidden=$(Shade)"
  & $Exe restore | Out-Null; Start-Sleep 1
  Write-Host "DIAG $round restored=$(Shade)"
  Theme '{"taskbar":{"autoHide":true}}'; Start-Sleep 2
  Write-Host "DIAG $round light+hide revealed=$(Reveal)"
  Theme '{"windows":{"darkSystem":true},"taskbar":{"autoHide":true}}'; Start-Sleep 2
  $line = "DIAG $round dark while hidden revealed=$(Reveal)"
  foreach ($f in $fixes.Keys) { & $fixes[$f]; Start-Sleep 1; $line += " $f=$(Reveal)" }
  Write-Host $line
  & $Exe restore | Out-Null
}
