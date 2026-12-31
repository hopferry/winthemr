# Icons that grow under the pointer and the wheel for the volume, on the real
# taskbar. Nothing may keep drawing, and nothing may be left behind.
param([string]$Bin, [string]$Out)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/shell.ps1"
$script:HookExe = (Resolve-Path "$Bin/winthemr-hook.exe").Path
$env:WINTHEMR_DATA = Join-Path $env:RUNNER_TEMP 'wt-hover'
Enable-CrashDumps "$Out/dumps"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class WtHand {
  [DllImport("user32")] static extern void mouse_event(uint flags, int x, int y, int data, UIntPtr extra);
  [DllImport("user32")] static extern bool SystemParametersInfoW(uint action, uint param, IntPtr data, uint flags);
  [DllImport("user32")] static extern bool GetCursorPos(out Spot at);
  struct Spot { public int X, Y; }
  // Small steps of real mouse input. The taskbar hears next to nothing of
  // SetCursorPos. Pointer speed can bend a step, so each starts from where it is.
  public static void To(int x, int y) {
    Spot at; GetCursorPos(out at);
    int fromX = at.X, fromY = at.Y, steps = Math.Max(1, Math.Max(Math.Abs(x - fromX), Math.Abs(y - fromY)) / 12);
    for (int i = 1; i <= steps + 4; i++) {
      int n = Math.Min(i, steps);
      GetCursorPos(out at);
      mouse_event(1, fromX + (x - fromX) * n / steps - at.X, fromY + (y - fromY) * n / steps - at.Y, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(8);
    }
  }
  public static void Wheel(int delta) { mouse_event(0x800, 0, 0, delta, UIntPtr.Zero); }
  public static void Animations(bool on) { SystemParametersInfoW(0x1043, 0, (IntPtr)(on ? 1 : 0), 3); }
}
'@
function Get-Hover { (Invoke-Hook status).explorer.hover }
function Get-Button([string]$Id) {
  $bar = [Windows.Automation.AutomationElement]::FromHandle([WtShell]::FindWindowW('Shell_TrayWnd', $null))
  foreach ($e in $bar.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition)) { if ($e.Current.AutomationId -eq $Id) { return $e.Current.BoundingRectangle } }
}
function Move-Away { [WtHand]::To($x, 300); Start-Sleep 2 }

Save-StockLook
$explorer = [WtShell]::TaskbarPid()
$files = Get-Button 'Appid: Microsoft.Windows.Explorer'; if (-not $files) { $files = Get-Button 'StartButton' }
$x = [int]($files.X + $files.Width / 2); $y = [int]($files.Y + $files.Height / 2)
function Measure-Idle { $p = Get-Process -Id $explorer; $a = $p.TotalProcessorTime.TotalMilliseconds; Start-Sleep 5; $p.Refresh(); [Math]::Round(($p.TotalProcessorTime.TotalMilliseconds - $a) / 50, 2) }
$quiet = Measure-Idle
[WtHand]::Animations($true); Start-Sleep 1  # off on servers, and the hook respects that

Write-Host '== growing, on the taskbar of Windows itself'
Set-Style @{ taskbar = @{ styled = $false; magnify = 1.5; wheel = 'volume' } }
$s = Invoke-Hook attach
Assert-That ($script:HookExit -eq 0 -and $s.explorer.attached) 'attached for this alone'
Assert-That ($s.explorer.usualBar) 'the bar has its usual shape'
$h = Get-Hover
Write-Host ($h | ConvertTo-Json -Compress)
Assert-That ($h.bars -ge 1 -and $h.pictures -ge 2) "found $($h.pictures) pictures on $($h.bars) bars"
Assert-That ($h.taken -eq 0) 'Windows has no transform of its own on them'
[WtHand]::To($x, $y); Start-Sleep 2
$h = Get-Hover; Save-Screenshot "$Out/grown.png"
Assert-That ($h.largest -gt 1.2 -and $h.largest -le 1.5) "a picture grew to $($h.largest)"
Assert-That (-not $h.moving) 'and then it stopped drawing'
$changed = Compare-Area "$Out/stock.png" "$Out/grown.png" ([int]$files.X) -48 ([int]$files.Width) 48
Assert-That ($changed -gt 3) "it shows ($changed%)"
Move-Away
$h = Get-Hover
Assert-That ($h.largest -eq 1 -and -not $h.moving) 'small again, and quiet'
Assert-Stock 'after-growing'

