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
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Image {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct Info { public IntPtr icon; public int index; public uint attributes; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string name; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 80)] public string type; }
  [DllImport("shell32", CharSet = CharSet.Unicode)] static extern IntPtr SHGetFileInfo(string path, uint a, ref Info i, int size, uint flags);
  [DllImport("shell32", CharSet = CharSet.Unicode)] public static extern void SHUpdateImage(string item, int index, uint flags, int image);
  [DllImport("shell32", CharSet = CharSet.Unicode)] static extern int SHGetSetFolderCustomSettings(ref Settings s, string path, uint how);
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Settings { public int size; public uint mask; public IntPtr id; public IntPtr web; public uint nweb; public IntPtr ver; public IntPtr tip; public uint ntip; public IntPtr clsid; public uint flags; public string icon; public uint nicon; public int index; public IntPtr logo; public uint nlogo; }
  public static Info Where(string path) { var i = new Info(); SHGetFileInfo(path, 0, ref i, Marshal.SizeOf(i), 0x1000); return i; }
  public static int Index(string path) { var i = new Info(); SHGetFileInfo(path, 0, ref i, Marshal.SizeOf(i), 0x4000); return i.index; }
  [DllImport("shell32")] public static extern void SHChangeNotify(int e, uint f, IntPtr a, IntPtr b);
  public static int Custom(string folder, string ico) { var s = new Settings(); s.size = Marshal.SizeOf(s); s.mask = 0x10; s.icon = ico; s.nicon = 0; s.index = 0; return SHGetSetFolderCustomSettings(ref s, folder, 2); }
}
"@
Get-Process wsl -ErrorAction SilentlyContinue | Stop-Process -Force
$urls = 'flags0', 'flags2', 'flags8', 'flags10', 'none'
foreach ($u in $urls) { [IO.File]::WriteAllText("$desk\u-$u.url", "[InternetShortcut]`r`nURL=https://example.org/$u`r`n") }
$folders = 'item', 'dir', 'recreate', 'custom', 'touch'
foreach ($f in $folders) { New-Item -ItemType Directory -Force "$desk\f-$f" | Out-Null }
Clear-Desktop; Set-Start $false; Update-Shell; Start-Sleep 8; Save-Screenshot "$Out\d0-start.png"
foreach ($u in $urls) {
  $file = "$desk\u-$u.url"; $was = [Image]::Where($file); $index = [Image]::Index($file)
  Write-Host "DIAG $u was '$($was.name)' $($was.index) system $index"
  [IO.File]::WriteAllText($file, "[InternetShortcut]`r`nURL=https://example.org/$u`r`nIconFile=$ico`r`nIconIndex=0`r`n")
  if ($u -match 'flags(\d+)') { [Image]::SHUpdateImage($was.name, $was.index, [uint32]$Matches[1], $index) }
  [Tell]::SHChangeNotify(0x2000, 0x1005, $file, $null)
  $is = [Image]::Where($file); Write-Host "DIAG $u is '$($is.name)' $($is.index) system $([Image]::Index($file))"
}
foreach ($f in $folders) {
  $folder = "$desk\f-$f"
  if ($f -eq 'custom') { Write-Host "DIAG custom $([Image]::Custom($folder, $ico))"; continue }
  [IO.File]::WriteAllText("$folder\desktop.ini", "[.ShellClassInfo]`r`nIconResource=$ico,0`r`n"); (Get-Item "$folder\desktop.ini" -Force).Attributes = 'Hidden,System'; (Get-Item $folder).Attributes = 'ReadOnly,Directory'
  switch ($f) {
    'item' { [Tell]::SHChangeNotify(0x2000, 0x1005, $folder, $null) }
    'dir' { [Tell]::SHChangeNotify(0x1000, 0x1005, $desk, $null) }
    'recreate' { [Tell]::SHChangeNotify(0x10, 0x1005, $folder, $null); [Tell]::SHChangeNotify(0x8, 0x1005, $folder, $null) }
    'touch' { (Get-Item $folder).LastWriteTime = Get-Date; [Tell]::SHChangeNotify(0x800, 0x1005, $folder, $null); [Tell]::SHChangeNotify(0x2000, 0x1005, $folder, $null) }
  }
}
Set-Start $false; Clear-Desktop
Start-Sleep 5; Save-Screenshot "$Out\d1-changed.png"
[Image]::SHChangeNotify(0x8000, 0x1003, [IntPtr]::Zero, [IntPtr](-1)); Start-Sleep 5; Save-Screenshot "$Out\d2-all-images.png"
Update-Shell; Start-Sleep 10; Save-Screenshot "$Out\d3-assoc.png"
