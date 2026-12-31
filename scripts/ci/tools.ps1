# Helpers for tests on a real desktop: windows, the mouse, pictures, themes and
# cost. Set $Part, $Exe, $Out and $env:WINTHEMR_DATA before loading this.
. $PSScriptRoot/desktop.ps1
[void][WtDesktop]::SetProcessDPIAware()
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public class Shot { public int W, H; public int[] P; }
public static class Pic {
  static int Far(int a, int b) { return Math.Max(Math.Abs((a >> 16 & 255) - (b >> 16 & 255)), Math.Max(Math.Abs((a >> 8 & 255) - (b >> 8 & 255)), Math.Abs((a & 255) - (b & 255)))); }
  // Percent of pixels that differ clearly. The bottom strip (taskbar clock) is left out.
  public static double Diff(Shot a, Shot b) {
    if (a.W != b.W || a.H != b.H) return 100;
    int n = 0, end = a.W * (a.H - 60); for (int i = 0; i < end; i++) if (Far(a.P[i], b.P[i]) > 12) n++; return 100.0 * n / end;
  }
  // The same for one part of the picture and a chosen distance.
  public static double DiffIn(Shot a, Shot b, int x, int y, int cw, int ch, int far) {
    if (a.W != b.W || a.H != b.H) return 0; int n = 0, all = 0;
    for (int j = y; j < Math.Min(a.H, y + ch); j++) for (int i = x; i < Math.Min(a.W, x + cw); i++) { all++; if (Far(a.P[j * a.W + i], b.P[j * a.W + i]) > far) n++; }
    return all == 0 ? 0 : 100.0 * n / all;
  }
  // Percent of pixels near one colour inside a part of the picture.
  public static double Share(Shot a, int rgb, int x, int y, int cw, int ch) {
    int n = 0, all = 0;
    for (int j = Math.Max(0, y); j < Math.Min(a.H, y + ch); j++) for (int i = Math.Max(0, x); i < Math.Min(a.W, x + cw); i++) { all++; if (Far(a.P[j * a.W + i], rgb) <= 12) n++; }
    return all == 0 ? 0 : 100.0 * n / all;
  }
  public static int Colors(Shot a) { var s = new HashSet<int>(); for (int i = 0; i < a.P.Length; i += 7) s.Add(a.P[i] & 0xF8F8F8); return s.Count; }
}
public static class Win {
  public delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rt, B; }
  [DllImport("user32")] static extern bool EnumWindows(EP f, IntPtr l);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32")] static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
  [DllImport("user32")] static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  public static string List(uint pid) {
    var all = new StringBuilder();
    EnumWindows((h, x) => { uint p; GetWindowThreadProcessId(h, out p); if (p == pid && IsWindowVisible(h)) { var t = new StringBuilder(200); var c = new StringBuilder(200); GetWindowText(h, t, 200); GetClassName(h, c, 200); R r; GetWindowRect(h, out r); all.AppendLine(h + "|" + c + "|" + t + "|" + r.L + "," + r.T + "," + r.Rt + "," + r.B); } return true; }, IntPtr.Zero);
    return all.ToString();
  }
  [StructLayout(LayoutKind.Sequential)] struct ABD { public int size; public IntPtr h; public uint msg, edge; public R rc; public IntPtr l; }
  [DllImport("shell32")] static extern IntPtr SHAppBarMessage(uint m, ref ABD d);
  public static int TaskbarState() { var d = new ABD(); d.size = Marshal.SizeOf(d); return (int)SHAppBarMessage(4, ref d); }
  [DllImport("user32")] static extern bool ShowWindowAsync(IntPtr h, int c);
  [DllImport("user32")] static extern int GetWindowLong(IntPtr h, int i);
  // Puts away every ordinary window that is not ours: consoles, setup prompts.
  public static void Tidy(uint keep) { EnumWindows((h, x) => { uint p; GetWindowThreadProcessId(h, out p); if (p != keep && IsWindowVisible(h) && (GetWindowLong(h, -16) & 0xC00000) == 0xC00000) ShowWindowAsync(h, 11); return true; }, IntPtr.Zero); }
  public static long[] Notices() { var l = new List<long>(); EnumWindows((h, x) => { var c = new StringBuilder(99); GetClassName(h, c, 99); if (IsWindowVisible(h) && c.ToString() == "#32770") l.Add((long)h); return true; }, IntPtr.Zero); return l.ToArray(); }
  public static void Mouse(uint flags) { mouse_event(flags, 0, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(80); }
  public static void Move(int x, int y) { SetCursorPos(x, y); mouse_event(1, 0, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(30); }
  public static void Keys(params byte[] keys) { foreach (var k in keys) keybd_event(k, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(60); Array.Reverse(keys); foreach (var k in keys) keybd_event(k, 0, 2, IntPtr.Zero); }
}
'@

$script:failed = 0
function Check([string]$What, [bool]$Ok) { if ($Ok) { Write-Host "  ok    $What" } else { Write-Host "::error::$Part`: $What"; $script:failed++ } }
# Some time after the start, ARM runners open a console that offers to install
# Linux, in the middle of whatever is tested.
$null = Start-ThreadJob { while ($true) { Get-Process wsl -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 250 } }
# Runners also show system notices and an open Start menu.
function Clear-Screen {
  # Closing one notice can open the next.
  1..4 | ForEach-Object { foreach ($h in [Win]::Notices()) { [void][Win]::PostMessage([IntPtr]$h, 0x10, 0, 0) }; Start-Sleep -Milliseconds 400 }
  Clear-Desktop
  [Win]::Keys(0x1B)
  Hide-Others
}
function Hide-Others { $e = Get-Engine; [Win]::Tidy($(if ($e) { $e.Id } else { 0 })); Start-Sleep -Milliseconds 500 }
# Waits for the program to end and returns what it said.
function Engine { $said = & $Exe @args 2>&1 | ForEach-Object { "$_" } | Out-String; if ($LASTEXITCODE -ne 0) { Write-Host "  engine $args said: $said" }; $said.Trim() }
# The dock's helpers run the same program a moment longer to tidy up.
function Stop-Engine {
  $p = Get-Engine; Engine quit | Out-Null
  $ended = $p.WaitForExit(20000) # it puts Windows' settings back first
  for ($i = 0; $i -lt 20 -and (Get-Process winthemr-engine -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Milliseconds 250 }
  $ended -and -not (Get-Process winthemr-engine -ErrorAction SilentlyContinue)
}
# Its helpers are the same program, with --guard or --watch.
function Get-Engines {
  if (-not (Get-Process winthemr-engine -ErrorAction SilentlyContinue)) { return }
  $ids = (Get-CimInstance Win32_Process -Filter "Name = 'winthemr-engine.exe'" | Where-Object CommandLine -notmatch ' --(guard|watch) ').ProcessId
  if ($ids) { Get-Process -Id $ids -ErrorAction SilentlyContinue | Sort-Object StartTime }
}
function Get-Engine { Get-Engines | Select-Object -First 1 }
function Read-Picture([string]$File) {
  $b = New-Object Drawing.Bitmap $File; $shot = [Shot]::new(); $shot.W = $b.Width; $shot.H = $b.Height; $shot.P = [int[]]::new($b.Width * $b.Height)
  $d = $b.LockBits([Drawing.Rectangle]::new(0, 0, $b.Width, $b.Height), 'ReadOnly', 'Format32bppArgb')
  [Runtime.InteropServices.Marshal]::Copy($d.Scan0, $shot.P, 0, $shot.P.Length); $b.UnlockBits($d); $b.Dispose(); $shot
}
function Shot([string]$Name, [switch]$AsIs) { if (-not $AsIs) { Hide-Others }; $file = Join-Path $Out "$Name.png"; Save-Screenshot $file; Read-Picture $file }
function New-Theme([string]$Id, [hashtable]$Theme) {
  $dir = (New-Item -ItemType Directory -Force (Join-Path $env:WINTHEMR_DATA "themes\$Id")).FullName
  $Theme.meta = @{ id = $Id; name = $Id }
  $Theme | ConvertTo-Json -Depth 20 | Set-Content -Encoding utf8NoBOM (Join-Path $dir 'theme.json')
  $dir
}
function Color([string]$c) { @{ source = @{ type = 'color'; color = $c } } }
function Shape([string]$c, [hashtable]$More = @{}) { @{ x = 0; y = 0; width = 200; height = 120; content = @{ type = 'shape'; shape = 'rect'; fill = @{ type = 'solid'; color = $c }; radius = 0 } } + $More }

# Processor time comes from Windows' own accounting, wakeups are context switches of all threads.
function Measure-Cost([string]$Name, [int]$Seconds) {
  $p = Get-Engine; $cores = [Environment]::ProcessorCount
  $switches = { (Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess = $($p.Id)" | Measure-Object ContextSwitchesPersec -Sum).Sum }
  Engine stats | Out-Null  # starts a new period for the frame rate
  $s0 = & $switches; $p.Refresh(); $c0 = $p.TotalProcessorTime.TotalMilliseconds; $clock = [Diagnostics.Stopwatch]::StartNew()
  Start-Sleep $Seconds
  $p.Refresh(); $ms = $p.TotalProcessorTime.TotalMilliseconds - $c0; $time = $clock.Elapsed.TotalMilliseconds; $s1 = & $switches
  $stats = Engine stats | ConvertFrom-Json; $fps = $stats.fps
  if ($stats.widgets) { Write-Host "  $Name, drawing in ms per second: $(($stats.widgets | ForEach-Object { "$($_.id) $([Math]::Round($_.ms_per_second ?? $_.msPerSecond, 2))" }) -join ', ')" }
  $row = [ordered]@{ what = $Name; cpuOfPcPercent = [Math]::Round(100 * $ms / $time / $cores, 2); cpuOfOneCorePercent = [Math]::Round(100 * $ms / $time, 2)
    privateMb = [Math]::Round($p.PrivateMemorySize64 / 1MB, 1); workingSetMb = [Math]::Round($p.WorkingSet64 / 1MB, 1); wakeupsPerSecond = [Math]::Round(($s1 - $s0) / $time * 1000, 1); framesPerSecond = [Math]::Round($fps, 1); cores = $cores }
  Write-Host ($row | ConvertTo-Json -Compress)
  $row | ConvertTo-Json | Set-Content (Join-Path $Out "cost-$Name.json")
  if ($env:GITHUB_STEP_SUMMARY) { "| $Name | $($row.cpuOfPcPercent)% | $($row.cpuOfOneCorePercent)% | $($row.privateMb) MB | $($row.wakeupsPerSecond) | $($row.framesPerSecond) |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  $row
}

# A white window over the whole desktop, with -Full also over the taskbar, as
# games are. Returns its process once it is there.
function Start-Cover([switch]$Full) {
  $file = Join-Path $env:WINTHEMR_DATA 'cover.ps1'
  $bare = if ($Full) { '$f.FormBorderStyle = "None"; $f.TopMost = $true; $f.Add_Shown({ $f.Activate() });' } else { '' }
  'Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; ' + $bare + ' $f.WindowState = "Maximized"; $f.BackColor = "White"; [Windows.Forms.Application]::Run($f)' | Set-Content $file
  $cover = Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-File', $file
  $share = 0; for ($i = 0; $i -lt 30 -and $share -lt 98; $i++) { Start-Sleep 1; $share = [Pic]::Share((Shot 'covered' -AsIs), 0xFFFFFF, 10, 60, 1000, 600) }
  Check 'covered: the test window really covers the desktop' ($share -ge 98)
  Start-Sleep 3
  $cover
}
