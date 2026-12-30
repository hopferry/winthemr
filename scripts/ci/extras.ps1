# Drives the dock, Start menu, mouse effects and window styling on a real
# desktop with real input, takes pictures and checks what happened.
param([ValidateSet('dock', 'explorer', 'start', 'fx', 'windows', 'arrange')][string]$Part, [string]$Exe = 'extras.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
. $PSScriptRoot/desktop.ps1
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$work = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP "wt-$Part")).FullName
$env:WINTHEMR_DATA = $work

Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Threading;
public static class In {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rt, B; public int W { get { return Rt - L; } } public int H { get { return B - T; } } }
  [StructLayout(LayoutKind.Sequential)] struct MI { public int dx, dy; public uint data, flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Sequential)] struct KI { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] struct U { [FieldOffset(0)] public MI m; [FieldOffset(0)] public KI k; }
  [StructLayout(LayoutKind.Sequential)] struct I { public uint type; public U u; }
  [StructLayout(LayoutKind.Sequential)] struct ABD { public int size; public IntPtr h; public uint msg, edge; public R rc; public IntPtr l; }
  delegate bool EP(IntPtr h, IntPtr l);
  [DllImport("user32")] static extern uint SendInput(uint n, I[] i, int s);
  [DllImport("user32")] static extern bool EnumWindows(EP f, IntPtr l);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32")] static extern int GetSystemMetrics(int i);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32", CharSet = CharSet.Unicode)] public static extern IntPtr GetProp(IntPtr h, string n);
  [DllImport("user32")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] public static extern bool ShowWindowAsync(IntPtr h, int how);
  [DllImport("dwmapi")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int size);
  // What people see of a window, without its invisible edges.
  public static R Frame(IntPtr h) { R r; DwmGetWindowAttribute(h, 9, out r, 16); return r; }
  [DllImport("user32")] static extern bool SystemParametersInfo(uint a, uint b, ref R r, uint f);
  [DllImport("shell32")] static extern IntPtr SHAppBarMessage(uint m, ref ABD d);
  public static R WorkArea() { var r = new R(); SystemParametersInfo(48, 0, ref r, 0); return r; }
  public static int TaskbarState() { var d = new ABD(); d.size = Marshal.SizeOf(d); return (int)SHAppBarMessage(4, ref d); }
  public static void SetTaskbarState(int s) { var d = new ABD(); d.size = Marshal.SizeOf(d); d.h = FindWindow("Shell_TrayWnd", null); d.l = (IntPtr)s; SHAppBarMessage(10, ref d); }
  public static R Rect(IntPtr h) { R r; GetWindowRect(h, out r); return r; }
  public static string Text(IntPtr h) { var s = new StringBuilder(256); GetWindowText(h, s, 256); return s.ToString(); }
  public static string Class(IntPtr h) { var s = new StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
  public static uint Pid(IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return p; }
  public static IntPtr[] Windows(uint pid, string cls) { var l = new List<IntPtr>(); EnumWindows((h, x) => { if ((pid == 0 || Pid(h) == pid) && IsWindowVisible(h) && (string.IsNullOrEmpty(cls) || Class(h) == cls)) l.Add(h); return true; }, IntPtr.Zero); return l.ToArray(); }
  static void Send(I i) { SendInput(1, new[] { i }, Marshal.SizeOf(typeof(I))); }
  public static void Move(int x, int y) { var i = new I(); i.u.m.dx = (x * 65536 + 32768) / GetSystemMetrics(0); i.u.m.dy = (y * 65536 + 32768) / GetSystemMetrics(1); i.u.m.flags = 0x8001; Send(i); }
  public static void Glide(int x0, int y0, int x1, int y1, int ms) { int n = Math.Max(2, ms / 12); for (int k = 1; k <= n; k++) { Move(x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n); Thread.Sleep(12); } }
  public static void Button(uint flags) { var i = new I(); i.u.m.flags = flags; Send(i); Thread.Sleep(40); }
  [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; }
  [DllImport("user32")] public static extern IntPtr WindowFromPoint(P p);
  public static void Click() { Button(2); Button(4); }
  public static void RightClick() { Button(8); Button(16); }
  public static void Wheel(int notches) { var i = new I(); i.u.m.flags = 0x800; i.u.m.data = unchecked((uint)(notches * 120)); Send(i); }
  public static void Key(int vk, bool up) { var i = new I(); i.type = 1; i.u.k.vk = (ushort)vk; i.u.k.flags = (up ? 2u : 0u) | (vk == 0x5B || (vk >= 0x21 && vk <= 0x2E) ? 1u : 0u); Send(i); Thread.Sleep(30); }
  public static void Press(params int[] keys) { foreach (var k in keys) Key(k, false); Array.Reverse(keys); foreach (var k in keys) Key(k, true); }
  public static void Type(string s) { foreach (var c in s) { var i = new I(); i.type = 1; i.u.k.scan = c; i.u.k.flags = 4; Send(i); i.u.k.flags = 6; Send(i); Thread.Sleep(30); } }
}
'@
[void][WtDesktop]::SetProcessDPIAware()

