# TEMPORARY: what makes Explorer show a new icon, and a new accent.
param([string]$Part, [string]$Out, [string]$Exe)
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$ErrorActionPreference = 'Continue'
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
function Check { }
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Tell {
  [DllImport("shell32", CharSet = CharSet.Unicode)] public static extern void SHChangeNotify(int e, uint f, string a, string b);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, IntPtr r);
  [DllImport("user32")] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, IntPtr r);
  public static void Setting(string area) { SendMessageTimeout(new IntPtr(0xffff), 0x1A, IntPtr.Zero, area, 2, 500, IntPtr.Zero); }
  public static void Plain(uint m) { SendMessageTimeout(new IntPtr(0xffff), m, IntPtr.Zero, IntPtr.Zero, 2, 500, IntPtr.Zero); }
}
"@
if ($Part -eq 'accent') {
Clear-Desktop
$t = Join-Path $env:RUNNER_TEMP 'accent'; New-Item -ItemType Directory -Force $t | Out-Null
[IO.File]::WriteAllText("$t\theme.json", '{ "windows": { "accent": "#1F8A4C" } }')
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'winthemr-data'
$Exe = (Resolve-Path $Exe).Path
[void](Get-Underline); $own = Get-Underline
Write-Host "DIAG accent own $own"
foreach ($round in 1..12) {
  Write-Host "$(Get-Date -Format T) round $round"; & $Exe apply $t | Out-Null; Write-Host "$(Get-Date -Format T) applied"; $on = Get-Underline
  & $Exe restore | Out-Null; $off = Get-Underline
  $fix = ''
  if ($off -ne $own) {
    foreach ($try in 'wait', 'ImmersiveColorSet', 'dwm', 'theme', 'transparency') {
      switch ($try) {
        'wait' { Start-Sleep 5 } 'ImmersiveColorSet' { [Tell]::Setting('ImmersiveColorSet') } 'dwm' { [Tell]::Plain(0x320) } 'theme' { [Tell]::Plain(0x31A) }
        'transparency' { $p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; $v = (Get-ItemProperty $p).EnableTransparency
          Set-ItemProperty $p EnableTransparency (1 - $v); [Tell]::Setting('ImmersiveColorSet'); Start-Sleep -Milliseconds 500; Set-ItemProperty $p EnableTransparency $v; [Tell]::Setting('ImmersiveColorSet') }
      }
      Start-Sleep 1; $see = Get-Underline; if ($see -eq $own) { $fix = $try; break }
    }
    if (-not $fix) { $fix = "nothing, still $see" }
  }
  Write-Host "DIAG accent round $round on $on off $off $(if ($fix) { "STUCK, fixed by $fix" })"
}

exit 0
}
$desk = [Environment]::GetFolderPath('Desktop')
$p = Join-Path $env:RUNNER_TEMP 'diag'; [void](New-Pack $p)
$bmp = New-Object Drawing.Bitmap "$p\assets\music.png"; $i = [Drawing.Icon]::FromHandle((New-Object Drawing.Bitmap $bmp, 48, 48).GetHicon())
$ico = "$p\m.ico"; $s = [IO.File]::Create($ico); $i.Save($s); $s.Close()
$urls = 'item', 'item-olddate', 'dir', 'recreate', 'rename', 'attributes', 'image'
foreach ($u in $urls) { [IO.File]::WriteAllText("$desk\u-$u.url", "[InternetShortcut]`r`nURL=https://example.org/$u`r`n") }
$folders = 'item', 'dir', 'assoc', 'recreate', 'attributes'
foreach ($f in $folders) { New-Item -ItemType Directory -Force "$desk\f-$f" | Out-Null }
Clear-Desktop; Update-Shell; Start-Sleep 5; Save-Screenshot "$Out\d0-start.png"
function Send-Notice([string]$How, [string]$Path) {
  switch -regex ($How) {
    'item' { [Tell]::SHChangeNotify(0x2000, 0x1005, $Path, $null) }
    'dir' { [Tell]::SHChangeNotify(0x1000, 0x1005, $desk, $null) }
    'assoc' { Update-Shell }
    'recreate' { $gone, $new = $(if (Test-Path $Path -PathType Container) { 0x10, 0x8 } else { 0x4, 0x2 }); [Tell]::SHChangeNotify($gone, 0x1005, $Path, $null); [Tell]::SHChangeNotify($new, 0x1005, $Path, $null) }
    'rename' { [Tell]::SHChangeNotify(0x1, 0x1005, $Path, $Path) }
    'attributes' { [Tell]::SHChangeNotify(0x800, 0x1005, $Path, $null) }
    'image' { [Tell]::SHChangeNotify(0x8000, 0x1005, $Path, $null) }
  }
}
foreach ($u in $urls) {
  $file = "$desk\u-$u.url"; $date = (Get-Item $file).LastWriteTime
  [IO.File]::WriteAllText($file, "[InternetShortcut]`r`nURL=https://example.org/$u`r`nIconFile=$ico`r`nIconIndex=0`r`n")
  if ($u -match 'olddate') { (Get-Item $file).LastWriteTime = $date }
  Write-Host "$(Get-Date -Format T) $u"; Send-Notice $u $file; Start-Sleep 1
}
foreach ($f in $folders) {
  $folder = "$desk\f-$f"
  [IO.File]::WriteAllText("$folder\desktop.ini", "[.ShellClassInfo]`r`nIconResource=$ico,0`r`n"); (Get-Item "$folder\desktop.ini" -Force).Attributes = 'Hidden,System'; (Get-Item $folder).Attributes = 'ReadOnly,Directory'
  Write-Host "$(Get-Date -Format T) folder $f"; Send-Notice $f $folder; Start-Sleep 1
}
Start-Sleep 3; Save-Screenshot "$Out\d1-changed.png"
Update-Shell; Start-Sleep 3; Save-Screenshot "$Out\d2-assoc.png"