Write-Host '== the wheel'
[WtHand]::To($x, $y); Start-Sleep 1
$before = (Get-Hover).notches
# With time between them, as from a hand: Windows adds up turns that come at once.
foreach ($delta in 120, -120, 30, 30, 30, 30, 30, 30, 30, 30) { [WtHand]::Wheel($delta); Start-Sleep -Milliseconds 60 }; Start-Sleep 1
$turned = (Get-Hover).notches - $before
Assert-That ($turned -eq 4) "two notches and eight quarters are $turned"
$clock = [int]$width - 60
[WtHand]::To($clock, $y); Start-Sleep 1; $before = (Get-Hover).notches
[WtHand]::Wheel(120); [WtHand]::Wheel(-120); Start-Sleep 1
Assert-That ((Get-Hover).notches -eq $before) 'not over the clock'
Move-Away; Start-Sleep 3  # the volume display goes away again

Write-Host '== back and forth'
$p = Get-Process -Id $explorer; $mb = $p.PrivateMemorySize64 / 1MB; $handles = $p.HandleCount
foreach ($round in 1..25) { foreach ($to in ($x - 200), $x, ($x + 200)) { [WtHand]::To($to, $y); Start-Sleep -Milliseconds 30 }; [WtHand]::To($x, 300); Start-Sleep -Milliseconds 30 }
Move-Away
$p = Get-Process -Id $explorer; $grew = [Math]::Round($p.PrivateMemorySize64 / 1MB - $mb, 1)
Assert-That ($grew -lt 12 -and $p.HandleCount - $handles -lt 60) "memory grew by $grew MB, handles by $($p.HandleCount - $handles)"
$idle = Measure-Idle
Assert-That ($idle -lt $quiet + 3 -and -not (Get-Hover).moving) "idle Explorer uses $idle% of one core, $quiet% without the hook"

Write-Host '== without animations in Windows'
[WtHand]::Animations($false); Start-Sleep 1
[WtHand]::To($x, $y); Start-Sleep 1
Assert-That ((Get-Hover).largest -eq 1) 'nothing grows'
Move-Away; [WtHand]::Animations($true); Start-Sleep 1

Write-Host '== changed and taken away while a picture is large'
foreach ($i in 1..6) {
  [WtHand]::To($x, $y - 200); [WtHand]::To($x, $y); Start-Sleep -Milliseconds 40  # in the middle of growing
  Set-Style @{ taskbar = @{ styled = $i % 2 -eq 0; mode = 'floating'; margin = 8; radius = 12; background = @{ type = 'solid'; color = '#203040FF' }; magnify = 1.3 + $i / 20 } }
  Invoke-Hook reload | Out-Null
  Assert-That ($script:HookExit -eq 0) "reload $i"
}
[WtHand]::To($x + 1, $y); Start-Sleep 1; Save-Screenshot "$Out/grown-styled.png"
Assert-That ((Get-Hover).largest -gt 1.1) 'still grows after reloads'
Invoke-Hook detach | Out-Null
Assert-That ($script:HookExit -eq 0) 'detached with the pointer on a picture'
Move-Away
Assert-Stock 'detached'
Assert-That ([WtShell]::TaskbarPid() -eq $explorer) 'Explorer is the same process'
$loaded = @((Get-Process -Id $explorer).Modules | Where-Object ModuleName -eq 'winthemr_shell.dll')
Assert-That ($loaded.Count -eq 0) 'the DLL left Explorer'
Complete-Test $Out $Bin
