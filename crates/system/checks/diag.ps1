# TEMPORARY: how to make Explorer show a folder's new picture every time.
param([string]$Out)
$ErrorActionPreference = 'Continue'
$Out = (New-Item -ItemType Directory -Force $Out).FullName
. "$PSScriptRoot\windows.ps1"
. "$PSScriptRoot\..\..\..\scripts\ci\desktop.ps1"
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Tell { [DllImport("shell32", CharSet = CharSet.Unicode)] public static extern void SHChangeNotify(int e, uint f, string a, string b); }
"@
$desk = [Environment]::GetFolderPath('Desktop')
$colors = [ordered]@{ now = 'FF0000'; again = '00FF00'; flagfirst = '0000FF'; date = 'FF00FF'; dir = '00FFFF' }
foreach ($v in $colors.Keys) {
  $bmp = New-Object Drawing.Bitmap 48, 48; $g = [Drawing.Graphics]::FromImage($bmp); $g.Clear([Drawing.ColorTranslator]::FromHtml("#$($colors[$v])")); $g.Dispose()
  $s = [IO.File]::Create("$env:RUNNER_TEMP\$v.ico"); [Drawing.Icon]::FromHandle($bmp.GetHicon()).Save($s); $s.Close()
}
function Item($path) { [Tell]::SHChangeNotify(0x2000, 0x1005, $path, $null) }
Clear-Desktop; Set-Start $false
foreach ($round in 1..12) {
  $made = foreach ($n in 1..4) { foreach ($v in $colors.Keys) { $f = "$desk\$round$v$n"; New-Item -ItemType Directory $f | Out-Null; [pscustomobject]@{ V = $v; Path = $f } } }
  Start-Sleep 5
  foreach ($m in $made) {
    $v = $m.V; $f = $m.Path; $was = (Get-Item $f).LastWriteTime
    if ($v -eq 'flagfirst') { (Get-Item $f).Attributes = 'ReadOnly,Directory' }
    [IO.File]::WriteAllText("$f\desktop.ini", "[.ShellClassInfo]`r`nIconResource=$env:RUNNER_TEMP\$v.ico,0`r`n"); (Get-Item "$f\desktop.ini" -Force).Attributes = 'Hidden,System'
    if ($v -ne 'flagfirst') { (Get-Item $f).Attributes = 'ReadOnly,Directory' }
    if ($v -ne 'date') { [IO.Directory]::SetLastWriteTime($f, $was) }
    Item $f
  }
  # What a theme with system icons does right after.
  if ($round % 2) { Update-Shell }
  Start-Sleep -Milliseconds 600
  foreach ($m in $made) { if ($m.V -eq 'again') { Item $m.Path } }
  [Tell]::SHChangeNotify(0x1000, 0x1005, $desk, $null)
  Start-Sleep 6; $shot = "$Out\$round.png"; Save-Screenshot $shot
  $bmp = New-Object Drawing.Bitmap $shot; $n = @{}
  for ($x = 0; $x -lt 1024; $x += 4) { for ($y = 0; $y -lt 720; $y += 4) { $n[$bmp.GetPixel($x, $y).Name.Substring(2).ToUpper()]++ } }
  $bmp.Dispose()
  Write-Host "DIAG round $round assoc $($round % 2) $(($colors.Keys | ForEach-Object { "$_=$([int]$n[$colors[$_]])" }) -join ' ')"
  $made | ForEach-Object { Remove-Item $_.Path -Recurse -Force }; Start-Sleep 2
}
exit 0
