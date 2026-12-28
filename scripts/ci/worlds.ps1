# Built-in worlds on a real desktop: two sizes, by day and by night, with icons,
# the taskbar and a real mouse. The pictures are for looking at; the checks only
# make sure that each world runs, moves and costs little.
param([Parameter(Mandatory)][string]$Worlds, [string]$Exe = 'winthemr-engine.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
$Part = 'worlds'
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP 'wt-worlds')).FullName
. $PSScriptRoot/tools.ps1
Add-Type -AssemblyName System.Windows.Forms
# What a hand does in each world, in parts of the screen: from x, y to x, y; the same place twice is a click.
$hands = @{
  'pocket-harbour' = @(@(0.283, 0.86, 0.32, 0.55), @(0.371, 0.90, 0.371, 0.90), @(0.69, 0.87, 0.69, 0.87))
  'tide-pool' = @(@(0.68, 0.40, 0.68, 0.40), @(0.31, 0.585, 0.24, 0.50), @(0.766, 0.55, 0.766, 0.55))
  'toy-shelf' = @(@(0.297, 0.79, 0.297, 0.79), @(0.766, 0.77, 0.62, 0.60), @(0.90, 0.79, 0.90, 0.79))
  'grand-hotel' = @(@(0.515, 0.565, 0.515, 0.565), @(0.60, 0.45, 0.60, 0.45), @(0.26, 0.75, 0.26, 0.75), @(0.89, 0.55, 0.89, 0.55))
}
function Small([string]$Name, [int]$Wide = 1100) {
  Save-Screenshot (Join-Path $Out 'full.png')
  $from = [Drawing.Image]::FromFile((Join-Path $Out 'full.png')); $to = New-Object Drawing.Bitmap $Wide, ([int]($from.Height * $Wide / $from.Width))
  $g = [Drawing.Graphics]::FromImage($to); $g.InterpolationMode = 'HighQualityBicubic'; $g.DrawImage($from, 0, 0, $to.Width, $to.Height)
  $to.Save((Join-Path $Out "$Name.jpg"), [Drawing.Imaging.ImageFormat]::Jpeg); $g.Dispose(); $to.Dispose(); $from.Dispose()
}
# Windows 11 has no Set-DisplayResolution; there the desktop keeps its own size.
function Resize([int]$W, [int]$H) { try { Set-DisplayResolution -Width $W -Height $H -Force | Out-Null } catch { Write-Host "  no size $W x $H`: $_" }; Start-Sleep 4 }

$desk = [Environment]::GetFolderPath('Desktop')
foreach ($n in 'Holiday plans.txt', 'Budget.xlsx', 'Recipes.docx', 'Photo.png') { Set-Content (Join-Path $desk $n) 'x' }
New-Item -ItemType Directory -Force (Join-Path $desk 'Work') | Out-Null
# Otherwise the host sets the clock right again at once.
Stop-Service vmictimesync, w32time -Force -ErrorAction SilentlyContinue
$clock = [Diagnostics.Stopwatch]::StartNew(); $began = Get-Date
function Set-Hour([string]$At) { Set-Date ([datetime]::Today.Add([timespan]$At)) | Out-Null }
Clear-Screen
foreach ($id in $Worlds -split '[, ]+') {
  Write-Host "$id"
  Set-Hour '10:09'; Resize 1920 1080
  $W = [Windows.Forms.SystemInformation]::PrimaryMonitorSize.Width; $H = [Windows.Forms.SystemInformation]::PrimaryMonitorSize.Height
  [Win]::Move([int]($W * 0.5), 20)
  Engine apply "builtin:$id" | Out-Null; Start-Sleep 7; Clear-Screen
  $a = Shot 'a' -AsIs; Small "$id-1080-a"; Start-Sleep 5; $b = Shot 'b' -AsIs; Small "$id-1080-b"
  Check "$id is on screen" ([Pic]::Colors($a) -gt 300)
  # These hold still until something touches them.
  if ($id -notin 'linen', 'basalt', 'toy-shelf') { Check "$id moves" ([Pic]::Diff($a, $b) -gt 0.01) }
  $n = 0
  foreach ($move in $hands[$id]) {
    $n++; $x0 = $move[0] * $W; $y0 = $move[1] * $H; $x1 = $move[2] * $W; $y1 = $move[3] * $H
    [Win]::Move([int]($x0 - 30), [int]($y0 - 10)); [Win]::Move([int]$x0, [int]$y0); Start-Sleep -Milliseconds 350; [Win]::Mouse(2)
    if ($x0 -ne $x1 -or $y0 -ne $y1) { 1..12 | ForEach-Object { [Win]::Move([int]($x0 + ($x1 - $x0) * $_ / 12), [int]($y0 + ($y1 - $y0) * $_ / 12)) }; Start-Sleep -Milliseconds 300; Small "$id-hand-$n-held" }
    [Win]::Mouse(4); Start-Sleep -Milliseconds 700; Small "$id-hand-$n"; Start-Sleep 2
  }
  [Win]::Move([int]($W * 0.5), 20)
  Measure-Cost $id 12 | Out-Null
  Set-Hour '21:40'; Start-Sleep 70; Small "$id-1080-night"
  Set-Hour '10:09'; Resize 1366 768; Start-Sleep 4; Clear-Screen; Start-Sleep 62; Small "$id-768"
}
Engine restore | Out-Null; Engine quit | Out-Null
Set-Date ($began + $clock.Elapsed) | Out-Null
Remove-Item (Join-Path $Out '*.png')
if ($script:failed) { exit 1 }