$script:failed = 0
function Check([string]$What, [bool]$Ok) {
  if ($Ok) { Write-Host "  ok    $What" } else { Write-Host "::error::$Part`: $What"; $script:failed++ }
}
function Wait-For([scriptblock]$Test, [int]$Ms = 6000) {
  $end = [DateTime]::Now.AddMilliseconds($Ms)
  while ([DateTime]::Now -lt $end) { $r = & $Test; if ($r) { return $r }; Start-Sleep -Milliseconds 60 }
  $null
}
function Shot([string]$Name) { Save-Screenshot (Join-Path $Out "$Name.png") }
function Start-Engine {
  $info = [Diagnostics.ProcessStartInfo]::new($Exe)
  $info.RedirectStandardInput = $true; $info.UseShellExecute = $false
  $script:engine = [Diagnostics.Process]::Start($info)
}
function Send-Line([string]$Line) { $script:engine.StandardInput.WriteLine($Line); $script:engine.StandardInput.Flush() }
function Set-Theme([hashtable]$Theme, [string]$Name = 'theme') {
  if (-not $Theme.meta) { $Theme.meta = @{ id = $Name } }
  $file = Join-Path $work "$Name.json"
  $Theme | ConvertTo-Json -Depth 12 | Set-Content -Encoding utf8NoBOM $file
  Send-Line "theme $file"
}
function Stop-Engine { Send-Line 'quit'; if (-not $script:engine.WaitForExit(8000)) { Check 'quits when asked' $false; $script:engine.Kill() } }
function Ours([string]$Class = 'WinThemrSurface') { [In]::Windows($script:engine.Id, $Class) }
function Taskbar { [In]::FindWindow('Shell_TrayWnd', $null) }
# What the taskbar does, for the log when a check about it fails.
function Watch-Taskbar([string]$When) {
  foreach ($i in 1..6) {
    $bars = @(Taskbar) | ForEach-Object { $r = [In]::Rect($_); "$_ visible=$([In]::IsWindowVisible($_)) at $($r.L),$($r.T) $($r.W)x$($r.H)" }
    $front = [In]::GetForegroundWindow()
    Write-Host "  $When`: state $([In]::TaskbarState()), $($bars -join '; '), marker $(Test-Path (Join-Path $work 'taskbar-hidden')), explorer $((Get-Process explorer -ErrorAction SilentlyContinue).Id), guards $(@(Get-Process extras -ErrorAction SilentlyContinue).Count), front $([In]::Class($front)) '$([In]::Text($front))'"
    Start-Sleep -Milliseconds 400
  }
}
function Show-Cost([string]$What) {
  Send-Line 'stats'; Start-Sleep -Milliseconds 200
  # A new account still gets apps installed, and each one means a new list.
  # That is work, not rest, so the quietest of a few looks counts.
  $cpu = 100
  foreach ($look in 1..4) {
    $script:engine.Refresh(); $before = $script:engine.TotalProcessorTime.TotalMilliseconds
    Start-Sleep 5
    $script:engine.Refresh()
    $cpu = [Math]::Min($cpu, ($script:engine.TotalProcessorTime.TotalMilliseconds - $before) / 5000 * 100)
    if ($cpu -lt 0.2) { break }
  }
  $mb = $script:engine.PrivateMemorySize64 / 1MB
  Send-Line 'stats'
  "{0}: {1:n2}% of one core, {2:n0} MB private" -f $What, $cpu, $mb | Tee-Object -Append (Join-Path $Out 'cost.txt') | Write-Host
  $cpu
}
# Something colourful behind everything, so see-through surfaces show.
function Show-Backdrop {
  Add-Type -AssemblyName System.Drawing
  $s = [Windows.Forms.SystemInformation]::PrimaryMonitorSize
  $bmp = [Drawing.Bitmap]::new($s.Width, $s.Height); $g = [Drawing.Graphics]::FromImage($bmp)
  $r = [Drawing.Rectangle]::new(0, 0, $s.Width, $s.Height)
  $g.FillRectangle([Drawing.Drawing2D.LinearGradientBrush]::new($r, [Drawing.Color]::FromArgb(22, 28, 74), [Drawing.Color]::FromArgb(168, 74, 140), 35), $r)
  $file = Join-Path $work 'wall.bmp'; $bmp.Save($file, [Drawing.Imaging.ImageFormat]::Bmp); $g.Dispose(); $bmp.Dispose()
  Add-Type 'using System.Runtime.InteropServices; public static class Wall { [DllImport("user32", CharSet = CharSet.Unicode)] public static extern bool SystemParametersInfo(int a, int b, string c, int d); }'
  [void][Wall]::SystemParametersInfo(20, 0, $file, 3)
  # Animations are off on servers, which the engine would respect.
  Add-Type 'using System; using System.Runtime.InteropServices; public static class Anim { [DllImport("user32")] public static extern bool SystemParametersInfo(int a, int b, IntPtr c, int d); }'
  [void][Anim]::SystemParametersInfo(0x1043, 0, [IntPtr]1, 3)
}

