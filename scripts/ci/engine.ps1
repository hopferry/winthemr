# Runs the engine on a real desktop and checks what a person would see.
#   themes  every built-in theme as a picture, without touching the desktop
#   desktop apply, widgets, editing, Explorer restart, restore
#   daynight one look with two sides, by a clock of our own
#   video   a film as wallpaper
#   cost    CPU, memory and wakeups
param([ValidateSet('themes', 'desktop', 'daynight', 'video', 'cost')][string]$Part, [string]$Exe = 'winthemr-engine.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP "wt-engine-$Part")).FullName
. $PSScriptRoot/tools.ps1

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
  # Every widget preset on one sheet, in rows. Look at it after changing one.
  $x = $y = 36; $row = 0
  $widgets = foreach ($file in Get-ChildItem content/widgets/*.json) {
    $w = (Get-Content $file -Raw | ConvertFrom-Json -AsHashtable).widget
    if ($x + $w.width + 36 -gt 1920) { $x = 36; $y += $row + 36; $row = 0 }
    $w.anchor = 'topLeft'; $w.x = $x; $w.y = $y; $x += $w.width + 36; $row = [Math]::Max($row, $w.height); $w
  }
  $sheet = New-Theme 'sheet' @{ wallpapers = @(Color '#33506B'); widgets = @($widgets); taskbar = @{ autoHide = $true } }
  $file = Join-Path $Out 'widgets.png'
  Engine render-thumb $sheet $file 1920 ([int]($y + $row + 36)) | Out-Null
  Check "$($widgets.Count) widgets are drawn" ((Test-Path $file) -and [Pic]::Colors((Read-Picture $file)) -gt 100)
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
  Check 'one engine is running' (@(Get-Engines).Count -eq 1)
  Engine run | Out-Null
  Check 'a second start does nothing' (@(Get-Engines).Count -eq 1)

  foreach ($id in 'northern-lights', 'grand-hotel', 'pocket-harbour', 'rooftop-rain', 'linen') {
    Engine apply "builtin:$id" | Out-Null
    Start-Sleep 4
    $shot = Shot "02-$id"
    Check "$id changes the screen ($([int][Pic]::Diff($before, $shot))%)" ([Pic]::Diff($before, $shot) -gt 50)
  }

  Write-Host "  $(@(Get-Process winthemr-engine).Count) engine processes, with its helpers"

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

# Windows' own light mode for apps and for the taskbar.
function Get-Light { $p = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; "$($p.AppsUseLightTheme)$($p.SystemUsesLightTheme)" }
function Set-Clock([string]$Time) { [IO.File]::WriteAllText($env:WINTHEMR_TEST_CLOCK, "2026-06-01T$Time") }
function Get-Share([string]$Name, [int]$Rgb) { [Pic]::Share((Shot $Name), $Rgb, 400, 100, 500, 400) }

function Test-DayNight {
  $env:WINTHEMR_TEST_CLOCK = Join-Path $env:WINTHEMR_DATA 'clock.txt'
  $light = Get-Light
  $two = @{ on = $true; when = 'times'; dayFrom = '07:00'; nightFrom = '20:00'; other = @{ palette = @{ bg = '#102040' } } }
  $theme = New-Theme 'two-sides' @{ palette = @{ bg = '#F0E0A0' }; wallpapers = @(Color '$bg'); dayNight = $two }
  Set-Clock '12:00'; Clear-Screen
  Engine apply $theme | Out-Null; Start-Sleep 3
  Check 'at noon the day side shows' ((Get-Share '01-noon' 0xF0E0A0) -gt 97)
  Check "and Windows is light ($(Get-Light))" ((Get-Light) -eq '11')
  $engine = Get-Engine
  Set-Clock '20:00'; Start-Sleep 6
  Check 'at eight the night side comes by itself' ((Get-Share '02-eight' 0x102040) -gt 97)
  Check "and Windows is dark ($(Get-Light))" ((Get-Light) -eq '00')
  Check 'the saved look keeps both sides' ((Get-Content (Join-Path $env:WINTHEMR_DATA 'state.json') -Raw | ConvertFrom-Json).theme.palette.bg -eq '#F0E0A0')

  # What somebody changes by hand stays until the next change.
  Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' AppsUseLightTheme 1
  Set-Clock '23:30'; Start-Sleep 4
  Check "light mode chosen at night stays ($(Get-Light))" ((Get-Light) -eq '10')
  Set-Clock '07:00'; Start-Sleep 6
  Check 'in the morning the day side is back' ((Get-Share '03-morning' 0xF0E0A0) -gt 97)
  Check "with all of Windows light again ($(Get-Light))" ((Get-Light) -eq '11')

  # Not in the middle of a game.
  $cover = Start-Cover -Full
  Set-Clock '21:00'; Start-Sleep 5
  Check "nothing changes behind a full-screen window ($(Get-Light))" ((Get-Light) -eq '11')
  Stop-Process -Id $cover.Id -Force; Start-Sleep 7
  Check 'it changes as soon as that is closed' ((Get-Share '04-after-game' 0x102040) -gt 97)
  Check 'one engine did all of it' ((Get-Engine).Id -eq $engine.Id)

  # Off while the time came, and a side that is only darker.
  Check 'quit ends the engine' (Stop-Engine)
  Check "and puts light and dark back ($light, now $(Get-Light))" ((Get-Light) -eq $light)
  Set-Clock '12:00'; Start-Process $Exe; Start-Sleep 7
  Check 'started at noon it shows the day' ((Get-Share '05-started' 0xF0E0A0) -gt 97)
  $two.other = @{ dim = 0.5 }
  Set-Clock '22:00'
  Engine apply (New-Theme 'darker' @{ palette = @{ bg = '#F0E0A0' }; wallpapers = @(Color '$bg'); dayNight = $two }) | Out-Null; Start-Sleep 4
  Check 'the same wallpaper is half as bright at night' ((Get-Share '06-darker' 0x787050) -gt 97)
  Check 'nothing went wrong on the way' (-not (Select-String -Path (Join-Path $env:WINTHEMR_DATA 'logs\engine.log') -Pattern 'crash|wallpaper: 0x' -Quiet))
  Write-Host "  the sun here: $(Engine sun)"

  Engine restore | Out-Null; Start-Sleep 3
  Check "back to normal, light and dark too ($light, now $(Get-Light))" ((Get-Light) -eq $light)
  Set-Clock '12:00'; Start-Sleep 4
  Check 'and the clock changes nothing any more' ((Get-Light) -eq $light)
  $env:WINTHEMR_TEST_CLOCK = $null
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

# A part of the desktop without icons, widgets, notices or the build number.
$Bare = 640, 20, 360, 200
function Assert-Wallpaper([string]$Name, $Before, $Now) {
  $change = [Pic]::DiffIn($Before, $Now, $Bare[0], $Bare[1], $Bare[2], $Bare[3], 12)
  Check "$Name`: our wallpaper is on screen ($([int]$change)% differs from the stock one)" ($change -gt 95)
}

function Test-Cost {
  if ($env:GITHUB_STEP_SUMMARY) { "Software rendering (no graphics card on this runner)`n`n| What | CPU, whole PC | CPU, one core | Private memory | Wakeups/s | Frames/s |`n| --- | --- | --- | --- | --- | --- |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  $places = [ordered]@{ 'station-clock' = 110, 10; 'boiler-gauge' = 110, 300; 'almanac' = 380, 240; 'shelf' = 400, 500; 'quiet-status' = 110, 650 }
  $widgets = foreach ($id in $places.Keys) {
    $w = (Get-Content "content/widgets/$id.json" -Raw | ConvertFrom-Json -AsHashtable).widget
    $w.id = $id; $w.anchor = 'topLeft'; $w.x, $w.y = $places[$id]; $w
  }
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
  $cover = Start-Cover
  $row = Measure-Cost 'covered' 20
  Check "covered: CPU $($row.cpuOfPcPercent)% is under 0.5%" ($row.cpuOfPcPercent -lt 0.5)
  Stop-Process -Id $cover.Id -Force
  Engine restore | Out-Null
}

try {
  switch ($Part) { 'themes' { Test-Themes } 'desktop' { Test-Desktop } 'daynight' { Test-DayNight } 'video' { Test-Video } 'cost' { Test-Cost } }
} catch { Write-Host "::error::$Part`: $_ $($_.ScriptStackTrace)"; $script:failed++; Shot 'error' | Out-Null }
finally {
  if (Get-Engine) { Engine quit | Out-Null }
  Get-Content (Join-Path $env:WINTHEMR_DATA 'logs\engine.log') -ErrorAction SilentlyContinue | Select-Object -Last 60
}
if ($script:failed) { Write-Host "$($script:failed) failed"; exit 1 }
