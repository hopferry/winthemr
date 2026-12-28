# Living wallpapers on a real desktop, with a real mouse.
#   play  walk, pick up, drop, throw, click, pages, memory, icons, drag-select
#   farm  a painted scene with a flock, for looking at
#   cost  CPU and memory; without a graphics card the processor draws (WARP)
param([ValidateSet('play', 'farm', 'cost')][string]$Part, [string]$Exe = 'winthemr-engine.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP "wt-scenes-$Part")).FullName
$env:WINTHEMR_TRACE_SCENES = 1
. $PSScriptRoot/tools.ps1
Add-Type -AssemblyName System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Find {
  // Middle and size of everything in one colour: x, y, width, height.
  public static int[] Box(int[] p, int w, int h, int rgb) {
    int l = w, t = h, r = -1, b = -1;
    for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
      int c = p[y * w + x]; if (Math.Abs((c >> 16 & 255) - (rgb >> 16 & 255)) > 14 || Math.Abs((c >> 8 & 255) - (rgb >> 8 & 255)) > 14 || Math.Abs((c & 255) - (rgb & 255)) > 14) continue;
      if (x < l) l = x; if (x > r) r = x; if (y < t) t = y; if (y > b) b = y; }
    return r < 0 ? null : new[] { (l + r) / 2, (t + b) / 2, r - l + 1, b - t + 1 };
  }
}
'@
$Screen = [Windows.Forms.SystemInformation]::PrimaryMonitorSize
$W = $Screen.Width; $H = $Screen.Height

