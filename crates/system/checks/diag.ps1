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
function Look { if ($Case -like 'plain*') { Get-Underline } else { (Get-ShellColors).Underline } }
function Nudge([int]$Wait) {
  $was = (Get-ItemProperty $accent).AccentColorMenu; $pal = (Get-ItemProperty $accent).AccentPalette
  $other = [byte[]]$pal.Clone(); $other[12] = $other[12] -bxor 1
  Set-ItemProperty $accent AccentPalette $other; Set-ItemProperty $accent AccentColorMenu ($was -bxor 1); [Tell]::Setting('ImmersiveColorSet'); Start-Sleep -Milliseconds $Wait
  Set-ItemProperty $accent AccentPalette $pal; Set-ItemProperty $accent AccentColorMenu $was; [Tell]::Setting('ImmersiveColorSet')
}
if ($Case -eq 'icons') {
  $own = [Environment]::GetFolderPath('Desktop'); $all = [Environment]::GetFolderPath('CommonDesktopDirectory')
  foreach ($d in $own, $all) { Write-Host "DIAG folder $d holds: $((Get-ChildItem $d -Force).Name -join ' | ')" }
  icacls $all | ForEach-Object { Write-Host "DIAG acl $_" }
  $pack = Join-Path $env:RUNNER_TEMP 'pack'; New-Item -ItemType Directory -Force $pack | Out-Null
  [IO.File]::WriteAllText("$pack\theme.json", '{ "icons": { "pack": { "builtin": "builtin:iconpack/grand-hotel" } } }')
  & $Exe apply $pack 2>&1 | ForEach-Object { Write-Host "DIAG apply says $_" }
  Start-Sleep 5; Save-Screenshot "$Out\i1-shared.png"; & $Exe restore
  # The same shortcuts as the user's own, under the same names.
  Copy-Item "$all\*.lnk" $own; Start-Sleep 3; Save-Screenshot "$Out\i2-copies.png"
  & $Exe apply $pack 2>&1 | ForEach-Object { Write-Host "DIAG apply says $_" }
  Start-Sleep 5; Save-Screenshot "$Out\i3-copies-pack.png"; & $Exe restore
  exit 0
}
[void](Look); Write-Host "DIAG $Case start $(Look)"
foreach ($round in 1..25) {
  $use = if ($Case -eq 'full' -and $round % 2) { $full } else { $t }
  & $Exe apply $use | Out-Null; Start-Sleep 1; $on = Look
  & $Exe restore | Out-Null; Start-Sleep 1; $off = Look
  Write-Host "DIAG $Case $round on $on off $off $(if ($off -ne $own) { 'STUCK' })"
}
exit 0
