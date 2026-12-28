# TEMPORARY: how to make Explorer show a folder's new picture every time.
param([string]$Out)
$ErrorActionPreference = 'Continue'
$Out = (New-Item -ItemType Directory -Force $Out).FullName
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Tell {
  [DllImport("shell32", CharSet = CharSet.Unicode)] public static extern void SHChangeNotify(int e, uint f, string a, string b);
  [DllImport("shell32", CharSet = CharSet.Unicode)] static extern int SHGetSetFolderCustomSettings(ref Settings s, string path, uint how);
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Settings { public int size; public uint mask; public IntPtr id; public IntPtr web; public uint nweb; public IntPtr ver; public IntPtr tip; public uint ntip; public IntPtr clsid; public uint flags; public string icon; public uint nicon; public int index; public IntPtr logo; public uint nlogo; }
  public static int Custom(string folder, string ico) { var s = new Settings(); s.size = Marshal.SizeOf(s); s.mask = 0x10; s.icon = ico; return SHGetSetFolderCustomSettings(ref s, folder, 2); }
}
"@
$desk = [Environment]::GetFolderPath('Desktop')
$ico = "$env:RUNNER_TEMP\m.ico"
$bmp = New-Object Drawing.Bitmap 48, 48; $g = [Drawing.Graphics]::FromImage($bmp); $g.Clear([Drawing.Color]::Magenta); $g.Dispose()
$s = [IO.File]::Create($ico); [Drawing.Icon]::FromHandle($bmp.GetHicon()).Save($s); $s.Close()
$scratch = New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\scratch"
function Item($path) { [Tell]::SHChangeNotify(0x2000, 0x1005, $path, $null) }
# Only the first column of icons is always free of other windows.
function Seen { $shot = "$Out\$($args[0]).png"; Save-Screenshot $shot; $bmp = New-Object Drawing.Bitmap $shot; $n = 0
  for ($x = 0; $x -lt 1024; $x += 4) { for ($y = 0; $y -lt 720; $y += 4) { if ($bmp.GetPixel($x, $y).Name -eq 'ffff00ff') { $n++ } } }; $bmp.Dispose(); [int]($n / 144) }
Get-ChildItem ([Environment]::GetFolderPath('CommonDesktopDirectory')) -Filter *.lnk | Remove-Item -Force
Clear-Desktop; Set-Start $false
foreach ($round in 1..24) {
  $bump = $round % 2 -eq 0
  $made = 1..4 | ForEach-Object { (New-Item -ItemType Directory "$desk\$round-$_").FullName }
  Start-Sleep 4
  foreach ($f in $made) {
    $was = (Get-Item $f).LastWriteTime
    [IO.File]::WriteAllText("$f\desktop.ini", "[.ShellClassInfo]`r`nIconResource=$ico,0`r`n"); (Get-Item "$f\desktop.ini" -Force).Attributes = 'Hidden,System'
    (Get-Item $f).Attributes = 'ReadOnly,Directory'; [IO.Directory]::SetLastWriteTime($f, $was)
  }
  if ($bump) { [void][Tell]::Custom($scratch.FullName, $ico) }
  $made | ForEach-Object { Item $_ }
  Start-Sleep 4; $on = Seen "$round-on"
  # And back, the way a restore does it.
  foreach ($f in $made) { $was = (Get-Item $f).LastWriteTime; Remove-Item "$f\desktop.ini" -Force; (Get-Item $f).Attributes = 'Directory'; [IO.Directory]::SetLastWriteTime($f, $was) }
  if ($bump) { [void][Tell]::Custom($scratch.FullName, $ico) }
  $made | ForEach-Object { Item $_ }
  Start-Sleep 4; $off = Seen "$round-off"
  # Does the bump help afterwards, too?
  Write-Host "DIAG round $round bump $bump on $on of 4, left after restore $off"
  $made | ForEach-Object { Remove-Item $_ -Recurse -Force }; Start-Sleep 1
}
exit 0
