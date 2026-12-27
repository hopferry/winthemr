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
$variants = [ordered]@{
  dark = '{"windows":{"darkSystem":true}}'
  darkAccent = '{"windows":{"darkSystem":true,"accent":"#E0218A","accentOnTaskbar":true}}'
  darkSolid = '{"windows":{"darkSystem":true,"transparency":false}}'
  darkAccentSolid = '{"windows":{"darkSystem":true,"accent":"#E0218A","accentOnTaskbar":true,"transparency":false}}'
  darkHidden = '{"windows":{"darkSystem":true},"taskbar":{"autoHide":true}}'
}
Write-Host "start $(Shade)"
$fixes = [ordered]@{
  again = { [Nudge]::Setting('ImmersiveColorSet') }
  trayAgain = { [Nudge]::Tray(0x1A, 'ImmersiveColorSet') }
  theme = { [Nudge]::All(0x31A) }
  dwm = { [Nudge]::All(0x320) }
  traySettings = { [Nudge]::Setting('TraySettings') }
  transparency = { $v = (Get-ItemProperty $p).EnableTransparency; Set-ItemProperty $p EnableTransparency (1 - $v); [Nudge]::Setting('ImmersiveColorSet'); Start-Sleep -Milliseconds 300; Set-ItemProperty $p EnableTransparency $v; [Nudge]::Setting('ImmersiveColorSet') }
}
foreach ($name in $variants.Keys) {
  foreach ($round in 1, 2, 3) {
    Theme $variants[$name]; Start-Sleep 2; $on = Shade
    & $Exe restore | Out-Null
    $times = foreach ($i in 1..8) { Shade; Start-Sleep -Milliseconds 700 }
    $line = "$name $round on=$on after=$($times -join ',')"
    if ([Convert]::ToInt32((Shade).Substring(2, 2), 16) -lt 128) {
      foreach ($f in $fixes.Keys) { & $fixes[$f]; Start-Sleep 1; $s = Shade; $line += " $f=$s"; if ([Convert]::ToInt32($s.Substring(2, 2), 16) -ge 128) { break } }
    }
    Write-Host "DIAG $line"
  }
}
