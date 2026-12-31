# An icon pack on the real taskbar: on the Windows look, with a tint, for
# programs that start later, at a higher scale, and gone after detaching.
param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-icons'
Enable-CrashDumps "$Out/dumps"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -ReferencedAssemblies System.Runtime.InteropServices @'
using System; using System.Runtime.InteropServices;
public static class WtScale {
  [DllImport("user32")] static extern bool SystemParametersInfoW(uint action, int param, IntPtr data, uint flags);
  // Steps from the recommended scale, as the Settings app does it.
  public static void Set(int steps) { SystemParametersInfoW(0x009F, steps, IntPtr.Zero, 1); }
}
'@

# Where the taskbar's app buttons are, by app; with -Own also those of Windows.
function Get-Buttons([switch]$Own) {
  $bar = [Windows.Automation.AutomationElement]::FromHandle([WtShell]::FindWindowW('Shell_TrayWnd', $null))
  $found = @{}
  foreach ($e in $bar.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition)) {
    $id = $e.Current.AutomationId
    if ($id -like 'Appid: *') { $found[$id.Substring(7)] = $e.Current.BoundingRectangle }
    elseif ($Own -and $id -in 'StartButton', 'SearchButton', 'TaskViewButton', 'WidgetsButton') { $found[$id] = $e.Current.BoundingRectangle }
  }
  $found
}
# How much of the middle of a button has the test picture's colour.
function Get-Share([string]$Picture, $Rect, [Drawing.Color]$Color) {
  $bmp = [Drawing.Bitmap]::new((Resolve-Path $Picture).Path); $hit = 0; $all = 0
  $cx = $Rect.X + $Rect.Width / 2; $cy = $Rect.Y + $Rect.Height / 2
  for ($y = [int]$cy - 9; $y -lt $cy + 9; $y++) { for ($x = [int]$cx - 9; $x -lt $cx + 9; $x++) {
    $p = $bmp.GetPixel($x, $y); $all++
    if ([Math]::Abs($p.R - $Color.R) + [Math]::Abs($p.G - $Color.G) + [Math]::Abs($p.B - $Color.B) -lt 30) { $hit++ }
  } }
  $bmp.Dispose(); [int](100 * $hit / $all)
}
# The apps whose buttons moved by more than a pixel or have another colour.
function Compare-Buttons([string]$A, $RectsA, [string]$B, $RectsB) {
  $one = [Drawing.Bitmap]::new((Resolve-Path $A).Path); $two = [Drawing.Bitmap]::new((Resolve-Path $B).Path)
  $mean = { param($Bmp, $R)
    $sum = 0, 0, 0; $n = 0
    for ($y = [int]$R.Y + 8; $y -lt $R.Y + 38; $y++) { for ($x = [int]$R.X + 4; $x -lt $R.X + 40; $x++) { $p = $Bmp.GetPixel($x, $y); $sum[0] += $p.R; $sum[1] += $p.G; $sum[2] += $p.B; $n++ } }
    $sum | ForEach-Object { $_ / $n } }
  foreach ($app in @($RectsA.Keys) + @($RectsB.Keys) | Sort-Object -Unique) {
    $p = $RectsA[$app]; $q = $RectsB[$app]
    if ($null -eq $p -or $null -eq $q -or [Math]::Abs($p.X - $q.X) -gt 1.5) { $app; continue }
    $c = & $mean $one $p; $d = & $mean $two $q
    if ([Math]::Abs($c[0] - $d[0]) + [Math]::Abs($c[1] - $d[1]) + [Math]::Abs($c[2] - $d[2]) -gt 9) { $app }
  }
  $one.Dispose(); $two.Dispose()
}
function New-Picture([string]$Path, [Drawing.Color]$Color, [string]$Letter) {
  $bmp = [Drawing.Bitmap]::new(256, 256); $g = [Drawing.Graphics]::FromImage($bmp); $g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAlias'
  $g.FillEllipse([Drawing.SolidBrush]::new($Color), 6, 6, 244, 244)
  $g.DrawEllipse([Drawing.Pen]::new([Drawing.Color]::FromArgb(40, 30, 50), 12), 12, 12, 232, 232)
  $f = [Drawing.StringFormat]::new(); $f.Alignment = 'Center'; $f.LineAlignment = 'Center'
  $g.DrawString($Letter, [Drawing.Font]::new('Segoe UI', [float]80, [Drawing.FontStyle]::Bold), [Drawing.Brushes]::White, [Drawing.RectangleF]::new(0, 0, 256, 256), $f)
  $bmp.Save($Path); $g.Dispose(); $bmp.Dispose()
}

