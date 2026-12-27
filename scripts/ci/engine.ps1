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
# Runners also show system notices and an open Start menu.
function Clear-Screen {
  # Closing one notice can open the next.
  1..4 | ForEach-Object { foreach ($h in [Win]::Notices()) { [void][Win]::PostMessage([IntPtr]$h, 0x10, 0, 0) }; Start-Sleep -Milliseconds 400 }
  Clear-Desktop
  Get-Process wsl -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  [Win]::Keys(0x1B)
  Hide-Others
}
function Hide-Others { $e = Get-Engine; [Win]::Tidy($(if ($e) { $e.Id } else { 0 })); Start-Sleep -Milliseconds 500 }
# Waits for the program to end and returns what it said.
function Engine { $said = & $Exe @args 2>&1 | ForEach-Object { "$_" } | Out-String; if ($LASTEXITCODE -ne 0) { Write-Host "  engine $args said: $said" }; $said.Trim() }
# The dock's helpers run the same program a moment longer to tidy up.
function Stop-Engine {
  $p = Get-Engine; Engine quit | Out-Null
  $ended = $p.WaitForExit(5000)
  for ($i = 0; $i -lt 20 -and (Get-Engine); $i++) { Start-Sleep -Milliseconds 250 }
  $ended -and -not (Get-Engine)
}
function Get-Engine { Get-Process winthemr-engine -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1 }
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