function Test-Dock {
  $items = @(
    @{ name = 'Start'; action = @{ type = 'system'; command = 'startMenu' } }, @{ action = @{ type = 'open'; target = 'explorer.exe' } },
    @{ name = 'Characters'; action = @{ type = 'open'; target = 'charmap.exe' } }, @{ action = @{ type = 'open'; target = 'regedit.exe' } },
    @{ name = 'Settings'; action = @{ type = 'open'; target = 'ms-settings:' } }, @{ name = 'Web'; action = @{ type = 'open'; target = 'https://example.com' } })
  $dock = @{ enabled = $true; replaceTaskbar = $true; items = $items; magnify = 1.6; showRunning = $false }
  $before = [In]::WorkArea(); $state = [In]::TaskbarState()
  Set-Theme @{ dock = $dock }
  $window = Wait-For { @(Ours)[0] }
  Check 'the dock appears' ($null -ne $window)
  if ($null -eq $window) { return }
  $gone = Wait-For { -not [In]::IsWindowVisible((Taskbar)) }
  Check 'the taskbar is hidden' ($null -ne $gone)
  if (-not $gone) { Watch-Taskbar 'not hidden' }
  Start-Sleep -Milliseconds 2500
  $r = [In]::Rect($window); $area = [In]::WorkArea()
  $screen = [Windows.Forms.SystemInformation]::PrimaryMonitorSize
  Check "windows keep clear of the dock (work area ends at $($area.B))" ($area.B -eq $screen.Height - 80)
  $script:cx = [int](($r.L + $r.Rt) / 2); $y = $r.B - 46
  [In]::Move($cx, 200); Start-Sleep -Milliseconds 300
  Shot 'dock-rest'
  $idle = Show-Cost 'dock at rest'
  Check 'rests without using the processor' ($idle -lt 1)
  # Items are 56 apart; the row is centred, "Characters" is the third.
  $third = { param($n) $count = 6; [int]($cx - ($count * 56 - 8) / 2 + $n * 56 + 24) }
  $x = & $third 2
  [In]::Glide($cx + 260, $y - 160, $x, $y, 300); Start-Sleep -Milliseconds 400
  Shot 'dock-hover'
  [In]::Click()
  $app = Wait-For { Get-Process charmap -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 -and [In]::IsWindowVisible($_.MainWindowHandle) } } 15000
  Check 'a click opens the app' ($null -ne $app)
  Start-Sleep -Milliseconds 1200
  Shot 'dock-running'
  if ($app) {
    $handle = $app.MainWindowHandle
    Check 'only once, in front' (@(Get-Process charmap).Count -eq 1 -and $null -ne (Wait-For { [In]::GetForegroundWindow() -eq $handle } 3000))
    [In]::Click()
    Check 'a second click minimises it' ($null -ne (Wait-For { [In]::IsIconic($handle) } 3000))
    Start-Sleep -Milliseconds 400; [In]::Click()
    Check 'a third click brings it back' ($null -ne (Wait-For { -not [In]::IsIconic($handle) -and [In]::GetForegroundWindow() -eq $handle } 3000))
    [In]::RightClick()
    $menu = Wait-For { @([In]::Windows($script:engine.Id, '#32768'))[0] } 3000
    Check 'a right click opens a menu' ($null -ne $menu)
    Start-Sleep -Milliseconds 400; Shot 'dock-menu'
    [In]::Press(0x1B); Start-Sleep -Milliseconds 300
    $app | Stop-Process -Force
  }
  # An app that is not pinned gets a place behind the line.
  $all = $dock.Clone(); $all.showRunning = $true; Set-Theme @{ dock = $all } 'dock-all'
  $other = Start-Process winver -PassThru; Start-Sleep -Milliseconds 1800
  [In]::Move($cx, 200); Start-Sleep -Milliseconds 500; Shot 'dock-unpinned'
  $other | Stop-Process -Force; Set-Theme @{ dock = $dock }; Start-Sleep -Milliseconds 1200
  # Drag the third item to the front.
  [In]::Glide($cx, $y - 200, $x, $y, 200); Start-Sleep -Milliseconds 400
  [In]::Button(2); [In]::Glide($x, $y, (& $third 0) - 10, $y, 500); Start-Sleep -Milliseconds 200; Shot 'dock-drag'; [In]::Button(4); Start-Sleep -Milliseconds 500
  $saved = Join-Path $work 'pins-dock.json'
  Check 'dragging changes the order and remembers it' ((Test-Path $saved) -and (Get-Content $saved -Raw | ConvertFrom-Json).theme.mine[0].name -eq 'Characters')
  # A file dropped on the dock stays there.
  $note = Join-Path $work 'Shopping list.txt'; 'milk' | Set-Content $note
  $source = Start-Process powershell -PassThru -ArgumentList '-NoProfile', '-Command', "Add-Type -AssemblyName System.Windows.Forms; `$f = New-Object Windows.Forms.Form; `$f.Text = 'Drag source'; `$f.StartPosition = 'Manual'; `$f.Left = 600; `$f.Top = 200; `$f.TopMost = `$true; `$f.Add_MouseDown({ `$d = New-Object Windows.Forms.DataObject; `$c = New-Object Collections.Specialized.StringCollection; [void]`$c.Add('$note'); `$d.SetFileDropList(`$c); `$f.Text = 'Dragging'; `$f.Text = 'Dropped: ' + `$f.DoDragDrop(`$d, 'All') }); [Windows.Forms.Application]::Run(`$f)"
  $from = Wait-For { [In]::Windows(0, $null) | Where-Object { [In]::Text($_) -eq 'Drag source' } } 45000
  if ($from) {
    Start-Sleep -Milliseconds 800; $f = [In]::Rect($from); $fx = [int](($f.L + $f.Rt) / 2); $fy = [int](($f.T + $f.B) / 2)
    [In]::Move($fx, $fy); [In]::Button(2); [In]::Glide($fx, $fy, (& $third 4), $y, 600); Start-Sleep -Milliseconds 300; Shot 'dock-drop'; [In]::Button(4)
    Start-Sleep -Milliseconds 500; Write-Host "  source says '$([In]::Text($from))'"
  }
  Check 'a dropped file is pinned' ($null -ne (Wait-For { (Get-Content $saved -Raw) -match 'Shopping list' } 3000))
  $source | Stop-Process -Force; [In]::Move($cx, 200); Start-Sleep -Milliseconds 600; Shot 'dock-dropped'
  # Without a mouse: a hotkey, arrows and Enter.
  Remove-Item $saved
  Set-Theme @{ dock = $dock; hotkeys = @(@{ keys = 'Ctrl+Alt+D'; action = @{ type = 'system'; command = 'dock' } }) } 'dock-keys'; Start-Sleep -Milliseconds 1000
  [In]::Press(0x11, 0x12, 0x44); Start-Sleep -Milliseconds 500; [In]::Press(0x27); [In]::Press(0x27); Start-Sleep -Milliseconds 400; Shot 'dock-keys'
  [In]::Press(0x0D)
  $app = Wait-For { Get-Process charmap -ErrorAction SilentlyContinue } 10000
  Check 'a hotkey, arrows and Enter open an app' ($null -ne $app)
  $app | Stop-Process -Force -ErrorAction SilentlyContinue
  # Other edges and looks.
  $styles = @(
    @{ edge = 'left'; indicator = 'line'; background = @{ type = 'linear'; stops = @('#2A1B5ECC', '#0B3B5ECC'); angle = 180 } },
    @{ edge = 'right'; indicator = 'glow'; iconSize = 36; radius = 12; background = @{ type = 'solid'; color = '#101018B0' } },
    @{ edge = 'top'; iconSize = 40; margin = 0; radius = 8; border = @{ color = '$accent2'; width = 1.5 } })
  foreach ($s in $styles) {
    Set-Theme @{ dock = $dock + $s } "dock-$($s.edge)"; Start-Sleep -Milliseconds 1500
    $r = [In]::Rect(@(Ours)[0]); $a = [In]::WorkArea()
    switch ($s.edge) {
      'left' { [In]::Glide(300, $screen.Height / 2, 40, $screen.Height / 2, 200); Check 'left: at the left edge, space kept' ($r.L -eq 0 -and $a.L -gt 40) }
      'right' { [In]::Glide($screen.Width - 300, $screen.Height / 2, $screen.Width - 36, $screen.Height / 2, 200); Check 'right: at the right edge, space kept' ($r.Rt -eq $screen.Width -and $a.Rt -lt $screen.Width - 40) }
      'top' { [In]::Glide($cx, 300, $cx, 30, 200); Check 'top: at the top edge, space kept' ($r.T -eq 0 -and $a.T -gt 40) }
    }
    Start-Sleep -Milliseconds 400; Shot "dock-$($s.edge)"
    [In]::Move(400, 400)
  }
  # Auto-hide gives the space back and comes out at the edge.
  Set-Theme @{ dock = $dock + @{ autoHide = $true } } 'dock-hide'; [In]::Move($cx, 200); Start-Sleep -Milliseconds 2800
  Shot 'dock-hidden'
  Check 'auto-hide leaves the whole screen to windows' ([In]::WorkArea().B -eq $screen.Height)
  [In]::Glide($cx, 300, $cx, $screen.Height - 1, 200); Start-Sleep -Milliseconds 700; Shot 'dock-shown'
  # Explorer shows its taskbar together with its own Start menu.
  Set-Theme @{ dock = $dock }; Start-Sleep -Milliseconds 1500
  [In]::Press(0x11, 0x1B); [void](Wait-For { Test-StockStart } 5000); Start-Sleep -Milliseconds 700
  [In]::Press(0x1B); [void](Wait-For { -not (Test-StockStart) } 3000); Start-Sleep -Milliseconds 500
  Check 'after the stock Start menu the taskbar hides again' ($null -ne (Wait-For { -not [In]::IsWindowVisible((Taskbar)) } 3000))
  # The hard case: the engine is killed.
  $script:engine.Kill(); $script:engine.WaitForExit()
  $back = Wait-For { [In]::IsWindowVisible((Taskbar)) } 5000
  Check 'the taskbar comes back after the engine is killed' ($null -ne $back)
  if (-not $back) { Watch-Taskbar 'not back' }
  Check 'with its old settings' ($null -ne (Wait-For { [In]::TaskbarState() -eq $state } 3000))
  Check "and the old work area ($([In]::WorkArea().B) of $($before.B))" ($null -ne (Wait-For { [In]::WorkArea().B -eq $before.B } 8000))
  Shot 'dock-killed'
  Start-Engine; Set-Theme @{ dock = $dock }
  [void](Wait-For { -not [In]::IsWindowVisible((Taskbar)) })
  Stop-Engine
  Check 'and after a normal quit' ($null -ne (Wait-For { [In]::IsWindowVisible((Taskbar)) -and [In]::TaskbarState() -eq $state } 3000))
}

