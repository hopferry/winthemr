# TEMPORARY: what leaves the old accent on the taskbar, and what clears it.
param([string]$Case, [string]$Out, [string]$Exe)
$ErrorActionPreference = 'Continue'
$Out = (New-Item -ItemType Directory -Force $Out).FullName
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
function Check { }
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Tell {
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, IntPtr r);
  [DllImport("user32")] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, IntPtr r);
  public static void Setting(string area) { SendMessageTimeout(new IntPtr(0xffff), 0x1A, IntPtr.Zero, area, 2, 500, IntPtr.Zero); }
  public static void Plain(uint m) { SendMessageTimeout(new IntPtr(0xffff), m, IntPtr.Zero, IntPtr.Zero, 2, 500, IntPtr.Zero); }
}
"@
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'winthemr-data'
$Exe = (Resolve-Path $Exe).Path
$accent = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$t = Join-Path $env:RUNNER_TEMP 'accent'; New-Item -ItemType Directory -Force $t | Out-Null
[IO.File]::WriteAllText("$t\theme.json", '{ "windows": { "accent": "#1F8A4C" } }')
$full = Join-Path $env:RUNNER_TEMP 'everything'; New-EverythingTheme $full
Clear-Desktop
$own = 'ff0078d4'
function Look { if ($Case -eq 'plain') { Get-Underline } else { (Get-ShellColors).Underline } }
function Nudge([int]$Wait) {
  $was = (Get-ItemProperty $accent).AccentColorMenu; $pal = (Get-ItemProperty $accent).AccentPalette
  $other = [byte[]]$pal.Clone(); $other[12] = $other[12] -bxor 1
  Set-ItemProperty $accent AccentPalette $other; Set-ItemProperty $accent AccentColorMenu ($was -bxor 1); [Tell]::Setting('ImmersiveColorSet'); Start-Sleep -Milliseconds $Wait
  Set-ItemProperty $accent AccentPalette $pal; Set-ItemProperty $accent AccentColorMenu $was; [Tell]::Setting('ImmersiveColorSet')
}
[void](Look); Write-Host "DIAG $Case start $(Look)"
$tries = 'message', 'nudge', 'dwm', 'theme', 'transparency'
$stuck = 0
foreach ($round in 1..10) {
  $use = if ($Case -eq 'full' -and $round % 2) { $full } else { $t }
  & $Exe apply $use | Out-Null; Start-Sleep 1; $on = Look
  & $Exe restore | Out-Null; Start-Sleep 1; $off = Look
  $fix = ''
  if ($off -ne $own) {
    Save-Screenshot "$Out\$Case-$round.png"
    $see = New-Object Windows.UI.ViewManagement.UISettings
    $said = "ui $($see.GetColorValue(5)) menu $('{0:x}' -f (Get-ItemProperty $accent).AccentColorMenu)"
    Start-Sleep 4; $later = Look
    # Every round begins with another remedy.
    foreach ($i in 0..4) {
      $try = $tries[($i + $stuck) % 5]
      switch ($try) {
        'message' { [Tell]::Setting('ImmersiveColorSet') } 'nudge' { Nudge 600 } 'dwm' { [Tell]::Plain(0x320) } 'theme' { [Tell]::Plain(0x31A) }
        'transparency' { $v = (Get-ItemProperty $p).EnableTransparency
          Set-ItemProperty $p EnableTransparency (1 - $v); [Tell]::Setting('ImmersiveColorSet'); Start-Sleep -Milliseconds 600; Set-ItemProperty $p EnableTransparency $v; [Tell]::Setting('ImmersiveColorSet') }
      }
      Start-Sleep 1; $seen = Look; $fix += " $try=$seen"; if ($seen -eq $own) { break }
    }
    $stuck++; $fix = "STUCK later $later, $said;$fix"
  }
  Write-Host "DIAG $Case $round on $on off $off $fix"
}
exit 0