function Test-Themes {
  $ids = Get-ChildItem content/themes/*.json | ForEach-Object BaseName
  Check "there are built-in themes ($($ids.Count))" ($ids.Count -gt 5)
  foreach ($id in $ids) {
    $file = Join-Path $Out "$id.png"
    $time = Measure-Command { Engine render-thumb "builtin:$id" $file 1280 720 | Out-Null }
    $colors = if (Test-Path $file) { [Pic]::Colors((Read-Picture $file)) } else { 0 }
    Engine render-thumb "builtin:$id" (Join-Path $Out "$id-start.png") 1280 720 start | Out-Null
    Check "$id is drawn ($colors colours, $([int]$time.TotalMilliseconds) ms)" ($colors -gt 8)
  }
}

# Whether the taskbar hides itself: what Explorer does now, and what it saved.
function Get-AutoHide {
  $saved = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3' -ErrorAction SilentlyContinue).Settings
  [pscustomobject]@{ now = ([Win]::TaskbarState() -band 1) -eq 1; saved = $saved -and ($saved[8] -band 1) -eq 1 }
}

function Test-Desktop {
  $desk = [Environment]::GetFolderPath('Desktop')
  1..3 | ForEach-Object { Set-Content (Join-Path $desk "Icon $_.txt") 'x' }
  Clear-Screen; Start-Sleep 2
  $before = Shot '00-before'

  $magenta = New-Theme 'magenta' @{ wallpapers = @(Color '#FF00FF') }
  Engine apply $magenta | Out-Null
  Start-Sleep 2
  $shot = Shot '01-magenta'
  Check 'the program has its icon and name' ((Get-Item $Exe).VersionInfo.FileDescription -eq 'WinThemr')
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

  Write-Host "  $(@(Get-Process winthemr-engine).Count) engine processes, with the dock's helpers"

  # Widgets with exact colours in exact places.
  $green = @{ id = 'box'; name = 'Box'; x = 500; y = 200; width = 200; height = 120; layers = @((Shape '#00FF00' @{ onClick = @{ type = 'open'; target = 'https://example.com' } })) }
  $script = @{ id = 'script'; name = 'Script'; x = 800; y = 200; width = 200; height = 120; props = @{ on = $false }; layers = @((Shape '#0000FF' @{ visible = '{prop.on}' })); script = "fn start() { set(`"on`", true); }" }
  $theme = New-Theme 'boxes' @{ wallpapers = @(Color '#101010'); widgets = @($green, $script) }
  Engine apply $theme | Out-Null
  [Win]::Move(700, 600); Start-Sleep 2
  $shot = Shot '03-boxes'
  Check 'a widget is drawn in its place' ([Pic]::Share($shot, 0x00FF00, 502, 202, 196, 116) -gt 98)
  Check 'and nowhere else' ([Pic]::Share($shot, 0x00FF00, 480, 330, 240, 60) -eq 0)
  Check 'a script changed its widget' ([Pic]::Share($shot, 0x0000FF, 802, 202, 196, 116) -gt 98)

  # Themes are made for bigger screens; widgets make room for the icons.
  $corner = @{ id = 'corner'; name = 'Corner'; x = 20; y = 20; width = 200; height = 120; layers = @((Shape '#00FF00')) }
  Engine apply (New-Theme 'corner' @{ wallpapers = @(Color '#101010'); widgets = @($corner) }) | Out-Null
  Start-Sleep 5
  $shot = Shot '04-corner'
  Check 'a widget makes room for the icons' ([Pic]::Share($shot, 0x00FF00, 0, 0, 76, 640) -eq 0)
  $size = [Pic]::Share($shot, 0x00FF00, 0, 0, 1024, 700) / 100 * 1024 * 700
  Check "and is still all there ($([int]$size) of 24000 pixels)" ([Math]::Abs($size - 24000) -lt 300)
  Engine apply $theme | Out-Null
  [Win]::Move(700, 600); Start-Sleep 2

  # A link in a theme from elsewhere must ask first.
  [Win]::Move(600, 260); [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep 2
  $asks = [Win]::List($engine.Id) -split "`n" | Where-Object { $_ -match '\|#32770\|' }
  Shot '04-question' -AsIs | Out-Null
  Check 'a shared theme asks before it opens a link' ([bool]$asks)
  if ($asks) { [void][Win]::PostMessage([IntPtr][long]($asks -split '\|')[0], 0x111, 7, 0) }  # No

  Engine edit on | Out-Null; Start-Sleep 1
  [Win]::Move(600, 260); [Win]::Mouse(2)
  1..10 | ForEach-Object { [Win]::Move(600 + 10 * $_, 260 + 12 * $_) }
  Shot '05-arranging' -AsIs | Out-Null
  [Win]::Mouse(4); Engine edit off | Out-Null; Start-Sleep 1
  $moved = ((Get-Content (Join-Path $env:WINTHEMR_DATA 'state.json') -Raw | ConvertFrom-Json).theme.widgets | Where-Object id -eq 'box')
  Check "dragging moves a widget and is remembered (500,200 -> $($moved.x),$($moved.y))" ([Math]::Abs($moved.x - 600) -lt 12 -and [Math]::Abs($moved.y - 320) -lt 12)

  Write-Host "  taskbar hides itself before Explorer ends: $(Get-AutoHide)"
  Get-Process explorer | Stop-Process -Force
  Start-Sleep 4
  if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 4 }
  Clear-Screen; Start-Sleep 5
  $shot = Shot '06-new-explorer'
  Check 'the wallpaper returns after Explorer restarts' ([Pic]::Share($shot, 0x101010, 400, 400, 500, 150) -gt 80)
  $hide = Get-AutoHide
  Check "the taskbar did not start to hide itself ($hide)" (-not $hide.now)
  Check 'the engine survived it' ((Get-Engine).Id -eq $engine.Id)

  $said = Engine stats
  Write-Host ($said -replace '\s+', ' ')
  Check 'stats answers' ($said -match 'cpuPercent')

  Engine restore | Write-Host
  Start-Sleep 3; Clear-Screen
  $shot = Shot '07-restored'
  # Without the corner where Windows shows its own notices.
  $change = [Pic]::DiffIn($before, $shot, 0, 0, 1024, 580, 12)
  Check "restore brings the old desktop back ($([Math]::Round($change, 1))% differs)" ($change -lt 3)

  # Writing in a note, live weather, and the way out that always works.
  $note = @{ id = 'note'; name = 'Note'; x = 500; y = 200; width = 200; height = 120; layers = @(@{ id = 'paper'; x = 0; y = 0; width = 200; height = 120; content = @{ type = 'note'; placeholder = 'Write' } }) }
  $sky = @{ id = 'sky'; name = 'Sky'; x = 800; y = 200; width = 200; height = 120; props = @{ on = $false; city = 'Lisbon' }; layers = @((Shape '#0000FF' @{ visible = '{prop.on}' })); script = 'fn tick() { set("on", get("weather.temp") != ()); }' }
  Engine apply (New-Theme 'living' @{ wallpapers = @(Color '#101010'); widgets = @($note, $sky) }) | Out-Null
  Start-Sleep 2; Hide-Others
  [Win]::Move(600, 260); [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep 1
  foreach ($key in [Text.Encoding]::ASCII.GetBytes('MILK')) { [Win]::Keys($key) }
  Shot '09-writing' -AsIs | Out-Null
  [Win]::Move(700, 600); [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep 1
  $notes = Get-Content (Join-Path $env:WINTHEMR_DATA 'notes.json') -Raw -ErrorAction SilentlyContinue
  Check 'a note keeps what was typed' ($notes -match 'milk')
  Start-Sleep 6
  $shot = Shot '10-living'
  # The weather service is not ours, so this only warns.
  if ([Pic]::Share($shot, 0x0000FF, 802, 202, 196, 116) -gt 98) { Write-Host '  ok    the weather arrived' } else { Write-Host '::warning::desktop: no weather within 10 seconds' }
  [Win]::Keys(0x11, 0x12, 0x10, 0x5A); Start-Sleep 5
  $change = [Pic]::DiffIn($before, (Shot '11-panic'), 0, 0, 1024, 580, 12)
  Check "Ctrl+Alt+Shift+Z puts everything back ($([Math]::Round($change, 1))% differs)" ($change -lt 3)

  Check 'nothing is left on the undo list' (@((Get-Content (Join-Path $env:WINTHEMR_DATA 'restore\journal.json') -Raw -ErrorAction SilentlyContinue | ConvertFrom-Json).entries).Where({ $_ }).Count -eq 0)

  # Started by Windows: no arguments, and the last theme is back.
  Engine apply $magenta | Out-Null
  Check 'quit ends the engine' (Stop-Engine)
  Start-Process $Exe; Start-Sleep 4
  Check 'a plain start brings the last theme back' ([Pic]::Share((Shot '12-autostart'), 0xFF00FF, 400, 100, 500, 400) -gt 97)
  Stop-Engine | Out-Null
  Engine restore | Out-Null
  Check 'restore works without a running engine' ($LASTEXITCODE -eq 0 -and -not (Get-Engine))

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
  Clear-Screen
  Engine apply $dir | Out-Null; Start-Sleep 6
  $a = Shot 'film-1'; Start-Sleep 1; $b = Shot 'film-2'
  Check "the film is shown ($([Pic]::Colors($a)) colours)" ([Pic]::Colors($a) -gt 100)
  Check "and it moves ($([Math]::Round([Pic]::Diff($a, $b), 1))%)" ([Pic]::Diff($a, $b) -gt 0.5)
  Measure-Cost 'film' 20 | Out-Null
  Engine restore | Out-Null
}

# Processor time comes from Windows' own accounting, wakeups are context switches of all threads.
function Measure-Cost([string]$Name, [int]$Seconds) {
  $p = Get-Engine; $cores = [Environment]::ProcessorCount
  $switches = { (Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess = $($p.Id)" | Measure-Object ContextSwitchesPersec -Sum).Sum }
  Engine stats | Out-Null  # starts a new period for the frame rate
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

# A part of the desktop without icons, widgets, notices or the build number.
$Bare = 640, 20, 360, 200
function Assert-Wallpaper([string]$Name, $Before, $Now) {
  $change = [Pic]::DiffIn($Before, $Now, $Bare[0], $Bare[1], $Bare[2], $Bare[3], 12)
  Check "$Name`: our wallpaper is on screen ($([int]$change)% differs from the stock one)" ($change -gt 95)
}

function Test-Cost {
  if ($env:GITHUB_STEP_SUMMARY) { "Software rendering (no graphics card on this runner)`n`n| What | CPU, whole PC | CPU, one core | Private memory | Wakeups/s | Frames/s |`n| --- | --- | --- | --- | --- | --- |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  $widgets = foreach ($id in 'big-clock', 'calendar', 'system-rings', 'storage', 'quote') {
    $w = (Get-Content "content/widgets/$id.json" -Raw | ConvertFrom-Json -AsHashtable).widget
    $w.id = $id; $w.anchor = 'topLeft'; $w
  }
  0..4 | ForEach-Object { $widgets[$_].x = 110 + 130 * $_; $widgets[$_].y = (20, 240, 240, 480, 600)[$_] }
  $still = New-Theme 'still' @{ wallpapers = @(@{ source = @{ type = 'gradient'; stops = @('#17181C', '#24262C'); angle = 160 } }); widgets = $widgets }
  $moving = New-Theme 'moving' @{ wallpapers = @(@{ source = (Get-Content content/wallpapers/aurora.json -Raw | ConvertFrom-Json -AsHashtable).wallpaper }); widgets = $widgets }
  $light = New-Theme 'light' @{ wallpapers = @(@{ source = (Get-Content content/wallpapers/fireflies.json -Raw | ConvertFrom-Json -AsHashtable).wallpaper }); widgets = $widgets }
  Clear-Screen; Start-Sleep 1
  $before = Shot 'before'
  Engine apply $still | Out-Null; Start-Sleep 12
  Assert-Wallpaper 'still' $before (Shot 'still')
  $row = Measure-Cost 'still' 45
  Check "still: CPU $($row.cpuOfPcPercent)% is under 1%" ($row.cpuOfPcPercent -lt 1)
  Check "still: memory $($row.privateMb) MB is under 80 MB" ($row.privateMb -lt 80)
  Engine apply $moving | Out-Null; Start-Sleep 8
  $first = Shot 'moving'
  Assert-Wallpaper 'moving' $before $first
  Start-Sleep 3
  $change = [Pic]::DiffIn($first, (Shot 'moving-later'), $Bare[0], $Bare[1], $Bare[2], $Bare[3], 2)
  Check "moving: the wallpaper moves on screen ($([int]$change)% of it changed in 3 s)" ($change -gt 20)
  $row = Measure-Cost 'moving' 30
  # Without a graphics card a heavy shader is held to a quarter of one core.
  Check "moving: shader frames keep coming ($($row.framesPerSecond) per second)" ($row.framesPerSecond -ge 5)
  Check "moving: CPU $($row.cpuOfOneCorePercent)% of one core respects the software budget" ($row.cpuOfOneCorePercent -lt 40)
  Check "moving: memory $($row.privateMb) MB is under 200 MB" ($row.privateMb -lt 200)
  Engine apply $light | Out-Null; Start-Sleep 5
  $first = Shot 'particles'; Assert-Wallpaper 'particles' $before $first
  $lightRow = Measure-Cost 'particles' 20
  Check "particles: $($lightRow.framesPerSecond) of 30 frames per second" ($lightRow.framesPerSecond -ge 24)
  Engine apply $moving | Out-Null; Start-Sleep 3
  # A window over everything pauses the animation.
  $file = Join-Path $env:WINTHEMR_DATA 'cover.ps1'
  'Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.WindowState = "Maximized"; $f.BackColor = "White"; [Windows.Forms.Application]::Run($f)' | Set-Content $file
  $cover = Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-File', $file
  Start-Sleep 8
  Check 'covered: the test window really covers the desktop' ([Pic]::Share((Shot 'covered' -AsIs), 0xFFFFFF, 10, 60, 1000, 600) -gt 98)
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
