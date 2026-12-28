# Everything in the Grand Hotel that promises to open something is clicked with a
# real mouse on a real desktop, and has to do it without asking anything.
param([string]$Exe = 'winthemr-engine.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
$Part = 'hotel'
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP 'wt-hotel')).FullName
. $PSScriptRoot/tools.ps1
Add-Type -AssemblyName System.Windows.Forms
Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text; using System.Threading;
// The windows somebody at the screen would see.
public class Seen { public long Handle; public uint Pid; public string Class, Title; }
public static class Desk {
  delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] struct R { public int L, T, Rt, B; }
  [DllImport("user32")] static extern bool EnumWindows(EP f, IntPtr l);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] static extern bool IsIconic(IntPtr h);
  [DllImport("user32")] static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("dwmapi")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int n);
  public static Seen[] Windows() {
    var all = new List<Seen>();
    EnumWindows((h, x) => {
      R r; int cloaked; uint p; if (!IsWindowVisible(h) || IsIconic(h)) return true;
      GetWindowRect(h, out r); DwmGetWindowAttribute(h, 14, out cloaked, 4); if (cloaked != 0 || r.Rt - r.L < 120 || r.B - r.T < 80) return true;
      var c = new StringBuilder(200); var t = new StringBuilder(200); GetClassName(h, c, 200); GetWindowText(h, t, 200); GetWindowThreadProcessId(h, out p);
      var k = c.ToString(); if (k == "Progman" || k == "WorkerW" || k == "Shell_TrayWnd" || k.StartsWith("Xaml") || k.StartsWith("tooltips")) return true;
      all.Add(new Seen { Handle = (long)h, Pid = p, Class = c.ToString(), Title = t.ToString() }); return true;
    }, IntPtr.Zero);
    return all.ToArray();
  }
  [StructLayout(LayoutKind.Sequential)] struct P { public int X, Y; }
  [DllImport("user32")] static extern IntPtr WindowFromPoint(P p);
  [DllImport("user32")] static extern IntPtr GetAncestor(IntPtr h, uint f);
  // The window a click at this place would reach.
  public static Seen At(int x, int y) { var h = GetAncestor(WindowFromPoint(new P { X = x, Y = y }), 2); uint p; GetWindowThreadProcessId(h, out p); var c = new StringBuilder(200); GetClassName(h, c, 200); return new Seen { Handle = (long)h, Pid = p, Class = c.ToString(), Title = "" }; }
  // Counts presses of the play/pause key, wherever they go.
  delegate IntPtr HP(int code, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern IntPtr SetWindowsHookEx(int id, HP f, IntPtr m, uint t);
  [DllImport("user32")] static extern IntPtr CallNextHookEx(IntPtr h, int c, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern int GetMessage(byte[] m, IntPtr h, uint a, uint b);
  [DllImport("kernel32", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandle(string n);
  static HP keep; public static volatile int Plays; public static volatile bool Listening;
  public static void Listen() {
    var t = new Thread(() => {
      keep = (c, w, l) => { if (c >= 0 && Marshal.ReadInt32(l) == 0xB3 && (long)w == 0x100) Plays++; return CallNextHookEx(IntPtr.Zero, c, w, l); };
      Listening = SetWindowsHookEx(13, keep, GetModuleHandle(null), 0) != IntPtr.Zero; var m = new byte[64]; while (GetMessage(m, IntPtr.Zero, 0, 0) > 0) { }
    });
    t.IsBackground = true; t.Start();
  }
  [DllImport("user32", SetLastError = true)] static extern IntPtr OpenInputDesktop(uint f, bool i, uint a);
  [DllImport("user32")] static extern bool CloseDesktop(IntPtr h);
  public static bool Locked() { var d = OpenInputDesktop(0, false, 1); if (d == IntPtr.Zero) return true; CloseDesktop(d); return false; }
}
'@
# The runner's Edge has never been used and would greet with a page over everything.
foreach ($key in 'HKLM:\SOFTWARE\Policies\Microsoft\Edge') { New-Item -Force $key | Out-Null; Set-ItemProperty $key HideFirstRunExperience 1 -Type DWord }
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force | Out-Null; Start-Sleep 3 } catch { Write-Host '  the desktop keeps its size' }
$client = (Get-CimInstance Win32_OperatingSystem).ProductType -eq 1
$size = [Windows.Forms.SystemInformation]::PrimaryMonitorSize
Write-Host "  $((Get-CimInstance Win32_OperatingSystem).Caption), $($size.Width) x $($size.Height)"
# From places in the picture (1920 x 1080, fills the screen) to the screen.
$k = [Math]::Max($size.Width / 1920, $size.Height / 1080)
function Close-Window($w) {
  [void][Win]::PostMessage([IntPtr]$w.Handle, 0x10, 0, 0); Start-Sleep -Milliseconds 700
  $p = Get-Process -Id $w.Pid -ErrorAction SilentlyContinue
  if ($p -and $p.ProcessName -notin 'explorer', 'winthemr-engine', 'ApplicationFrameHost', 'pwsh', 'dwm' -and @([Desk]::Windows().Handle) -contains $w.Handle) { $p | Stop-Process -Force -ErrorAction SilentlyContinue }
}
function Click([double]$X, [double]$Y) {
  $sx = [int](($size.Width - 1920 * $k) / 2 + $X * $k); $sy = [int](($size.Height - 1080 * $k) / 2 + $Y * $k)
  # Something slow from an earlier click may have come up late.
  for ($i = 0; $i -lt 6; $i++) { $top = [Desk]::At($sx, $sy); if ($top.Class -in 'Progman', 'WorkerW' -or ($top.Pid -eq (Get-Engine).Id -and $top.Class -ne '#32770')) { break }; Write-Host "  in the way: $(Describe $top) $($top.Class)"; Close-Window $top; Start-Sleep -Milliseconds 500 }
  [Win]::Move($sx - 12, $sy - 6); [Win]::Move($sx, $sy); Start-Sleep -Milliseconds 350; [Win]::Mouse(2); [Win]::Mouse(4)
}
function Get-New([long[]]$Known) { @([Desk]::Windows() | Where-Object { $_.Handle -notin $Known }) }
function Describe($w) { "$((Get-Process -Id $w.Pid -ErrorAction SilentlyContinue).ProcessName) '$($w.Title)'" }
$rows = @()
# Clicks and says what came up. `$Store`: apps that Windows Server does not have.
function Test-Opens([string]$What, [double]$X, [double]$Y, [string]$Wanted, [switch]$Store) {
  # The picture fills the screen, so a squarer screen cuts off its sides.
  if ([Math]::Abs($X - 960) * $k -gt $size.Width / 2 - 20) { Write-Host "  --    $What`: outside this screen"; $script:rows += "| $What | outside this screen | |"; return }
  Hide-Others
  $known = @([Desk]::Windows().Handle); $engine = (Get-Engine).Id; $new = @(); $found = $null; $asked = $false
  $watch = [Diagnostics.Stopwatch]::StartNew(); Click $X $Y
  while ($watch.Elapsed.TotalSeconds -lt $(if ($client) { 60 } else { 25 }) -and -not $found -and -not $asked) {
    Start-Sleep -Milliseconds 300; $new = Get-New $known
    $asked = @($new | Where-Object { $_.Pid -eq $engine -and $_.Class -eq '#32770' }).Count -gt 0
    $found = $new | Where-Object { (Describe $_) -match $Wanted } | Select-Object -First 1
  }
  $time = [Math]::Round($watch.Elapsed.TotalSeconds, 1); $said = ($new | ForEach-Object { Describe $_ }) -join ', '
  Start-Sleep -Milliseconds 700; Save-Screenshot (Join-Path $Out 'full.png')
  $from = [Drawing.Image]::FromFile((Join-Path $Out 'full.png')); $to = New-Object Drawing.Bitmap 640, ([int]($from.Height * 640 / $from.Width))
  $g = [Drawing.Graphics]::FromImage($to); $g.InterpolationMode = 'HighQualityBicubic'; $g.DrawImage($from, 0, 0, $to.Width, $to.Height)
  $to.Save((Join-Path $Out "hotel-$($What -replace '\W+', '-').jpg"), [Drawing.Imaging.ImageFormat]::Jpeg); $g.Dispose(); $to.Dispose(); $from.Dispose()
  Check "$What asks nothing" (-not $asked)
  if ($found -or $client -or -not $Store) { Check "$What opens in $time s ($said)" ([bool]$found) } else { Write-Host "  --    $What`: not on Windows Server ($said)" }
  $script:rows += "| $What | $(if ($found) { "$time s" } else { 'no' }) | $said |"
  # Only what this click brought up is closed again.
  $new = Get-New $known
  foreach ($w in $new) { Close-Window $w }
}

foreach ($f in 'MyMusic', 'MyVideos', 'MyDocuments') { $at = [Environment]::GetFolderPath($f); Write-Host "  $f is '$at', there: $([bool]($at -and (Test-Path $at)))" }
Clear-Screen
Engine apply 'builtin:grand-hotel' | Out-Null; Start-Sleep 7; Clear-Screen
$browser = 'edge|chrome|firefox|iexplore|OpenWith'
Test-Opens 'Telephone' 1330 560 'PhoneExperienceHost|Phone Link|CrossDevice' -Store
Test-Opens 'Newspapers' 345 790 $browser
[Desk]::Listen(); Start-Sleep 1; Hide-Others
Check 'the test hears keys' ([Desk]::Listening)
$before = [Desk]::Plays; Click 690 614; Start-Sleep 2
Check 'Gramophone presses play once' ([Desk]::Plays - $before -eq 1)

Click 1222 502; Start-Sleep 3
$x = 748, 1002, 1251, 1503, 1753; $y = 218, 468, 730
Test-Opens 'Files' $x[0] $y[0] '^explorer '
Test-Opens 'Browser' $x[1] $y[0] $browser
Test-Opens 'Mail' $x[2] $y[0] 'olk|Outlook|Mail|HxOutlook' -Store
Test-Opens 'Calendar' $x[3] $y[0] 'olk|Outlook|Calendar|HxCalendar' -Store
Test-Opens 'Notepad' $x[4] $y[0] '^notepad '
Test-Opens 'Photos' $x[0] $y[1] 'Photos' -Store
Test-Opens 'Music' $x[1] $y[1] '^explorer .*Music'
Test-Opens 'Videos' $x[2] $y[1] '^explorer .*Videos'
Test-Opens 'Paint' $x[3] $y[1] '^mspaint |Paint' -Store
Test-Opens 'Camera' $x[4] $y[1] 'Camera' -Store
Test-Opens 'Documents' $x[0] $y[2] '^explorer .*Documents'
Test-Opens 'Downloads' $x[1] $y[2] '^explorer .*Downloads'
Test-Opens 'Calculator' $x[2] $y[2] 'Calculator' -Store
Test-Opens 'Store' $x[3] $y[2] 'Store' -Store
Test-Opens 'Settings' $x[4] $y[2] 'Settings'

Hide-Others; Click 500 810; Start-Sleep 3; Click 1709 594; Start-Sleep 4
Test-Opens 'Library' 1436 378 '^explorer .*Documents'
Test-Opens 'Cinema' 1436 490 '^explorer .*Videos'
Test-Opens 'Engine room' 1436 602 'Settings'
# Last, because nothing can be seen afterwards.
Hide-Others; Check 'not locked before' (-not [Desk]::Locked()); Click 1436 712
$locked = $false; for ($i = 0; $i -lt 30 -and -not $locked; $i++) { Start-Sleep -Milliseconds 500; $locked = [Desk]::Locked() -or [bool](Get-Process LogonUI -ErrorAction SilentlyContinue) }
Check 'Good night locks the PC' $locked
$rows | ForEach-Object { Write-Host $_ }
if ($env:GITHUB_STEP_SUMMARY) { @('| Click | Opened after | Windows |', '|---|---|---|') + $rows | Add-Content $env:GITHUB_STEP_SUMMARY }
Get-Content (Join-Path $env:WINTHEMR_DATA 'logs\engine.log') -Tail 15 -ErrorAction SilentlyContinue
Engine restore | Out-Null; Engine quit | Out-Null
Remove-Item (Join-Path $Out '*.png') -ErrorAction SilentlyContinue
if ($script:failed) { exit 1 }