# Whether the taskbar hides itself: what Explorer does, and what it reads the
# next time it starts.
function Get-AutoHide {
  $saved = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3').Settings
  "now $([In]::TaskbarState() -band 1), saved $($saved[8] -band 1)"
}
function Restart-Explorer {
  Get-Process explorer | Stop-Process -Force
  if (-not (Wait-For { Taskbar | Where-Object { $_ -ne 0 } } 8000)) { Start-Process explorer; [void](Wait-For { Taskbar | Where-Object { $_ -ne 0 } } 15000) }
  Start-Sleep 5
}
# The taskbar must come back whatever ends, and in whatever order.
function Test-Explorer {
  $Hiding = @{ dock = @{ enabled = $true; replaceTaskbar = $true; items = @(@{ action = @{ type = 'open'; target = 'charmap.exe' } }) } }
  $marker = Join-Path $work 'taskbar-hidden'
  $hidden = { -not [In]::IsWindowVisible((Taskbar)) }
  $shown = { [In]::IsWindowVisible((Taskbar)) }
  Set-Theme $Hiding; [void](Wait-For $hidden); Start-Sleep 4
  Write-Host "  while the dock replaces it: $(Get-AutoHide)"
  Restart-Explorer
  Check 'a new Explorer keeps its taskbar hidden while the dock replaces it' ($null -ne (Wait-For $hidden 8000))
  Set-Theme @{ } 'plain'
  Check 'another theme brings the taskbar back, for good' ($null -ne (Wait-For { (& $shown) -and (Get-AutoHide) -eq 'now 0, saved 0' -and -not (Test-Path $marker) } 8000))
  Restart-Explorer
  Check "it stays after Explorer crashes ($(Get-AutoHide))" ((& $shown) -and (Get-AutoHide) -eq 'now 0, saved 0')
  Shot 'dock-explorer-crashed'

  Set-Theme $Hiding; [void](Wait-For $hidden); Start-Sleep 4
  $script:engine.Kill(); $script:engine.WaitForExit()
  Check 'a killed engine leaves nothing behind' ($null -ne (Wait-For { (& $shown) -and (Get-AutoHide) -eq 'now 0, saved 0' -and -not (Test-Path $marker) } 10000))
  Check 'and its helper ends' ($null -ne (Wait-For { -not (Get-Process extras -ErrorAction SilentlyContinue) } 5000))
  Restart-Explorer
  Check "also after Explorer crashes ($(Get-AutoHide))" ((& $shown) -and (Get-AutoHide) -eq 'now 0, saved 0')

  # Both at once: the helper has to wait for the new Explorer.
  Start-Engine; Set-Theme $Hiding; [void](Wait-For $hidden); Start-Sleep 4
  $script:engine.Kill(); Restart-Explorer
  Check 'engine and Explorer killed together' ($null -ne (Wait-For { (& $shown) -and (Get-AutoHide) -eq 'now 0, saved 0' -and -not (Test-Path $marker) } 15000))

  # Someone who had it hide itself keeps that.
  [In]::SetTaskbarState(1); Start-Sleep 2
  Start-Engine; Set-Theme $Hiding; [void](Wait-For $hidden); Start-Sleep 3
  Set-Theme @{ } 'plain'
  Check "auto-hide from before is kept ($(Get-AutoHide))" ($null -ne (Wait-For { (& $shown) -and (Get-AutoHide) -eq 'now 1, saved 1' -and -not (Test-Path $marker) } 8000))
  Restart-Explorer
  Check "also after Explorer crashes ($(Get-AutoHide))" ((Get-AutoHide) -eq 'now 1, saved 1')
  [In]::SetTaskbarState(0)
  Stop-Engine
}

