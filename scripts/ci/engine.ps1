# Runs the engine on a real desktop and checks what a person would see.
#   themes  every built-in theme as a picture, without touching the desktop
#   desktop apply, widgets, editing, Explorer restart, restore
#   video   a film as wallpaper
#   cost    CPU, memory and wakeups
param([ValidateSet('themes', 'desktop', 'video', 'cost')][string]$Part, [string]$Exe = 'winthemr-engine.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
. $PSScriptRoot/desktop.ps1
[void][WtDesktop]::SetProcessDPIAware()
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP "wt-engine-$Part")).FullName
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing, System.Drawing.Common, System.Drawing.Primitives, System.Runtime, System.Runtime.InteropServices, System.Collections -IgnoreWarnings -WarningAction SilentlyContinue @'
using System; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices; using System.Text;
public static class Pic {
  static int[] Read(string file, out int w, out int h) {
    using (var b = new Bitmap(file)) {
      w = b.Width; h = b.Height; var all = new int[w * h];
      var d = b.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
      Marshal.Copy(d.Scan0, all, 0, all.Length); b.UnlockBits(d); return all;
    }
  }
  static int Far(int a, int b) { return Math.Max(Math.Abs((a >> 16 & 255) - (b >> 16 & 255)), Math.Max(Math.Abs((a >> 8 & 255) - (b >> 8 & 255)), Math.Abs((a & 255) - (b & 255)))); }
  // Percent of pixels that differ clearly. The bottom strip (taskbar clock) is left out.
  public static double Diff(string f, string g) {
    int w, h, w2, h2; var a = Read(f, out w, out h); var b = Read(g, out w2, out h2); if (w != w2 || h != h2) return 100;
    int n = 0, end = w * (h - 60); for (int i = 0; i < end; i++) if (Far(a[i], b[i]) > 12) n++; return 100.0 * n / end;
  }
  // Percent of pixels near one colour inside a part of the picture.
  public static double Share(string f, int rgb, int x, int y, int cw, int ch) {
    int w, h; var a = Read(f, out w, out h); int n = 0, all = 0;
    for (int j = Math.Max(0, y); j < Math.Min(h, y + ch); j++) for (int i = Math.Max(0, x); i < Math.Min(w, x + cw); i++) { all++; if (Far(a[j * w + i], rgb) <= 12) n++; }
    return all == 0 ? 0 : 100.0 * n / all;
  }
  public static int Colors(string f) { int w, h; var a = Read(f, out w, out h); var s = new System.Collections.Generic.HashSet<int>(); for (int i = 0; i < a.Length; i += 7) s.Add(a[i] & 0xF8F8F8); return s.Count; }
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
  public static void Mouse(uint flags) { mouse_event(flags, 0, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(80); }
  public static void Move(int x, int y) { SetCursorPos(x, y); mouse_event(1, 0, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(30); }
  public static void Keys(params byte[] keys) { foreach (var k in keys) keybd_event(k, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(60); Array.Reverse(keys); foreach (var k in keys) keybd_event(k, 0, 2, IntPtr.Zero); }
}
'@

$script:failed = 0
function Check([string]$What, [bool]$Ok) { if ($Ok) { Write-Host "  ok    $What" } else { Write-Host "::error::$Part`: $What"; $script:failed++ } }
# Waits for the program to end and returns what it said.
function Engine { $said = & $Exe @args 2>&1 | ForEach-Object { "$_" } | Out-String; if ($LASTEXITCODE -ne 0) { Write-Host "  engine $args said: $said" }; $said.Trim() }
function Get-Engine { Get-Process winthemr-engine -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1 }
function Shot([string]$Name) { $file = Join-Path $Out "$Name.png"; Save-Screenshot $file; $file }
function New-Theme([string]$Id, [hashtable]$Theme) {
  $dir = (New-Item -ItemType Directory -Force (Join-Path $env:WINTHEMR_DATA "themes\$Id")).FullName
  $Theme.meta = @{ id = $Id; name = $Id }
  $Theme | ConvertTo-Json -Depth 20 | Set-Content -Encoding utf8NoBOM (Join-Path $dir 'theme.json')
  $dir
}
function Color([string]$c) { @(@{ source = @{ type = 'color'; color = $c } }) }
function Shape([string]$c, [hashtable]$More = @{}) { @{ x = 0; y = 0; width = 200; height = 120; content = @{ type = 'shape'; shape = 'rect'; fill = @{ type = 'solid'; color = $c }; radius = 0 } } + $More }

function Test-Themes {
  $ids = Get-ChildItem content/themes/*.json | ForEach-Object BaseName
  Check "there are built-in themes ($($ids.Count))" ($ids.Count -gt 5)
  foreach ($id in $ids) {
    $file = Join-Path $Out "$id.png"
    $time = Measure-Command { Engine render-thumb "builtin:$id" $file 1280 720 | Out-Null }
    $colors = if (Test-Path $file) { [Pic]::Colors($file) } else { 0 }
    Check "$id is drawn ($colors colours, $([int]$time.TotalMilliseconds) ms)" ($colors -gt 8)
  }
}

function Test-Desktop {
  $desk = [Environment]::GetFolderPath('Desktop')
  1..3 | ForEach-Object { Set-Content (Join-Path $desk "Icon $_.txt") 'x' }
  Clear-Desktop; Start-Sleep 2
  $before = Shot '00-before'

  $magenta = New-Theme 'magenta' @{ wallpapers = Color '#FF00FF' }
  Engine apply $magenta | Out-Null
  Start-Sleep 2
  $shot = Shot '01-magenta'
  $share = [Pic]::Share($shot, 0xFF00FF, 400, 100, 500, 400)
  Check "the wallpaper fills the desktop ($([int]$share)%)" ($share -gt 97)
  $icons = [Pic]::Share($shot, 0xFF00FF, 0, 0, 100, 300)
  Check "icons stay above the wallpaper ($([int]$icons)% uncovered beside them)" ($icons -gt 20 -and $icons -lt 97)
  $engine = Get-Engine
  Check 'one engine is running' (@(Get-Process winthemr-engine).Count -eq 1)
  Engine run | Out-Null
  Check 'a second start does nothing' (@(Get-Process winthemr-engine).Count -eq 1)

  foreach ($id in 'northern-lights', 'mission-control', 'pixel-parlor', 'abyss', 'paper-hills') {
    Engine apply "builtin:$id" | Out-Null
    Start-Sleep 4
    $shot = Shot "02-$id"
    Check "$id changes the screen ($([int][Pic]::Diff($before, $shot))%)" ([Pic]::Diff($before, $shot) -gt 50)
  }

  # Widgets with exact colours in exact places.
  $green = @{ id = 'box'; name = 'Box'; x = 500; y = 200; width = 200; height = 120; layers = @((Shape '#00FF00' @{ onClick = @{ type = 'open'; target = 'https://example.com' } })) }
  $script = @{ id = 'script'; name = 'Script'; x = 800; y = 200; width = 200; height = 120; props = @{ on = $false }; layers = @((Shape '#0000FF' @{ visible = '{prop.on}' })); script = "fn start() { set(`"on`", true); }" }
  $theme = New-Theme 'boxes' @{ wallpapers = Color '#101010'; widgets = @($green, $script) }
  Engine apply $theme | Out-Null
  [Win]::Move(700, 600); Start-Sleep 2
  $shot = Shot '03-boxes'
  Check 'a widget is drawn in its place' ([Pic]::Share($shot, 0x00FF00, 502, 202, 196, 116) -gt 98)
  Check 'and nowhere else' ([Pic]::Share($shot, 0x00FF00, 480, 330, 240, 60) -eq 0)
  Check 'a script changed its widget' ([Pic]::Share($shot, 0x0000FF, 802, 202, 196, 116) -gt 98)

  # A link in a theme from elsewhere must ask first.
  [Win]::Move(600, 260); [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep 2
  $asks = [Win]::List($engine.Id) -split "`n" | Where-Object { $_ -match '\|#32770\|' }
  Shot '04-question' | Out-Null
  Check 'a shared theme asks before it opens a link' ([bool]$asks)
  if ($asks) { [void][Win]::PostMessage([IntPtr][long]($asks -split '\|')[0], 0x10, 0, 0) }

  Engine edit on | Out-Null; Start-Sleep 1
  [Win]::Move(600, 260); [Win]::Mouse(2)
  1..10 | ForEach-Object { [Win]::Move(600 + 10 * $_, 260 + 12 * $_) }
  Shot '05-arranging' | Out-Null
  [Win]::Mouse(4); Engine edit off | Out-Null; Start-Sleep 1
  $moved = ((Get-Content (Join-Path $env:WINTHEMR_DATA 'state.json') -Raw | ConvertFrom-Json).theme.widgets | Where-Object id -eq 'box')
  Check "dragging moves a widget and is remembered (500,200 -> $($moved.x),$($moved.y))" ([Math]::Abs($moved.x - 600) -lt 12 -and [Math]::Abs($moved.y - 320) -lt 12)

  Get-Process explorer | Stop-Process -Force
  Start-Sleep 4
  if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 4 }
  Clear-Desktop; Start-Sleep 5
  $shot = Shot '06-new-explorer'
  Check 'the wallpaper returns after Explorer restarts' ([Pic]::Share($shot, 0x101010, 400, 400, 500, 150) -gt 80)
  Check 'the engine survived it' ((Get-Engine).Id -eq $engine.Id)

  $said = Engine stats
  Write-Host $said
  Check 'stats answers' ($said -match 'cpuPercent')

  Engine restore | Write-Host
  Start-Sleep 3; Clear-Desktop
  $shot = Shot '07-restored'
  Check "restore brings the old desktop back ($([Math]::Round([Pic]::Diff($before, $shot), 1))% differs)" ([Pic]::Diff($before, $shot) -lt 5)

  # A killed engine must not leave a dead desktop behind.
  Engine apply $magenta | Out-Null; Start-Sleep 2
  Stop-Process -Id (Get-Engine).Id -Force; Start-Sleep 3
  $shot = Shot '08-killed'
  Check 'the old wallpaper is back after a crash' ([Pic]::Share($shot, 0xFF00FF, 400, 100, 500, 400) -lt 5)
  Engine restore | Out-Null
}

function Test-Video {
  $dir = New-Theme 'film' @{ wallpapers = @(@{ source = @{ type = 'video'; asset = 'assets/film.mp4'; muted = $true } }) }
  New-Item -ItemType Directory -Force "$dir\assets" | Out-Null
  & ffmpeg -loglevel error -y -f lavfi -i 'testsrc2=s=1280x720:r=30:d=4' -pix_fmt yuv420p "$dir\assets\film.mp4"
  Clear-Desktop
  Engine apply $dir | Out-Null; Start-Sleep 6
  $a = Shot 'film-1'; Start-Sleep 1; $b = Shot 'film-2'
  Check "the film is shown ($([Pic]::Colors($a)) colours)" ([Pic]::Colors($a) -gt 100)
  Check "and it moves ($([Math]::Round([Pic]::Diff($a, $b), 1))%)" ([Pic]::Diff($a, $b) -gt 0.5)
  Measure-Cost 'film' 20
  Engine restore | Out-Null
}

# Processor time comes from Windows' own accounting, wakeups are context switches of all threads.
function Measure-Cost([string]$Name, [int]$Seconds) {
  $p = Get-Engine; $cores = [Environment]::ProcessorCount
  $switches = { (Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess = $($p.Id)" | Measure-Object ContextSwitchesPersec -Sum).Sum }
  $s0 = & $switches; $p.Refresh(); $c0 = $p.TotalProcessorTime.TotalMilliseconds; $clock = [Diagnostics.Stopwatch]::StartNew()
  Start-Sleep $Seconds
  $p.Refresh(); $ms = $p.TotalProcessorTime.TotalMilliseconds - $c0; $time = $clock.Elapsed.TotalMilliseconds; $s1 = & $switches
  $fps = (Engine stats | ConvertFrom-Json).fps
  $row = [ordered]@{ what = $Name; cpuOfPcPercent = [Math]::Round(100 * $ms / $time / $cores, 2); cpuOfOneCorePercent = [Math]::Round(100 * $ms / $time, 2)
    privateMb = [Math]::Round($p.PrivateMemorySize64 / 1MB, 1); workingSetMb = [Math]::Round($p.WorkingSet64 / 1MB, 1); wakeupsPerSecond = [Math]::Round(($s1 - $s0) / $time * 1000, 1); framesPerSecond = [Math]::Round($fps, 1); cores = $cores }
  Write-Host ($row | ConvertTo-Json -Compress)
  $row | ConvertTo-Json | Set-Content (Join-Path $Out "cost-$Name.json")
  if ($env:GITHUB_STEP_SUMMARY) { "| $Name | $($row.cpuOfPcPercent)% | $($row.cpuOfOneCorePercent)% | $($row.privateMb) MB | $($row.wakeupsPerSecond) | $($row.framesPerSecond) |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  $row
}

function Test-Cost {
  if ($env:GITHUB_STEP_SUMMARY) { "Software rendering (no graphics card on this runner)`n`n| What | CPU, whole PC | CPU, one core | Private memory | Wakeups/s | Frames/s |`n| --- | --- | --- | --- | --- | --- |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  $widgets = foreach ($id in 'big-clock', 'calendar', 'system-rings', 'storage', 'quote') {
    $w = (Get-Content "content/widgets/$id.json" -Raw | ConvertFrom-Json -AsHashtable).widget
    $w.id = $id; $w.anchor = 'topLeft'; $w.x = 40 + 330 * (@($w).Count - 1); $w
  }
  0..4 | ForEach-Object { $widgets[$_].x = 30 + 200 * $_; $widgets[$_].y = 30 + 110 * $_ }
  $still = New-Theme 'still' @{ wallpapers = @(@{ source = @{ type = 'gradient'; stops = @('#17181C', '#24262C'); angle = 160 } }); widgets = $widgets }
  $moving = New-Theme 'moving' @{ wallpapers = @(@{ source = (Get-Content content/wallpapers/aurora.json -Raw | ConvertFrom-Json -AsHashtable).wallpaper }); widgets = $widgets }
  Clear-Desktop
  Engine apply $still | Out-Null; Start-Sleep 12; Shot 'still' | Out-Null
  $row = Measure-Cost 'still' 45
  Check "still: CPU $($row.cpuOfPcPercent)% is under 1%" ($row.cpuOfPcPercent -lt 1)
  Check "still: memory $($row.privateMb) MB is under 80 MB" ($row.privateMb -lt 80)
  Engine apply $moving | Out-Null; Start-Sleep 8; Shot 'moving' | Out-Null
  $row = Measure-Cost 'moving' 30
  Check "moving: memory $($row.privateMb) MB is under 200 MB" ($row.privateMb -lt 200)
  # A window over everything pauses the animation.
  Add-Type -AssemblyName System.Windows.Forms
  $cover = Start-Process pwsh -PassThru -ArgumentList '-NoProfile', '-Command', 'Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.WindowState = "Maximized"; $f.Text = "Cover"; [Windows.Forms.Application]::Run($f)'
  Start-Sleep 8; Shot 'covered' | Out-Null
  $row = Measure-Cost 'covered' 20
  Check "covered: CPU $($row.cpuOfPcPercent)% is under 0.5%" ($row.cpuOfPcPercent -lt 0.5)
  Stop-Process -Id $cover.Id -Force
  Engine restore | Out-Null
}

try {
  switch ($Part) { 'themes' { Test-Themes } 'desktop' { Test-Desktop } 'video' { Test-Video } 'cost' { Test-Cost } }
} catch { Write-Host "::error::$Part`: $_ $($_.ScriptStackTrace)"; $script:failed++; Shot 'error' | Out-Null }
finally {
  if (Get-Engine) { Engine quit | Out-Null }
  Get-Content (Join-Path $env:WINTHEMR_DATA 'logs\engine.log') -ErrorAction SilentlyContinue | Select-Object -Last 60
}
if ($script:failed) { Write-Host "$($script:failed) failed"; exit 1 }
