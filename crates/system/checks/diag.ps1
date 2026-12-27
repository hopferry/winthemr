# TEMPORARY: which part of a big theme leaves the taskbar dark on Windows 11?
param([string]$Exe)
$ErrorActionPreference = 'Continue'
. "$PSScriptRoot\windows.ps1"
$Exe = (Resolve-Path $Exe).Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'winthemr-diag'
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Nudge {
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, out IntPtr r);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("shell32")] static extern IntPtr SHAppBarMessage(uint m, ref ABD d);
  struct RECT { public int l, t, r, b; } struct ABD { public int size; public IntPtr hwnd; public uint cb, edge; public int l, t, r, b; public IntPtr p; }
  public static void Color() { IntPtr r; SendMessageTimeout(new IntPtr(0xffff), 0x1A, IntPtr.Zero, "ImmersiveColorSet", 2, 300, out r); }
  public static string Bar() { RECT r; GetWindowRect(FindWindow("Shell_TrayWnd", null), out r); return r.t + "-" + r.b; }
  public static void Hide(bool on) { var d = new ABD(); d.size = Marshal.SizeOf(d); d.p = new IntPtr(on ? 1 : 0); SHAppBarMessage(10, ref d); }
}
'@
$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$dir = Join-Path $env:RUNNER_TEMP 'diag'
function Light { (Get-PixelBrightness 800 766) -ge 0.5 }
function Flip($name) { $v = (Get-ItemProperty $p).$name; Set-ItemProperty $p $name (1 - $v); [Nudge]::Color(); Start-Sleep -Milliseconds 400; Set-ItemProperty $p $name $v; [Nudge]::Color(); Start-Sleep 1 }
New-EverythingTheme $dir
$full = [IO.File]::ReadAllText("$dir\theme.json")
$remove = [ordered]@{
  nothing = {}; staged = {}
  autoHide = { param($t) $t.taskbar.PSObject.Properties.Remove('autoHide') }
  accentBar = { param($t) $t.windows.PSObject.Properties.Remove('accentOnTaskbar') }
  transparency = { param($t) $t.windows.PSObject.Properties.Remove('transparency') }
  animations = { param($t) $t.windows.PSObject.Properties.Remove('animations') }
  buttons = { param($t) 'alignment', 'showSearch', 'showTaskView', 'showWidgetsButton' | ForEach-Object { $t.taskbar.PSObject.Properties.Remove($_) } }
  icons = { param($t) $t.PSObject.Properties.Remove('icons') }
}
foreach ($name in $remove.Keys) {
  $t = $full | ConvertFrom-Json; & $remove[$name] $t
  [IO.File]::WriteAllText("$dir\theme.json", ($t | ConvertTo-Json -Depth 6))
  $line = "DIAG without $name :"
  foreach ($round in 1..4) {
    & $Exe apply $dir | Out-Null; Start-Sleep 1
    if ($name -eq 'staged') { [Nudge]::Hide($false); Start-Sleep 4 }
    $job = Start-Process $Exe restore -PassThru -NoNewWindow; $trace = @()
    while (-not $job.HasExited) { $trace += "$([Nudge]::Bar())/$(if (Light) { 'L' } else { 'D' })"; Start-Sleep -Milliseconds 150 }
    Start-Sleep 1
    if (Light) { $line += ' ok' } else {
      $line += ' STUCK'
      Start-Sleep 2; if (Light) { $line += '(late)' }
      foreach ($fix in 'ColorPrevalence', 'SystemUsesLightTheme', 'EnableTransparency') { if (-not (Light)) { Flip $fix; if (Light) { $line += "(fixed by $fix)" } } }
      if (-not (Light)) { [Nudge]::Hide($true); Start-Sleep 1; [Nudge]::Hide($false); Start-Sleep 1; if (Light) { $line += '(fixed by hiding)' } }
    }
    $line += '[' + (($trace | Group-Object -NoElement | ForEach-Object { "$($_.Name)x$($_.Count)" }) -join ' ') + ']'
  }
  Write-Host $line
}