function Test-Start {
  $pinned = @('charmap.exe', 'explorer.exe', 'notepad.exe', 'regedit.exe', 'taskmgr.exe', 'mspaint.exe', 'cmd.exe', 'winver.exe', 'dxdiag.exe', 'mstsc.exe') |
    ForEach-Object { @{ action = @{ type = 'open'; target = $_ } } }
  $looks = [ordered]@{
    grid = @{}; list = @{ background = @{ type = 'solid'; color = '#14162AF2' } }; launchpad = @{ animation = 'zoom' }
    tiles = @{ animation = 'fade'; columns = 6; width = 620 }; spotlight = @{ height = 480 }; radial = @{ animation = 'zoom'; iconSize = 38 }
  }
  $wins = { Ours | Where-Object { [In]::Rect($_).W -gt 300 } }
  foreach ($layout in $looks.Keys) {
    Write-Host $layout
    Set-Theme @{ start = @{ mode = 'replacement'; layout = $layout; pinned = $pinned } + $looks[$layout] } "start-$layout"
    Start-Sleep -Milliseconds 700
    [In]::Move(640, 380)
    [In]::Press(0x5B)
    $window = Wait-For $wins 4000
    Check "$layout opens with the Windows key" ($null -ne $window)
    if ($null -eq $window) { Shot "start-$layout-missing"; continue }
    Check "$layout has the keyboard" ($null -ne (Wait-For { [In]::GetForegroundWindow() -eq $window } 1500))
    Start-Sleep -Milliseconds 1800; Shot "start-$layout"
    [In]::Press(0x27); [In]::Press(0x27); Start-Sleep -Milliseconds 200; Shot "start-$layout-keys"
    [In]::Type('charac'); Start-Sleep -Milliseconds 700; Shot "start-$layout-search"
    [In]::Press(0x0D)
    $app = Wait-For { Get-Process charmap -ErrorAction SilentlyContinue } 8000
    Check "$layout finds and opens an app" ($null -ne $app)
    Check "$layout closes itself" ($null -eq (& $wins) -or $null -ne (Wait-For { -not (& $wins) } 2000))
    $app | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 300
  }
  Set-Theme @{ start = @{ mode = 'replacement'; layout = 'grid'; pinned = $pinned } } 'start-grid'; Start-Sleep -Milliseconds 800
  [In]::Press(0x5B); [void](Wait-For $wins); [In]::Press(0x5B)
  Check 'the Windows key closes it again' ($null -ne (Wait-For { -not (& $wins) } 2000))
  [In]::Press(0x5B); [void](Wait-For $wins)
  [In]::Type('restart'); Start-Sleep -Milliseconds 400; [In]::Press(0x0D); Start-Sleep -Milliseconds 400; Shot 'start-confirm'
  Check 'restarting asks first' ($null -ne (& $wins))
  [In]::Press(0x0D); [In]::Press(0x1B); [In]::Press(0x1B); [In]::Press(0x1B)
  Check 'and cancel is the default' ($null -ne (Wait-For { -not (& $wins) } 2000))
  [In]::Press(0x5B, 0x52) # Win+R
  $run = Wait-For { [In]::Windows(0, '#32770') | Where-Object { [In]::Text($_) -eq 'Run' } } 4000
  Check 'Win+R still opens Run' ($null -ne $run)
  Check 'and not our Start' ($null -eq (& $wins))
  [In]::Press(0x1B); Start-Sleep -Milliseconds 300
  # The real Start button, wherever it is. It moves when Run closes.
  Start-Sleep -Milliseconds 1500
  $cover = Wait-For { [In]::Windows($script:engine.Id, 'WinThemr.Messages') | Where-Object { [In]::Rect($_).W -gt 10 } } 4000
  Check 'the Start button was found' ($null -ne $cover)
  if ($cover) {
    $r = [In]::Rect($cover); Write-Host "  button at $($r.L),$($r.T) $($r.W)x$($r.H)"
    [In]::Move(($r.L + $r.Rt) / 2, ($r.T + $r.B) / 2); Start-Sleep -Milliseconds 200; [In]::Click()
    $under = [In]::Pid([In]::WindowFromPoint((New-Object In+P -Property @{ X = [int](($r.L + $r.Rt) / 2); Y = [int](($r.T + $r.B) / 2) }))); Write-Host "  under the mouse afterwards: $((Get-Process -Id $under).ProcessName)"; $opened = $null -ne (Wait-For $wins 2000); if (-not $opened) { Shot 'start-button-missing' }
    Check 'the Start button opens it' $opened
    Start-Sleep -Milliseconds 500; [In]::Click()
    Check 'and closes it' ($opened -and $null -ne (Wait-For { -not (& $wins) } 2000))
  }
  [In]::Press(0x11, 0x1B) # Ctrl+Esc
  $stock = Wait-For { $p = [In]::Pid([In]::GetForegroundWindow()); (Get-Process -Id $p).ProcessName -match 'StartMenuExperienceHost|SearchHost' } 5000
  Shot 'start-stock'
  Check 'Ctrl+Esc opens the Windows Start menu' ($null -ne $stock -and $null -eq (& $wins))
  [In]::Press(0x5B)
  Check 'and the Windows key closes that one' ($null -ne (Wait-For { -not (Test-StockStart) } 3000) -and $null -eq (& $wins))
  $idle = Show-Cost 'Start waiting'
  Check 'waits without using the processor' ($idle -lt 1)
  Stop-Engine
  Test-Comfort $pinned $wins
  [In]::Press(0x5B)
  Check 'the Windows key is free again afterwards' ($null -ne (Wait-For { (Get-Process -Id ([In]::Pid([In]::GetForegroundWindow()))).ProcessName -match 'StartMenuExperienceHost|SearchHost' } 5000))
  [In]::Press(0x1B)
}