Save-StockLook -SearchIcon
$before = Get-Buttons
$before.Keys | Sort-Object | ForEach-Object { Write-Host "button: $_" }
$pack = Join-Path $env:WINTHEMR_DATA 'pack'
New-Item -ItemType Directory -Force $pack | Out-Null
$orange = [Drawing.Color]::FromArgb(232, 112, 42); $teal = [Drawing.Color]::FromArgb(24, 140, 130); $rose = [Drawing.Color]::FromArgb(206, 62, 106)
New-Picture "$pack\files.png" $orange 'F'; New-Picture "$pack\web.png" $teal 'W'; New-Picture "$pack\late.png" $rose 'P'
New-Picture "$env:RUNNER_TEMP\outside.png" $rose 'X'; Set-Content "$pack\broken.png" 'not a picture'
$icons = @{ 'explorer.exe' = "$pack\files.png"; 'Microsoft.Windows.Explorer' = "$pack\files.png"; 'msedge' = "$pack\web.png"; 'pwsh.exe' = "$pack\late.png"
            'notepad.exe' = "$env:RUNNER_TEMP\outside.png"; 'microsoft.windowsstore' = "$pack\broken.png"; 'nobody.exe' = "$pack\gone.png" }
$files = 'Microsoft.Windows.Explorer'

Write-Host '== icons on the Windows look'
Set-Style @{ taskbar = @{ styled = $false }; icons = $icons }
$r = Invoke-Hook attach
Assert-That ($script:HookExit -eq 0 -and $r.explorer.attached) 'attached for icons alone'
Assert-That (@($r.warnings).Count -eq 2) "says what it could not use: $($r.warnings)"
Select-Notepad; [void][WtShell]::SetCursorPos(5, 300); Start-Sleep 1
Save-Screenshot "$Out/plain.png"
$now = $plain = Get-Buttons
$share = Get-Share "$Out/plain.png" $now[$files] $orange
Assert-That ($share -gt 40) "File Explorer has its new picture ($share%)"
$share = Get-Share "$Out/plain.png" $now['MSEdge'] $teal
Assert-That ($share -gt 40) "Edge has its new picture ($share%)"
$changed = Compare-Area "$Out/stock.png" "$Out/plain.png" 0 -48 ($width - 240) 48
Assert-That ($changed -gt 0.5 -and $changed -lt 4) "nothing else changed ($changed%)"

Write-Host "== Windows' own buttons, and Start"
$own = $icons.Clone()
$own['wt:start'] = "$pack\late.png"; $own['wt:search'] = "$pack\web.png"; $own['wt:taskview'] = "$pack\files.png"; $own['wt:widgets'] = "$pack\late.png"
Set-Style @{ taskbar = @{ styled = $false }; icons = $own; iconsInStart = $true }
$r = Invoke-Hook reload
Assert-That ($script:HookExit -eq 0 -and $r.explorer.attached -and $r.start.attached) 'attached to the taskbar and Start for icons alone'
[void][WtShell]::SetCursorPos(5, 300); Start-Sleep 2
Save-Screenshot "$Out/own.png"
$at = Get-Buttons -Own
$seen = 0
foreach ($b in @{ id = 'StartButton'; color = $rose }, @{ id = 'SearchButton'; color = $teal }, @{ id = 'TaskViewButton'; color = $orange }) {
  if (-not $at[$b.id]) { Write-Host "this taskbar has no $($b.id)"; continue }
  # In a search box the picture is at the left, not in the middle.
  $place = $at[$b.id]; if ($place.Width -gt 100) { $place = [Windows.Rect]::new($place.X, $place.Y, 42, $place.Height) }
  $share = Get-Share "$Out/own.png" $place $b.color; $seen++
  Assert-That ($share -gt 35) "$($b.id) has its new picture ($share%)"
}
Assert-That ($seen -ge 2) "Windows' own buttons are there ($seen)"
Open-Start
Save-Screenshot "$Out/own-start.png"
$s = Invoke-Hook status
$tiles = @($s.start.apps.PSObject.Properties | Where-Object { $_.Value })
Assert-That ($tiles.Count -ge 1) "Start shows our pictures ($($tiles.Name -join ', '))"
Close-Start
Set-Style @{ taskbar = @{ styled = $false }; icons = $icons }
$r = Invoke-Hook reload
Assert-That ($script:HookExit -eq 0 -and -not (Invoke-Hook status).start.attached) 'Start is left alone again'
Select-Notepad; [void][WtShell]::SetCursorPos(5, 300); Start-Sleep 1
Save-Screenshot "$Out/own-gone.png"
$changed = Compare-Area "$Out/plain.png" "$Out/own-gone.png" 0 -48 ($width - 240) 48
Assert-That ($changed -lt 0.5) "Windows' own buttons are back ($changed%)"