function Where-Is([string]$Name, [int]$Rgb, [switch]$AsIs) { $s = Shot $Name -AsIs:$AsIs; , [Find]::Box($s.P, $s.W, $s.H, $Rgb) }
function Near($Box, [int]$X, [int]$Y, [int]$By) { $Box -and [Math]::Abs($Box[0] - $X) -le $By -and [Math]::Abs($Box[1] - $Y) -le $By }
function Say($Box) { if ($Box) { "at $($Box[0]),$($Box[1])" } else { 'nowhere' } }
function Glide([int]$X0, [int]$Y0, [int]$X1, [int]$Y1, [int]$Steps = 8) { 1..$Steps | ForEach-Object { [Win]::Move($X0 + ($X1 - $X0) * $_ / $Steps, $Y0 + ($Y1 - $Y0) * $_ / $Steps) } }
function Click([int]$X, [int]$Y) { Glide ($X - 30) ($Y - 12) $X $Y 4; Start-Sleep -Milliseconds 250; [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep -Milliseconds 300 }
function Block([string]$Id, [string]$Color, [int]$X, [int]$Y, [int]$Wide, [int]$High, [hashtable]$More = @{}) {
  @{ id = $Id; x = $X; y = $Y; width = $Wide; height = $High; look = @{ type = 'layers'; layers = @(@{ x = 0; y = 0; width = $Wide; height = $High; content = @{ type = 'shape'; shape = 'rect'; radius = 0; fill = @{ type = 'solid'; color = $Color } } }) } } + $More
}
function Scene([hashtable]$Scene) { @{ source = @{ type = 'scene' } + $Scene } }
function Desktop-Item([string]$Name) {
  $all = [Windows.Automation.AutomationElement]::RootElement.FindAll('Children', [Windows.Automation.Condition]::TrueCondition)
  foreach ($top in $all) {
    if ($top.Current.ClassName -notin 'Progman', 'WorkerW') { continue }
    $is = New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty), $Name
    $found = $top.FindFirst('Descendants', $is)
    if ($found) { return $found }
  }
}
# One stage unit is one pixel here, so places can be checked exactly.
function Test-Play {
  $desk = [Environment]::GetFolderPath('Desktop')
  $opened = Join-Path $env:TEMP 'wt-opened.txt'; Remove-Item $opened -ErrorAction SilentlyContinue
  Set-Content (Join-Path $desk 'Open me.cmd') "@echo yes> `"$opened`""
  Clear-Screen; Start-Sleep 2
  $icon = Desktop-Item 'Open me'; if (-not $icon) { $icon = Desktop-Item 'Open me.cmd' }
  $r = $icon.Current.BoundingRectangle; $ix = [int]($r.X + $r.Width / 2); $iy = [int]($r.Y + $r.Height / 3)
  Write-Host "  icon at $ix,$iy, screen $W x $H"

  $ground = @{ id = 'ground'; points = @(@(200, 480), @(960, 480), @(960, 690), @(200, 690)) }
  $actors = @(
    (Block 'walker' '#0000FF' 500 650 50 50 @{ moves = @(@{ type = 'wander'; zone = 'ground'; speed = 120; rest = 0.4 }) })
    (Block 'ball' '#FF0000' 800 600 60 60 @{ grab = @{ zone = 'ground'; gravity = $true; throw = $true; bounce = 0.2; remember = $true } })
    (Block 'button' '#00FF00' 350 260 120 60)
    (Block 'lamp' '#FFFF00' 520 260 60 60 @{ visible = '{state.clicks}' })
    (Block 'said' '#FF8000' 620 260 60 60 @{ visible = '{state.heard}' })
    (Block 'door' '#00FFFF' 350 380 120 60 @{ page = 'home' })
    (Block 'room' '#FF00FF' 700 380 200 80 @{ page = 'more' })
    # Lies under the icon and must never get its clicks.
    (Block 'trap' '#800080' $ix ($iy + 60) 130 130)
    (Block 'trapped' '#8000FF' 740 260 60 60 @{ visible = '{state.trapped}' })
  )
  $rules = @(
    @{ when = @(@{ type = 'click'; actor = 'button' }); run = @(@{ do = @{ type = 'add'; name = 'clicks'; by = 1 } }, @{ do = @{ type = 'burst'; actor = 'button'; style = 'stars' } }) }
    @{ when = @(@{ type = 'click'; actor = 'door' }); run = @(@{ do = @{ type = 'page'; page = 'more' } }) }
    @{ when = @(@{ type = 'click'; actor = 'trap' }); run = @(@{ do = @{ type = 'set'; name = 'trapped'; to = 1 } }) }
  )
  $scene = @{ width = $W; height = $H; fill = @{ type = 'solid'; color = '#101010' }; zones = @($ground); actors = $actors; rules = $rules; pages = @('home', 'more'); state = @{ clicks = 0; heard = 0; trapped = 0 }; remember = @('clicks')
    script = 'fn click(who) { if who == "button" { set("heard", 1); say("button", "Hello from the script"); } }' }
  $theme = New-Theme 'blocks' @{ wallpapers = @(Scene $scene) }
  [Win]::Move(990, 60)
  Engine apply $theme | Out-Null; Start-Sleep 3
  $a = Where-Is '01-start' 0x0000FF
  Check "the scene is on screen (walker $(Say $a))" ([bool]$a)
  if (-not $a) { return }
  $far = 0; 1..4 | ForEach-Object { Start-Sleep -Milliseconds 900; $b = Where-Is "02-walk-$_" 0x0000FF -AsIs; if ($b) { $far = [Math]::Max($far, [Math]::Abs($b[0] - $a[0]) + [Math]::Abs($b[1] - $a[1])) } }
  Check "an animal walks ($far pixels)" ($far -gt 25)
  $ball = Where-Is '03-ball' 0xFF0000
  Check "the ball stands where it was put ($(Say $ball))" (Near $ball 800 570 2)
  $hidden = Where-Is '03-lamp' 0xFFFF00
  Check 'something with a false condition is not shown' (-not $hidden)

  # Pick up, hold, drop: it falls to the edge of its zone.
  Glide 700 520 800 570; Start-Sleep -Milliseconds 300; [Win]::Mouse(2)
  Glide 800 570 600 330 10; Start-Sleep -Milliseconds 500
  $held = Where-Is '04-held' 0xFF0000 -AsIs
  Check "it hangs from the pointer ($(Say $held))" (Near $held 600 325 20)
  [Win]::Mouse(4); Start-Sleep 2
  $down = Where-Is '05-dropped' 0xFF0000
  Check "let go, it falls to the ground ($(Say $down))" (Near $down 600 450 4)

  # Throw: it goes on after the hand has let go.
  Glide 640 420 600 450 5; Start-Sleep -Milliseconds 300; [Win]::Mouse(2)
  Glide 600 450 600 380 5; Glide 600 380 670 350 6; [Win]::Mouse(4); Start-Sleep 2
  $thrown = Where-Is '06-thrown' 0xFF0000
  Check "thrown, it flies on ($(Say $thrown))" ($thrown -and $thrown[0] -gt 700 -and $thrown[1] -ge 446)

  # A click sets off a rule and the script.
  Click 350 230
  Shot '07-clicked' -AsIs | Out-Null; Start-Sleep 1
  Check 'a click fires a rule' ([bool](Where-Is '07-lamp' 0xFFFF00))
  Check 'and the script' ([bool](Where-Is '07-said' 0xFF8000))

  # The app in front keeps the keyboard while somebody plays. A program started
  # hidden hides its first window, so that one is shown twice.
  $file = Join-Path $env:WINTHEMR_DATA 'app.ps1'
  'Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.Text = "In front"; $f.StartPosition = "Manual"; $f.SetBounds(560, 20, 300, 140); $f.Add_Shown({ $f.Hide(); $f.Show(); $f.Activate() }); [Windows.Forms.Application]::Run($f)' | Set-Content $file
  $app = Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-File', $file
  for ($i = 0; $i -lt 30 -and -not $app.MainWindowTitle; $i++) { Start-Sleep -Milliseconds 500; $app.Refresh() }
  Glide 600 80 700 100 4; [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep -Milliseconds 500
  $front = [WtDesktop]::GetForegroundWindow()
  Click 350 230; Start-Sleep -Milliseconds 500
  Check "a click on an actor leaves the app in front alone ($front, $($app.MainWindowHandle))" ($front -eq $app.MainWindowHandle -and [WtDesktop]::GetForegroundWindow() -eq $front)
  Shot '07-app' -AsIs | Out-Null
  Stop-Process -Id $app.Id -Force; Start-Sleep -Milliseconds 500

  # The desktop's own things.
  [Win]::Move(990, 60); Start-Sleep 1
  Glide 300 100 $ix $iy 8; Start-Sleep -Milliseconds 400
  [Win]::Mouse(2); [Win]::Mouse(4); [Win]::Mouse(2); [Win]::Mouse(4)
  for ($i = 0; $i -lt 20 -and -not (Test-Path $opened); $i++) { Start-Sleep -Milliseconds 300 }
  Check 'an icon above an actor still opens' (Test-Path $opened)
  Start-Sleep 1
  Check 'and the actor below got no click' (-not (Where-Is '08-icon' 0x8000FF))
  # Below the last icon, beside everything that reacts.
  $by = [Math]::Min($iy + 70, 700)
  [Win]::Move(180, $by); Start-Sleep -Milliseconds 400; [Win]::Mouse(2); Glide 180 $by 4 4 12
  Shot '09-select' -AsIs | Out-Null
  [Win]::Mouse(4); Start-Sleep -Milliseconds 500
  $item = Desktop-Item $icon.Current.Name
  $picked = $item.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Current.IsSelected
  Check 'drag-select selects icons' $picked
  $quiet = Shot '10-before-menu' -AsIs
  Glide 300 200 350 230 5; Start-Sleep -Milliseconds 300; [Win]::Mouse(8); [Win]::Mouse(16)
  # The first menu of a session takes a while on these machines.
  $menu = 0; for ($i = 0; $i -lt 16 -and $menu -lt 30; $i++) { Start-Sleep -Milliseconds 600; $menu = [Pic]::DiffIn($quiet, (Shot '10-menu' -AsIs), 366, 250, 120, 60, 12) }
  Check "a right click on an actor opens the desktop's menu ($([int]$menu)% differs)" ($menu -gt 30)
  [Win]::Keys(0x1B); Start-Sleep 1

  Click 350 350; Start-Sleep 1
  $room = Where-Is '11-page' 0xFF00FF
  Check "a button opens the next page ($(Say $room))" (Near $room 700 340 2)
  Check 'and the first page is gone' (-not (Where-Is '11-page-old' 0x00FFFF))

  # A new start: the ball and the counter are remembered, the rest is not.
  Start-Sleep 6
  $kept = Get-Content (Join-Path $env:WINTHEMR_DATA 'scenes\blocks.json') -Raw -ErrorAction SilentlyContinue
  Write-Host "  remembered: $kept"
  Check 'state and places are written down' ($kept -match '"clicks":2' -and $kept -match '"ball"')
  Check 'quit ends the engine' (Stop-Engine)
  Start-Process $Exe; Start-Sleep 5
  $again = Where-Is '12-again' 0xFF0000
  Check "after a restart the ball is where it was left ($(Say $again))" ($thrown -and (Near $again $thrown[0] $thrown[1] 3))
  Check 'and the lamp is on' ([bool](Where-Is '12-lamp' 0xFFFF00))

  # Explorer starts again.
  Get-Process explorer | Stop-Process -Force; Start-Sleep 4
  if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 4 }
  Clear-Screen; Start-Sleep 4
  Check 'the scene returns after Explorer restarts' ([bool](Where-Is '13-explorer' 0x0000FF))

  # A scene full of nonsense must not stop anything.
  $bad = @{ width = -5; height = 0; background = 'assets/none.png'; zones = @(@{ id = 'z'; points = @(, @(1, 2)) }); actors = @(@{ id = 'a'; count = 100000; look = @{ type = 'sprite'; asset = 'assets/none.png'; columns = 0; rows = 0 }; moves = @(@{ type = 'follow'; target = 'nobody' }) }, @{ id = 'a'; width = 1e30 })
    rules = @(@{ when = @(@{ type = 'signal'; name = 'x' }, @{ type = 'every'; seconds = 0 }); run = @(@{ do = @{ type = 'signal'; name = 'x' } }, @{ do = @{ type = 'page'; page = 'none' } }) }); script = 'fn tick() { loop { } }' }
  $engine = Get-Engine
  Engine apply (New-Theme 'nonsense' @{ wallpapers = @(Scene $bad) }) | Out-Null; Start-Sleep 6
  Check 'a broken scene does not stop the engine' ((Get-Engine).Id -eq $engine.Id)
  $row = Measure-Cost 'nonsense' 8
  Check "nor keep it busy (CPU $($row.cpuOfOneCorePercent)% of one core)" ($row.cpuOfOneCorePercent -lt 30)
  Engine restore | Out-Null
}

function New-Farm([hashtable]$More = @{}) {
  $frames = { param($list, $fps, $repeat = $true) @{ frames = @($list); fps = $fps; repeat = $repeat } }
  $sheep = @{ id = 'sheep'; tags = @('animal'); x = 480; y = 330; width = 88; height = 70; count = 6; zone = 'meadow'
    look = @{ type = 'sprite'; asset = 'assets/sheep.png'; columns = 4; rows = 3; animations = @{ walk = (& $frames (0..3) 6); idle = (& $frames @(4, 4, 4, 5, 4, 6, 10, 10, 10) 1.5); held = (& $frames @(8, 9) 4); land = (& $frames @(5) 3 $false); happy = (& $frames @(7, 4) 4); sleep = (& $frames @(11) 1) } }
    moves = @(@{ type = 'wander'; zone = 'meadow'; speed = 28; rest = 2 }); grab = @{ zone = 'meadow'; gravity = $true }; hover = @{ scale = 1.06; glow = '#FFFFFF'; tooltip = 'Pick me up' } }
  $scene = @{ width = 960; height = 540; background = 'assets/farm.jpg'; pixelated = $false; actors = @($sheep)
    zones = @(@{ id = 'meadow'; points = @(@(200, 210), @(600, 200), @(680, 370), @(480, 420), @(330, 400), @(240, 330)) })
    rules = @(@{ when = @(@{ type = 'click'; actor = 'sheep' }); run = @(@{ do = @{ type = 'say'; actor = 'this'; text = 'Baa!' } }, @{ do = @{ type = 'burst'; actor = 'this'; style = 'hearts' } }) }) } + $More
  $dir = New-Theme 'farm' @{ wallpapers = @(Scene $scene) }
  New-Item -ItemType Directory -Force "$dir\assets" | Out-Null
  Copy-Item crates/engine/tests/scene/* "$dir\assets"
  $dir
}

function Test-Farm {
  $dir = New-Farm
  Engine render-thumb $dir (Join-Path $Out 'farm-thumb.png') 1280 720 | Out-Null
  Check 'a scene has a picture for the gallery' ([Pic]::Colors((Read-Picture (Join-Path $Out 'farm-thumb.png'))) -gt 300)
  Clear-Screen
  Engine apply $dir | Out-Null; Start-Sleep 3
  $a = Shot 'farm-1'; Start-Sleep 4; $b = Shot 'farm-2'
  $moved = [Pic]::Diff($a, $b)
  Check "the flock moves and nothing else does ($([Math]::Round($moved, 1))%)" ($moved -gt 0.3 -and $moved -lt 25)
  # Somewhere on the meadow is a sheep: sweep until one shows its glow.
  $k = [Math]::Max($W / 960, $H / 540); $x0 = ($W - 960 * $k) / 2
  :look foreach ($y in 250, 300, 340, 380) { foreach ($x in 240, 280, 320, 360, 400, 440, 480, 520, 560, 600) {
    [Win]::Move($x0 + $x * $k, $y * $k); Start-Sleep -Milliseconds 120
    if ([Win]::List((Get-Engine).Id) -match 'WinThemr Scene Input') { break look }
  } }
  Start-Sleep -Milliseconds 400; Shot 'farm-hover' -AsIs | Out-Null
  $x = [int]($x0 + $x * $k); $y = [int]($y * $k)
  [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep -Milliseconds 500; Shot 'farm-click' -AsIs | Out-Null
  Start-Sleep 3
  [Win]::Mouse(2); Glide $x $y ($x + 60) ($y - 90) 8; Start-Sleep -Milliseconds 300; Shot 'farm-held' -AsIs | Out-Null
  [Win]::Mouse(4); Start-Sleep -Milliseconds 150; Shot 'farm-falling' -AsIs | Out-Null
  [Win]::Move(990, 60)

  # Everything on top: evening light, snow, parallax, and a glass widget.
  $glass = @{ id = 'glass'; name = 'Glass'; x = 560; y = 120; width = 320; height = 120; layers = @(@{ x = 0; y = 0; width = 320; height = 120; content = @{ type = 'shape'; shape = 'rect'; radius = 24; fill = @{ type = 'glass'; blur = 24; tint = '#FFFFFF30' } } }) }
  $dir = New-Farm @{ parallax = 12; light = @(@{ at = '00:00'; color = '#1A1F6066' }); weather = @{ style = 'snow'; count = 90; size = 4; colors = @('#FFFFFF') } }
  $theme = Get-Content "$dir\theme.json" -Raw | ConvertFrom-Json -AsHashtable; $theme.widgets = @($glass); $theme | ConvertTo-Json -Depth 20 | Set-Content -Encoding utf8NoBOM "$dir\theme.json"
  Engine apply $dir | Out-Null; Start-Sleep 4
  $snow = Shot 'farm-night'
  Check 'light and weather change the picture' ([Pic]::Diff($b, $snow) -gt 60)
  Engine restore | Out-Null
}

function Test-Cost {
  if ($env:GITHUB_STEP_SUMMARY) { "Scenes, software rendering (no graphics card on this runner)`n`n| What | CPU, whole PC | CPU, one core | Private memory | Wakeups/s | Frames/s |`n| --- | --- | --- | --- | --- | --- |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  Clear-Screen
  [Win]::Move(990, 60)
  Engine apply (New-Farm @{ animated = $false }) | Out-Null; Start-Sleep 6
  $row = Measure-Cost 'scene-still' 15
  Check "a still scene costs nothing: CPU $($row.cpuOfPcPercent)%, $($row.framesPerSecond) frames per second" ($row.cpuOfPcPercent -lt 0.5 -and $row.framesPerSecond -lt 1)
  Engine apply (New-Farm) | Out-Null; Start-Sleep 5
  $row = Measure-Cost 'scene-flock' 20
  Check "six sheep: CPU $($row.cpuOfOneCorePercent)% of one core, $($row.framesPerSecond) frames per second" ($row.cpuOfOneCorePercent -lt 40 -and $row.framesPerSecond -gt 5)
  Check "six sheep: memory $($row.privateMb) MB is under 150 MB" ($row.privateMb -lt 150)
  Engine apply (New-Farm @{ weather = @{ style = 'snow'; count = 90; size = 4; colors = @('#FFFFFF') } }) | Out-Null; Start-Sleep 5
  $row = Measure-Cost 'scene-snow' 15
  Check "with snow: CPU $($row.cpuOfOneCorePercent)% of one core respects the software budget" ($row.cpuOfOneCorePercent -lt 45)
  $file = Join-Path $env:WINTHEMR_DATA 'cover.ps1'
  'Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.WindowState = "Maximized"; $f.BackColor = "White"; [Windows.Forms.Application]::Run($f)' | Set-Content $file
  $cover = Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-File', $file
  Start-Sleep 8
  Check 'the test window really covers the desktop' ([Pic]::Share((Shot 'covered' -AsIs), 0xFFFFFF, 10, 60, 1000, 600) -gt 98)
  $row = Measure-Cost 'scene-covered' 12
  Check "covered, it stops: CPU $($row.cpuOfPcPercent)%, $($row.framesPerSecond) frames per second" ($row.cpuOfPcPercent -lt 0.5 -and $row.framesPerSecond -lt 1)
  Stop-Process -Id $cover.Id -Force
  Engine restore | Out-Null
}

try {
  switch ($Part) { 'play' { Test-Play } 'farm' { Test-Farm } 'cost' { Test-Cost } }
} catch { Write-Host "::error::$Part`: $_ $($_.ScriptStackTrace)"; $script:failed++; Shot 'error' -AsIs | Out-Null }
finally {
  if (Get-Engine) { Engine quit | Out-Null }
  $log = Join-Path $env:WINTHEMR_DATA 'logs\engine.log'
  Copy-Item $log $Out -ErrorAction SilentlyContinue
  Get-Content $log -ErrorAction SilentlyContinue | Where-Object { $_ -notmatch 'scene pointer|held back' } | Select-Object -Last 40
}
if ($script:failed) { Write-Host "$($script:failed) failed"; exit 1 }