# A light theme, no animations and high contrast, with the dock next to Start.
function Test-Comfort($Pinned, $Wins) {
  Add-Type 'using System; using System.Runtime.InteropServices; public static class Contrast { [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct HC { public int size, flags; public string scheme; } [DllImport("user32", CharSet = CharSet.Unicode)] static extern bool SystemParametersInfo(int a, int b, ref HC c, int d); public static void Set(bool on) { var h = new HC { flags = on ? 1 : 0, scheme = "High Contrast Black" }; h.size = Marshal.SizeOf(h); SystemParametersInfo(0x43, h.size, ref h, 3); } }'
  Start-Engine
  $theme = @{ start = @{ mode = 'replacement'; pinned = $Pinned }; dock = @{ enabled = $true; replaceTaskbar = $true; items = $Pinned[0..5] }
    palette = @{ accent = '#C2410C'; accent2 = '#0F766E'; bg = '#FFF7ED'; surface = '#FFFFFFE6'; text = '#1C1917'; muted = '#57534E' } }
  $look = { param($name)
    [In]::Move(100, 640)
    [In]::Press(0x5B)
    Check "$name`: Start opens" ($null -ne (Wait-For $Wins 4000))
    Start-Sleep -Milliseconds 1500; Shot "start-$name"
    [In]::Press(0x1B); [void](Wait-For { -not (& $Wins) } 2000)
  }
  # Taller than the dock.
  $Wins = { Ours | Where-Object { [In]::Rect($_).H -gt 400 } }
  Set-Theme $theme 'light'; Start-Sleep -Milliseconds 4000; & $look 'light'
  # An icon pack: a flat colour for each kind of app, and one for the rest.
  $files = @{}
  foreach ($c in @{ files = '#E6194B'; notes = '#4363D8'; terminal = '#911EB4'; paint = '#F58231'; settings = '#3CB44B' }.GetEnumerator()) {
    $bmp = [Drawing.Bitmap]::new(256, 256); $g = [Drawing.Graphics]::FromImage($bmp); $g.SmoothingMode = 'AntiAlias'
    $g.FillEllipse([Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($c.Value)), 8, 8, 240, 240); $g.Dispose()
    $bmp.Save((Join-Path $work "$($c.Key).png")); $bmp.Dispose(); $files[$c.Key] = "$($c.Key).png"
  }
  Set-Theme ($theme + @{ icons = @{ pack = @{ files = $files } } }) 'pack'; Start-Sleep -Milliseconds 2500; & $look 'pack'
  $bmp = [Drawing.Bitmap]::new((Join-Path $Out 'start-pack.png')); $seen = @{}
  for ($x = 0; $x -lt $bmp.Width; $x += 3) { for ($y = 0; $y -lt $bmp.Height; $y += 3) { $seen[$bmp.GetPixel($x, $y).Name]++ } }
  $bmp.Dispose()
  Check 'the icon pack is used' ($seen['ffe6194b'] -gt 60 -and $seen['ff4363d8'] -gt 60 -and $seen['ff3cb44b'] -gt 60)
  [void][Anim]::SystemParametersInfo(0x1043, 0, [IntPtr]::Zero, 3)
  Set-Theme $theme 'still'; Start-Sleep -Milliseconds 1000; & $look 'still'
  [Contrast]::Set($true); Start-Sleep -Milliseconds 5000
  & $look 'contrast'
  [Contrast]::Set($false); Start-Sleep -Milliseconds 3000
  Stop-Engine
}

function Test-Fx {
  $trails = 'line', 'dots', 'sparkle', 'comet', 'rainbow', 'bubbles', 'snow', 'hearts'
  $clicks = 'ripple', 'burst', 'ring', 'confetti', 'spark'
  Start-Sleep -Milliseconds 1500 # a slow first start
  # A wave, so the picture shows the whole trail.
  $wave = { param($from, $to, $shot)
    $job = [Diagnostics.Stopwatch]::StartNew()
    for ($x = $from; $x -lt $to; $x += 14) { [In]::Move($x, [int](380 + 120 * [Math]::Sin($x / 70))); Start-Sleep -Milliseconds 10 }
    if ($shot) { Shot $shot }
  }
  foreach ($t in $trails) {
    Set-Theme @{ mouse = @{ trail = @{ style = $t; length = 0.7; size = 9; colors = @('$accent', '$accent2') } } } "trail-$t"; Start-Sleep -Milliseconds 500
    & $wave 250 850 "fx-trail-$t"
    if ($t -eq 'line') {
      # The picture above takes longer than a trail lasts on a slow PC, so keep moving while looking.
      $w = $null
      for ($i = 0; $i -lt 8 -and -not $w; $i++) { & $wave (250 + 40 * $i) (400 + 40 * $i); $w = @(Ours)[0] }
      Check 'the overlay appears' ($null -ne $w)
      if ($w) { Check 'and lets clicks through' (([In]::GetWindowLong($w, -20) -band 0x20) -ne 0) }
    }
  }
  Check 'the overlay goes away when the mouse rests' ($null -ne (Wait-For { -not (Ours) } 4000))
  $idle = Show-Cost 'effects with a resting mouse'
  Check 'and then costs nothing' ($idle -lt 0.5)
  foreach ($c in $clicks) {
    Set-Theme @{ mouse = @{ click = @{ style = $c; size = 60; colors = @('$accent', '$accent2', '#FFD166') } } } "click-$c"; Start-Sleep -Milliseconds 500
    [In]::Move(500, 380); Start-Sleep -Milliseconds 100; [In]::Click(); Start-Sleep -Milliseconds 90; Shot "fx-click-$c"
  }
  # A full-screen window: no overlay on top of games and films.
  Set-Theme @{ mouse = @{ trail = @{ style = 'comet' } } } 'trail-full'
  $film = Start-Process powershell -PassThru -ArgumentList '-NoProfile', '-Command', "Add-Type -AssemblyName System.Windows.Forms; `$f = New-Object Windows.Forms.Form; `$f.FormBorderStyle = 'None'; `$f.WindowState = 'Maximized'; `$f.BackColor = 'Black'; `$f.Text = 'Film'; `$f.TopMost = `$true; `$f.Add_Shown({ `$f.Activate() }); [Windows.Forms.Application]::Run(`$f)"
  [void](Wait-For { [In]::Text([In]::GetForegroundWindow()) -eq 'Film' } 45000); Start-Sleep -Milliseconds 1500
  & $wave 250 700
  Check 'stays off over a full-screen app' (-not (Ours))
  $film | Stop-Process -Force; Start-Sleep -Milliseconds 3500
  & $wave 250 600
  Check 'and comes back afterwards' ($null -ne (Wait-For { @(Ours)[0] } 1500))
  Stop-Engine
}