Write-Host '== a program that starts later, with badge, progress and flashing'
# A hidden console would hide the window as well.
$form = Start-Process pwsh -PassThru -NoNewWindow -ArgumentList '-NoProfile', '-File', "$PSScriptRoot/badge.ps1"
Start-Sleep 7
Save-Screenshot "$Out/badge.png"
$late = Get-Buttons
$new = @($late.Keys | Where-Object { $_ -notin $before.Keys })
Write-Host "new: $new"
$share = if ($new) { Get-Share "$Out/badge.png" $late[$new[0]] $rose } else { 0 }
Assert-That ($share -gt 25) "a new button gets its picture ($share%)"
Stop-Process -Id $form.Id -Force; Start-Sleep 2

Write-Host '== only a tint'
foreach ($tint in @{ name = 'dark'; color = '#1E2A2ECC'; text = '#F2EFE6FF' }, @{ name = 'light'; color = '#F3E9D8CC'; text = '#2B2622FF' }) {
  Set-WindowsMode -Dark:($tint.name -eq 'dark')
  Set-Style @{ taskbar = @{ styled = $true; mode = 'full'; background = @{ type = 'glass'; blur = 20; tint = $tint.color }; text = $tint.text }; icons = $icons }
  Invoke-Hook reload | Out-Null
  Assert-That ($script:HookExit -eq 0) "$($tint.name): reloaded"
  Select-Notepad; [void][WtShell]::SetCursorPos(5, 300); Start-Sleep 1
  Save-Screenshot "$Out/tint-$($tint.name).png"
  $share = Get-Share "$Out/tint-$($tint.name).png" (Get-Buttons)[$files] $orange
  Assert-That ($share -gt 40) "$($tint.name): the pictures stay ($share%)"
}

Write-Host '== a dark taskbar with light apps'
Set-WindowsMode -Dark -LightApps
Set-Style @{ taskbar = @{ styled = $true; mode = 'full'; background = @{ type = 'glass'; blur = 20; tint = '#1E2A2ECC' }; text = '#F2EFE6FF' }; icons = $icons }
Invoke-Hook reload | Out-Null; Select-Notepad; Start-Sleep 1
Save-Screenshot "$Out/mixed.png"
Set-Style @{ taskbar = @{ styled = $false }; icons = $icons }
# The other way round, first the way Windows does it.
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
Set-ItemProperty $key AppsUseLightTheme 0 -Type DWord; Set-ItemProperty $key SystemUsesLightTheme 1 -Type DWord
[WtShell]::Announce('ImmersiveColorSet'); Start-Sleep 2
Invoke-Hook reload | Out-Null; Save-Screenshot "$Out/mixed-stock.png"
Set-Style @{ taskbar = @{ styled = $true; mode = 'full'; background = @{ type = 'glass'; blur = 20; tint = '#F3E9D8CC' }; text = '#2B2622FF' }; icons = $icons }
Invoke-Hook reload | Out-Null; Start-Sleep 1; Save-Screenshot "$Out/mixed-light.png"

Write-Host '== detach'
Invoke-Hook detach | Out-Null
Set-WindowsMode
Assert-Stock 'detached'
$detached = Get-Buttons

Write-Host '== a higher scale'
Set-Style @{ taskbar = @{ styled = $false }; icons = $icons }
Invoke-Hook attach | Out-Null
[WtScale]::Set(1); Start-Sleep 5
$scaled = Get-Buttons
Save-Screenshot "$Out/scaled.png"
Write-Host "button width $($before[$files].Width) -> $($scaled[$files].Width)"
$share = Get-Share "$Out/scaled.png" $scaled[$files] $orange
Assert-That ($share -gt 40) "the pictures survive a new scale ($share%)"
[WtScale]::Set(0); Start-Sleep 4
# After such a round trip Explorer leaves everything a fraction of a pixel off,
# also without us, so buttons are compared by place and average colour.
Select-Notepad; Start-Sleep 1
Save-Screenshot "$Out/unscaled.png"
$now = Get-Buttons
$other = Compare-Buttons "$Out/plain.png" $plain "$Out/unscaled.png" $now
Assert-That (-not $other) "back at the first scale all buttons are as before ($other)"
Invoke-Hook detach | Out-Null
Assert-That ($script:HookExit -eq 0) 'detached after a change of scale'
Select-Notepad; Start-Sleep 1
Save-Screenshot "$Out/detached-scaled.png"
$other = Compare-Buttons "$Out/detached.png" $detached "$Out/detached-scaled.png" (Get-Buttons)
Assert-That (-not $other) "every button has its own picture again ($other)"
$other = @(Compare-Buttons "$Out/unscaled.png" $now "$Out/detached-scaled.png" (Get-Buttons)) | Sort-Object
Assert-That ("$other" -eq "$files MSEdge" -or "$other" -eq "MSEdge $files") "the comparison sees our pictures ($other)"
Complete-Test $Out $Bin