function Test-Windows {
  $form = { param($title, $x) Start-Process powershell -PassThru -ArgumentList '-NoProfile', '-Command', "Add-Type -AssemblyName System.Windows.Forms; `$f = New-Object Windows.Forms.Form; `$f.Text = '$title'; `$f.StartPosition = 'Manual'; `$f.Left = $x; `$f.Top = 160; `$f.Width = 420; `$f.Height = 300; `$f.TopMost = `$true; [Windows.Forms.Application]::Run(`$f)" }
  $find = { param($title) Wait-For { [In]::Windows(0, $null) | Where-Object { [In]::Text($_) -eq $title } } 45000 }
  # The colour in the middle of a title bar, read from the screen.
  $colour = { param($h) [void][In]::SetForegroundWindow($h); $r = [In]::Rect($h); $b = [Drawing.Bitmap]::new(1, 1); $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.L + 210, $r.T + 16, 0, 0, [Drawing.Size]::new(1, 1)); $c = $b.GetPixel(0, 0); $g.Dispose(); $b.Dispose(); '{0:X2}{1:X2}{2:X2}' -f $c.R, $c.G, $c.B }
  $one = & $form 'Window one' 120; $first = & $find 'Window one'
  [void][In]::SetForegroundWindow($first); Start-Sleep -Milliseconds 1500
  $before = & $colour $first
  $hotkey = @{ keys = 'Ctrl+Alt+F9'; action = @{ type = 'open'; target = 'charmap.exe' } }
  Set-Theme @{ windows = @{ borderColor = '#FF3366'; titleBarColor = '#204080'; titleTextColor = '#FFE066'; corners = 'square'; inactiveOpacity = 60 }; hotkeys = @($hotkey) }
  Check 'windows that were open are styled' ($null -ne (Wait-For { (& $colour $first) -eq '204080' } 3000))
  $two = & $form 'Window two' 600; $second = & $find 'Window two'
  Check 'and new ones too' ($null -ne (Wait-For { (& $colour $second) -eq '204080' } 3000))
  [void][In]::SetForegroundWindow($second); Start-Sleep -Milliseconds 800
  Shot 'windows-styled'
  Check 'the window without focus is see-through' (([In]::GetWindowLong($first, -20) -band 0x80000) -ne 0)
  [In]::Press(0x11, 0x12, 0x78)
  $app = Wait-For { Get-Process charmap -ErrorAction SilentlyContinue } 10000
  Check 'a theme hotkey opens an app' ($null -ne $app)
  $app | Stop-Process -Force -ErrorAction SilentlyContinue
  Stop-Engine
  Start-Sleep -Milliseconds 500; Shot 'windows-undone'
  foreach ($h in $first, $second) { Check "everything is undone in $([In]::Text($h))" ([In]::GetProp($h, 'WinThemr.Styled') -eq 0 -and ([In]::GetWindowLong($h, -20) -band 0x80000) -eq 0) }
  Check "the title bar has its old colour ($before)" ((& $colour $first) -eq $before)
  # Killed: the next start cleans up.
  Start-Engine; Set-Theme @{ windows = @{ titleBarColor = '#204080' } }; [void](Wait-For { (& $colour $first) -eq '204080' } 3000)
  $script:engine.Kill(); $script:engine.WaitForExit()
  Start-Engine; Set-Theme @{ }
  Check 'a new start undoes what a killed engine left' ($null -ne (Wait-For { (& $colour $first) -eq $before } 4000))
  Stop-Engine
  $one, $two | Stop-Process -Force
}

# Layouts, gaps and films, with ordinary resizable windows.
function Test-Arrange {
  # Without a console: that would be one more window to give a place.
  $form = { param($title, $colour, $x)
    $info = [Diagnostics.ProcessStartInfo]::new('powershell'); $info.UseShellExecute = $false; $info.CreateNoWindow = $true
    foreach ($arg in '-NoProfile', '-Command', "Add-Type -AssemblyName System.Windows.Forms; `$f = New-Object Windows.Forms.Form; `$f.Text = '$title'; `$f.BackColor = '$colour'; `$f.StartPosition = 'Manual'; `$f.Left = $x; `$f.Top = 160; `$f.Width = 420; `$f.Height = 300; [Windows.Forms.Application]::Run(`$f)") { $info.ArgumentList.Add($arg) }
    [Diagnostics.Process]::Start($info)
  }
  $find = { param($title) Wait-For { [In]::Windows(0, $null) | Where-Object { [In]::Text($_) -eq $title } } 45000 }
  $veiled = { param($h) ([In]::GetProp($h, 'WinThemr.Styled').ToInt64() -band 4) -ne 0 }
  $layered = { param($h) ([In]::GetWindowLong($h, -20) -band 0x80000) -ne 0 }
  $pixel = { param($h) $r = [In]::Frame($h); $b = [Drawing.Bitmap]::new(1, 1); $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.L + $r.W / 2, $r.T + $r.H / 2, 0, 0, [Drawing.Size]::new(1, 1)); $c = $b.GetPixel(0, 0); $g.Dispose(); $b.Dispose(); $c }
  $is = { param($h, $l, $t, $w, $hi) $r = [In]::Frame($h); $ok = [Math]::Abs($r.L - $l) -le 2 -and [Math]::Abs($r.T - $t) -le 2 -and [Math]::Abs($r.W - $w) -le 3 -and [Math]::Abs($r.H - $hi) -le 3; $script:last = "$($r.L),$($r.T) $($r.W)x$($r.H), wanted $l,$t ${w}x$hi"; $ok }
  $at = { param($what, $h, $l, $t, $w, $hi) $ok = $null -ne (Wait-For { & $is $h $l $t $w $hi } 5000); if (-not $ok) { Write-Host "  $what`: $script:last" }; Check $what $ok }
  $move = { param($effect, $seconds) @{ effect = $effect; seconds = $seconds; strength = 0.6; curve = 'linear' } }
  $keys = @(@{ keys = 'Ctrl+Alt+F8'; action = @{ type = 'system'; command = 'nextLayout' } }, @{ keys = 'Ctrl+Alt+F7'; action = @{ type = 'system'; command = 'makeMain' } })
  # The runner may have a terminal of its own.
  $look = @{ arrange = @{ keepFree = @('WindowsTerminal'); layout = 'columns'; gap = 20; margin = 30; travel = 'spring'; travelSeconds = 0.5; open = (& $move 'fade' 2.5); close = (& $move 'burn' 2.5); minimise = (& $move 'genie' 2.5); restore = (& $move 'jelly' 2.5) }; hotkeys = $keys }
  $a = & $form 'Tile one' '#20C060' 120; $one = & $find 'Tile one'
  [void][In]::SetForegroundWindow($one); Start-Sleep -Milliseconds 1500
  $home1 = [In]::Rect($one); $area = [In]::WorkArea()
  $x = $area.L + 30; $y = $area.T + 30; $w = $area.W - 60; $h = $area.H - 60; $half = ($w - 20) / 2
  Set-Theme $look
  & $at 'a window alone fills the screen up to the margin' $one $x $y $w $h
  Shot 'arrange-one'

  $b = & $form 'Tile two' '#E04040' 300; $two = & $find 'Tile two'
  Check 'a new window waits behind its veil' ($null -ne (Wait-For { & $veiled $two } 1500))
  # The film shows what the window looks like while the window itself cannot be seen.
  $seen = Wait-For { $c = & $pixel $two; if ((& $veiled $two) -and $c.R -gt 90 -and $c.R -gt $c.G + 40) { $c } } 4000
  Check 'its picture is what fades in' ($null -ne $seen)
  Shot 'arrange-opening'
  Check 'the veil is lifted at the end' ($null -ne (Wait-For { -not (& $veiled $two) -and -not (& $layered $two) } 6000))
  Check 'and the film goes away' ($null -ne (Wait-For { -not (Ours) } 2000))
  & $at 'two windows stand side by side (left)' $one $x $y $half $h
  & $at 'two windows stand side by side (right)' $two ($x + $half + 20) $y $half $h
  Shot 'arrange-columns'

  [In]::Press(0x11, 0x12, 0x77)
  & $at 'a key changes to rows' $two $x ($y + ($h - 20) / 2 + 20) $w (($h - 20) / 2)
  [void][In]::SetForegroundWindow($two); Start-Sleep -Milliseconds 300
  [In]::Press(0x11, 0x12, 0x76)
  & $at 'another makes this the main window' $two $x $y $w (($h - 20) / 2)
  Shot 'arrange-rows'

  Start-Sleep -Milliseconds 1200
  [void][In]::ShowWindowAsync($two, 6)
  Check 'minimising plays a film' ($null -ne (Wait-For { @(Ours)[0] } 1500))
  Start-Sleep -Milliseconds 900; Shot 'arrange-minimising'
  & $at 'the other one takes the space' $one $x $y $w $h
  [void](Wait-For { -not (Ours) } 5000)
  [void][In]::ShowWindowAsync($two, 9)
  Check 'coming back plays one too' ($null -ne (Wait-For { & $veiled $two } 1500))
  [void](Wait-For { @(Ours)[0] } 1500); Start-Sleep -Milliseconds 350; Shot 'arrange-coming-back'
  Check 'and ends with the window itself' ($null -ne (Wait-For { -not (& $veiled $two) -and -not (& $layered $two) } 6000))
  & $at 'in its old place' $two $x $y $w (($h - 20) / 2)

  [void][In]::SetForegroundWindow($two); Start-Sleep -Milliseconds 1500
  [void][In]::PostMessage($two, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
  Check 'closing plays a film' ($null -ne (Wait-For { @(Ours)[0] } 1500))
  Start-Sleep -Milliseconds 700; Shot 'arrange-closing'
  Check 'and is over after a while' ($null -ne (Wait-For { -not (Ours) } 5000))
  $idle = Show-Cost 'a layout with resting windows'
  Check 'costs nothing at rest' ($idle -lt 0.5)
  Stop-Engine
  Check 'the window is back where it was' ($null -ne (Wait-For { $r = [In]::Rect($one); $r.L -eq $home1.L -and $r.T -eq $home1.T -and $r.W -eq $home1.W -and $r.H -eq $home1.H } 3000))
  Check 'without a trace' ([In]::GetProp($one, 'WinThemr.Styled') -eq 0 -and -not (& $layered $one))

  # Killed in the middle of a film: the next start shows the window again.
  Start-Engine; Set-Theme $look; Start-Sleep -Milliseconds 2500
  $c = & $form 'Tile three' '#4060E0' 300; $three = & $find 'Tile three'
  [void](Wait-For { & $veiled $three } 1500)
  $script:engine.Kill(); $script:engine.WaitForExit()
  Check 'the engine was killed during a film' (& $veiled $three)
  Start-Engine; Set-Theme @{ }
  Check 'and the next start lifts the veil' ($null -ne (Wait-For { -not (& $veiled $three) -and -not (& $layered $three) } 5000))
  Stop-Engine
  $a, $b, $c | Stop-Process -Force -ErrorAction SilentlyContinue
}

# A new Windows 11 account opens Start once its welcome screens are gone, and
# offers to install WSL.
function Test-StockStart { (Get-Process -Id ([In]::Pid([In]::GetForegroundWindow())) -ErrorAction SilentlyContinue).ProcessName -match 'StartMenuExperienceHost|SearchHost' }
Clear-Desktop
if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') {
  [void](Wait-For { Test-StockStart } 25000)
  [void](Wait-For { if (Test-StockStart) { [In]::Press(0x1B); Start-Sleep -Milliseconds 700 }; -not (Test-StockStart) } 10000)
  # It asks again and again, and takes the keyboard each time.
  [void](Start-ThreadJob { while ($true) { Get-Process wsl -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 300 } })
  Write-Host "  settled, front is '$([In]::Text([In]::GetForegroundWindow()))'"
}
# The runner greets with a message about its paging file, then its settings.
foreach ($title in 'System Properties', 'Performance Options', 'System Properties') {
  [In]::Windows(0, '#32770') | Where-Object { [In]::Text($_) -eq $title } | ForEach-Object { [void][In]::SetForegroundWindow($_); [In]::Press(0x1B); Start-Sleep -Milliseconds 400 }
}
Clear-Desktop
Add-Type -AssemblyName System.Windows.Forms, System.Drawing; Show-Backdrop
Start-Engine
try { switch ($Part) { 'dock' { Test-Dock } 'explorer' { Test-Explorer } 'start' { Test-Start } 'fx' { Test-Fx } 'windows' { Test-Windows } 'arrange' { Test-Arrange } } }
catch { Write-Host "::error::$Part stopped: $_"; Write-Host $_.ScriptStackTrace; Shot "$Part-stopped"; $script:failed++ }
finally { if (-not $script:engine.HasExited) { $script:engine.Kill() } }
Copy-Item (Join-Path $work 'logs/engine.log') (Join-Path $Out "$Part.log") -ErrorAction SilentlyContinue
if (Test-Path (Join-Path $work 'logs/engine.log')) { Get-Content (Join-Path $work 'logs/engine.log') -Tail 30 }
if ($script:failed) { throw "$($script:failed) checks failed" }
