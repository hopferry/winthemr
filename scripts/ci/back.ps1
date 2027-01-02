# Whatever a look does to Windows has to go away again, and Windows has to work
# afterwards. Uses the finished setup exe on a real desktop, one part at a time:
#   recoloured, brandnew  Start opens again after each kind of look
#   stuck      a frozen engine never takes Start with it, and the repair button works
#   update     from the first version to this one, and the update button
#   whole      a look is all there or not at all, however the engine ends
#   signin     the look is there as soon as the desktop is
#   icons    "Windows' own" icons are exactly the ones from before
#   floating what can be seen around a floating taskbar is the desktop
param([Parameter(Mandatory)][string]$Setup, [ValidateSet('recoloured', 'brandnew', 'stuck', 'icons', 'floating', 'update', 'whole', 'signin')][string]$Part = 'recoloured', [string]$Out = 'back-out', [string]$Old = 'old.exe')
$ErrorActionPreference = 'Stop'
$Setup = (Resolve-Path $Setup).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$dir = "$env:LOCALAPPDATA\Programs\WinThemr"; $Exe = "$dir\winthemr-engine.exe"
$env:WINTHEMR_DATA = "$env:LOCALAPPDATA\WinThemr"
. $PSScriptRoot/tools.ps1
Add-Type -AssemblyName System.Windows.Forms, UIAutomationClient, UIAutomationTypes
$size = [Windows.Forms.SystemInformation]::PrimaryMonitorSize
$glass = @{ type = 'glass'; blur = 20; tint = '#1E2A2ECC' }; $flat = @{ type = 'solid'; color = '#C2410CFF' }
$pack = @{ builtin = 'builtin:iconpack/linen' }
# Themes have a list of wallpapers. The comma keeps PowerShell from unpacking it.
$paint = , @{ source = @{ type = 'color'; color = '#2FA36B' } }
$alive = , @{ source = @{ type = 'shader'; asset = 'builtin:shader/aurora' } }
$hook = "$dir\winthemr-hook.exe"

Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Bar {
  [DllImport("user32", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr p);
  [DllImport("kernel32")] static extern IntPtr OpenThread(uint a, bool i, uint t);
  [DllImport("kernel32")] static extern uint SuspendThread(IntPtr t);
  [StructLayout(LayoutKind.Sequential)] struct P { public int X, Y; }
  [DllImport("user32")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32")] static extern bool GetCursorPos(out P p);
  [DllImport("user32")] static extern IntPtr WindowFromPoint(P p);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32", EntryPoint = "GetWindowThreadProcessId")] static extern uint Owner(IntPtr h, out uint p);
  static string Name(IntPtr h) { var c = new System.Text.StringBuilder(99); GetClassName(h, c, 99); uint p; Owner(h, out p); return c + " of process " + p; }
  public static string Now() { P p; GetCursorPos(out p); return "in front " + Name(GetForegroundWindow()) + ", pointer at " + p.X + "," + p.Y + " on " + Name(WindowFromPoint(p)); }
  // Stops the engine's window thread for good, as a deadlock would.
  public static bool Freeze() { var t = OpenThread(2, false, GetWindowThreadProcessId(FindWindowW("WinThemrHost", null), IntPtr.Zero)); return t != IntPtr.Zero && SuspendThread(t) != uint.MaxValue; }
}
'@
function Get-StartButton {
  $bar = [Windows.Automation.AutomationElement]::FromHandle([Bar]::FindWindowW('Shell_TrayWnd', $null))
  $is = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty, 'StartButton')
  $bar.FindFirst('Descendants', $is).Current.BoundingRectangle
}
function Get-StartPid { "$((Get-Process StartMenuExperienceHost -ErrorAction SilentlyContinue).Id)" }
function Wait-Start([bool]$Open, [int]$Ms = 5000) {
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while ($clock.ElapsedMilliseconds -lt $Ms) { if ([WtDesktop]::StartOpen() -eq $Open) { return [int]$clock.ElapsedMilliseconds }; Start-Sleep -Milliseconds 50 }
  -1
}
# One press and one click, without second tries: that is all a person does.
function Test-Start([string]$When) {
  Write-Host "$When (Start is process $(Get-StartPid))"
  foreach ($how in 'key', 'click') {
    if ([WtDesktop]::StartOpen()) { [Win]::Keys(0x1B); [void](Wait-Start $false 2000); Start-Sleep -Milliseconds 400 }
    Check "$When`: Start is closed before the $how" (-not [WtDesktop]::StartOpen())
    if ($how -eq 'key') { [Win]::Move(300, 300); [Win]::Keys(0x5B) }
    else { $r = Get-StartButton; [Win]::Move([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2)); Start-Sleep -Milliseconds 200; [Win]::Mouse(2); [Win]::Mouse(4) }
    $ms = Wait-Start $true
    $name = "$($When -replace '\W+', '-')-$how"
    if ($ms -ge 0) { Start-Sleep -Milliseconds 900 }
    else { Write-Host "  missed: $([Bar]::Now()), the button was at $r and is at $(Get-StartButton), started lately: $((Get-Process | Where-Object { $_.StartTime -gt (Get-Date).AddSeconds(-20) } | ForEach-Object { "$($_.Name) $($_.Id)" }) -join ', ')" }
    if ($ms -lt 0 -or $how -eq 'key') { Save-Screenshot "$Out\$name.png" }
    Check "$When`: Start opens by $how ($ms ms)" ($ms -ge 0)
    [Win]::Keys(0x1B); [void](Wait-Start $false 2000); Start-Sleep -Milliseconds 500
  }
  [Win]::Move(300, 300)
}
$bar = @{ styled = $true; mode = 'floating'; margin = 10; radius = 16; background = $glass; text = '#F2EFE6FF' }
$looks = @{
  recoloured = @{ mode = 'styled'; background = $flat; radius = 20; text = '#FFFFFFFF' }
  brandnew = @{ mode = 'replacement'; background = $flat; radius = 20 }
}
function New-Look([string]$Name, [bool]$Dark, [hashtable]$More = @{}) { New-Theme $Name (@{ wallpapers = $alive; taskbar = $bar; windows = @{ darkSystem = $Dark; darkApps = $Dark }; icons = @{ pack = $pack } } + $More) }
# What the hook says it still holds on to.
function Test-Free([string]$When) {
  $now = & $hook status | ConvertFrom-Json
  Check "$When`: nothing of ours is left in Explorer or Start" (-not $now.explorer.attached -and -not $now.start.attached)
}
# A new Windows 11 installs apps of its own in the first minutes. Start and the
# taskbar can miss a click meanwhile, whether we are there or not.
function Wait-Settled {
  $clock = [Diagnostics.Stopwatch]::StartNew(); $same = 0; $last = ''
  while ($clock.Elapsed.TotalSeconds -lt 300) {
    $age = ((Get-Date) - (Get-Process explorer | Sort-Object StartTime | Select-Object -First 1).StartTime).TotalSeconds
    $now = "$(@(Get-StartApps).Count) apps, Start at $((Get-StartButton).X)"
    if ($now -eq $last) { $same++ } else { Write-Host "  Windows has $now"; $same = 0; $last = $now }
    if ($same -ge 10 -and $age -ge 240) { break }
    Start-Sleep 3
  }
  Write-Host "  Windows is settled after $([int]$clock.Elapsed.TotalSeconds) s"
}
function Test-Looks([string]$Name) {
  Wait-Settled
  # Windows' own first Start after a boot can take seconds. Nothing of ours runs yet.
  # It can even hold the focus without being visible, so go on until it reacts twice in a row.
  $good = 0
  for ($i = 1; $i -le 15 -and $good -lt 2; $i++) {
    [Win]::Keys(0x5B); $opened = Wait-Start $true 3000; Start-Sleep 2
    [Win]::Keys(0x1B); $closed = Wait-Start $false 2000; Start-Sleep 1
    $good = if ($opened -ge 0 -and $closed -ge 0) { $good + 1 } else { 0 }
  }
  Check "Windows' own Start is ready (after $($i - 1) rounds)" ($good -ge 2)
  Test-Start 'before'
  $normal = New-Theme 'normal' @{ wallpapers = $paint }
  foreach ($dark in $true, $false) {
    $mode = if ($dark) { 'dark' } else { 'light' }
    $theme = New-Look "$Name-$mode" $dark @{ start = $looks[$Name] }
    Engine apply $theme | Out-Null; Start-Sleep 2; [Win]::Keys(0x5B); Start-Sleep -Milliseconds 1500; Save-Screenshot "$Out\$Name-$mode-on.png"; [Win]::Keys(0x1B); Start-Sleep 1
    # Start set to Normal, the rest of the look stays.
    Engine apply (New-Look "$Name-$mode-back" $dark) | Out-Null; Test-Start "$Name $mode, then Start normal"
    Engine apply $theme | Out-Null; Start-Sleep 2; Engine restore | Out-Null; Test-Start "$Name $mode, then back to normal"
    # Still open while it changes.
    Engine apply $theme | Out-Null; Start-Sleep 2; [Win]::Keys(0x5B); Start-Sleep 1; Engine restore | Out-Null; Test-Start "$Name $mode, back while open"
  }
  # Left alone for long enough that Windows puts Start to sleep.
  Engine apply $theme | Out-Null; Start-Sleep 25; Engine restore | Out-Null; Start-Sleep 12; Test-Start "$Name, back after a rest"
  # The studio shows every change at once, and "back to normal" can come in the middle.
  $ids = 'dark', 'light' | ForEach-Object { "$env:WINTHEMR_DATA\themes\$Name-$_" }
  1..10 | ForEach-Object { Engine preview $ids[$_ % 2] | Out-Null; Engine preview $normal | Out-Null }
  Engine preview $ids[0] | Out-Null; Engine restore | Out-Null; Start-Sleep 4
  Test-Free "$Name, back in the middle of quick changes"; Test-Start "$Name, back in the middle of quick changes"
  # An engine that is gone cannot tidy up, so the next one has to.
  Engine apply $ids[0] | Out-Null; Start-Sleep 2; Get-Process winthemr-engine | Stop-Process -Force; Start-Sleep 1
  Engine apply $normal | Out-Null; Start-Sleep 2
  Test-Free "$Name, engine killed, then a plain theme"; Test-Start "$Name, engine killed, then a plain theme"
  Engine restore | Out-Null
}
function Test-Part-Recoloured { Test-Looks 'recoloured' }
function Test-Part-Brandnew { Test-Looks 'brandnew' }
function Test-Part-Stuck {
  $theme = New-Look 'stuck' $true @{ start = $looks.brandnew }
  Engine apply $theme | Out-Null; Start-Sleep 5
  $old = (Get-Engine).Id
  Check 'the engine can be frozen' ([Bar]::Freeze())
  [Win]::Move(300, 300); [Win]::Keys(0x5B); Start-Sleep 2; [Win]::Keys(0x5B)
  $ms = Wait-Start $true; Save-Screenshot "$Out\stuck.png"
  Check "engine stuck: Windows' own Start opens instead ($ms ms)" ($ms -ge 0)
  [Win]::Keys(0x1B); [void](Wait-Start $false 2000)
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while ($clock.Elapsed.TotalSeconds -lt 60 -and ((Get-Process -Id $old -ErrorAction SilentlyContinue) -or -not (Get-Engine))) { Start-Sleep -Milliseconds 500 }
  Start-Sleep 5; $new = (Get-Engine).Id
  Check "a stuck engine is replaced (after $([int]$clock.Elapsed.TotalSeconds) s)" ($new -and $new -ne $old)
  Engine restore | Out-Null; Test-Start 'after a stuck engine'
  # The button in the studio and the tray, with a healthy and with a stuck engine.
  foreach ($stuck in $false, $true) {
    $what = if ($stuck) { 'repair with a stuck engine' } else { 'repair' }
    Engine apply $theme | Out-Null; Start-Sleep 4
    $old = (Get-Engine).Id; $shell = (Get-Process explorer).Id; if ($stuck) { [void][Bar]::Freeze() }
    $clock.Restart(); $p = Start-Process $Exe 'repair' -PassThru
    Check "$what`: ends by itself" ($p.WaitForExit(60000))
    Check "$what`: Explorer is fresh (after $([int]$clock.Elapsed.TotalSeconds) s)" ([bool](Get-Process explorer -ErrorAction SilentlyContinue | Where-Object Id -notin $shell))
    Start-Sleep 6; Clear-Desktop; $now = (Get-Engine).Id
    Check "$what`: the engine is $(if ($stuck) { 'a new' } else { 'the same' }) one" ($now -and ($now -ne $old) -eq $stuck)
    Save-Screenshot "$Out\$($what -replace ' ', '-').png"
    Engine restore | Out-Null; Start-Sleep 2; Test-Start "after $what"
  }
}
# From the version people have to this one, then the update button itself.
function Test-Part-Update {
  $theme = New-Look 'mine' $true @{ start = $looks.recoloured }
  Engine apply $theme | Out-Null; Start-Sleep 3
  $arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
  $feed = (New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\feed").FullName; $name = "WinThemr-Setup-$arch.exe"
  Copy-Item $script:New "$feed\$name"
  $about = @{ name = $name; size = (Get-Item $script:New).Length; browser_download_url = $name; digest = "sha256:$((Get-FileHash $script:New).Hash.ToLower())" }
  ConvertTo-Json -Depth 5 -InputObject @(@{ tag_name = 'v99.0.0'; assets = @($about) }) | Set-Content -Encoding utf8NoBOM "$feed\releases.json"
  $p = Start-Process $script:New '--silent' -PassThru; [void]$p.WaitForExit(120000)
  Check "the old version is updated by the setup exe ($($p.ExitCode))" ($p.ExitCode -eq 0)
  Start-Sleep 5
  Check 'the look is still on' ([bool](Get-Engine) -and (Get-Content "$env:WINTHEMR_DATA\state.json" -Raw) -match '"mine"')
  $studio = Start-Process "$dir\WinThemr.exe" "--test-port 9222 --test-updates `"$feed`"" -PassThru
  $page = "$PSScriptRoot/../../apps/setup/tests/page.mjs"
  node $page click 'Skip'; Start-Sleep 2; Save-Screenshot "$Out\update-offered.png"
  node $page click 'Update'; Check 'the update button is there' ($LASTEXITCODE -eq 0)
  Start-Sleep 1; Save-Screenshot "$Out\update-fetching.png"
  Check 'the old window closes' ($studio.WaitForExit(90000))
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while ($clock.Elapsed.TotalSeconds -lt 90 -and -not (Get-Process WinThemr -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -eq 'WinThemr')) { Start-Sleep -Milliseconds 500 }
  $now = Get-Process WinThemr -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -eq 'WinThemr'
  Check "the studio opens again by itself (after $([int]$clock.Elapsed.TotalSeconds) s)" ([bool]$now)
  Start-Sleep 4; Save-Screenshot "$Out\update-done.png"
  Get-Content "$env:WINTHEMR_DATA\logs\update.log" -ErrorAction SilentlyContinue | Write-Host
  Check 'the engine runs with the look' ([bool](Get-Engine))
  for ($i = 0; $i -lt 30 -and (Test-Path "$env:WINTHEMR_DATA\updates"); $i++) { Start-Sleep 1 }
  Check "the download is gone (after $i s)" (-not (Test-Path "$env:WINTHEMR_DATA\updates"))
  Get-Process WinThemr -ErrorAction SilentlyContinue | Stop-Process -Force
  Engine restore | Out-Null; Test-Free 'after updates'; Test-Start 'after updates'
}
$current = 'HKCU:\Software\Microsoft\Windows\CurrentVersion'
# Settings that outlive the engine.
function Get-Settings {
  (@(@("$current\Themes\Personalize", 'AppsUseLightTheme'), @("$current\Themes\Personalize", 'SystemUsesLightTheme'), @('HKCU:\Control Panel\Cursors', 'Arrow'),
    @('HKCU:\Control Panel\Cursors', 'Hand'), @('HKCU:\Software\Microsoft\Windows\DWM', 'AccentColor')) | ForEach-Object { "$((Get-ItemProperty $_[0] -ErrorAction SilentlyContinue).($_[1]))" }) -join ' | '
}
function Wait-For([scriptblock]$What, [int]$Seconds = 40) { $c = [Diagnostics.Stopwatch]::StartNew(); while ($c.Elapsed.TotalSeconds -lt $Seconds) { if (& $What) { return $true }; Start-Sleep -Milliseconds 400 }; $false }
function Get-Once { (Get-ItemProperty "$current\RunOnce" -ErrorAction SilentlyContinue).WinThemr }
function Test-Whole([string]$When, [bool]$On) {
  $right = Wait-For { [bool](Get-Engine) -eq $On -and ((Get-Settings) -eq $script:lookOn) -eq $On -and ((Get-Settings) -eq $script:lookOff) -ne $On }
  Check "$When`: the look is $(if ($On) { 'all there' } else { 'all gone' }) (engine $([bool](Get-Engine)), $(Get-Settings))" $right
  if (-not $right) { Save-Screenshot "$Out\whole-$($When -replace '\W+', '-').png" }
  Check "$When`: the next sign-in is $(if ($On) { '' } else { 'not ' })looked after" (Wait-For { [bool](Get-Once) -eq $On } 10)
}
function Set-Boot([string]$To) {
  # A fresh PC may not have these keys yet.
  foreach ($key in "$current\Run", "$current\Explorer\StartupApproved\Run") { if (-not (Test-Path $key)) { New-Item -Force $key | Out-Null } }
  Remove-ItemProperty "$current\Run" WinThemr -ErrorAction SilentlyContinue; Remove-ItemProperty "$current\Explorer\StartupApproved\Run" WinThemr -ErrorAction SilentlyContinue
  if ($To -ne 'off') { Set-ItemProperty "$current\Run" WinThemr "`"$Exe`"" }
  if ($To -eq 'refused') { Set-ItemProperty "$current\Explorer\StartupApproved\Run" WinThemr ([byte[]](3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)) -Type Binary }
}
# Everything of ours ends at once, as with a power cut.
# This test does that so often that it would count as crashing.
function Stop-All { Get-Process winthemr-engine -ErrorAction SilentlyContinue | Stop-Process -Force; [void](Wait-For { -not (Get-Process winthemr-engine -ErrorAction SilentlyContinue) } 5); Edit-State { param($s) $s.badStarts = @() } }
# Windows takes the entry out of RunOnce and then runs it.
function Enter-Windows {
  $once = Get-Once; Check 'the sign-in entry points to the installed engine' ($once -eq "`"$Exe`" signed-in")
  Remove-ItemProperty "$current\RunOnce" WinThemr -ErrorAction SilentlyContinue
  $p = Start-Process $Exe 'signed-in' -PassThru; Check 'the check at sign-in ends by itself' ($p.WaitForExit(60000))
}
function Edit-State([scriptblock]$How) { $file = "$env:WINTHEMR_DATA\state.json"; $s = Get-Content $file -Raw | ConvertFrom-Json -AsHashtable; & $How $s; $s | ConvertTo-Json -Depth 60 | Set-Content -Encoding utf8NoBOM $file }
function Test-Part-Whole {
  Add-Type 'using System; using System.Runtime.InteropServices; public static class End { [DllImport("kernel32")] public static extern bool TerminateProcess(IntPtr p, uint code); }'
  $look = 'builtin:grand-hotel'
  $script:lookOff = Get-Settings
  Engine apply $look | Out-Null; Start-Sleep 4; $script:lookOn = Get-Settings
  Check "the look changes settings ($lookOff -> $lookOn)" ($lookOn -ne $lookOff)
  Test-Whole 'applied' $true
  Enter-Windows; Test-Whole 'the sign-in list was used while the engine runs' $true

  Set-Boot 'off'; Stop-All; Enter-Windows; Test-Whole 'signed in without automatic start' $false
  & $hook detach | Out-Null
  Check 'the look is remembered' ((Get-Content "$env:WINTHEMR_DATA\state.json" -Raw | ConvertFrom-Json).resting.theme.meta.id -eq 'grand-hotel')
  Set-Boot 'on'; Start-Process $Exe; Test-Whole 'automatic start switched on later' $true
  Stop-All; Enter-Windows; Test-Whole 'signed in with automatic start' $true
  Set-Boot 'refused'; Stop-All; Enter-Windows; Test-Whole 'signed in, switched off in Task Manager' $false
  & $hook detach | Out-Null; Set-Boot 'off'

  Engine apply $look | Out-Null; Engine quit | Out-Null; Test-Whole 'quit' $false; Test-Free 'quit'
  Start-Process $Exe; Test-Whole 'started again after quitting' $true
  (Get-Engine).Kill(); Start-Sleep 9; Test-Whole 'engine ended by somebody' $false; Test-Free 'engine ended by somebody'
  Engine apply $look | Out-Null; $old = Get-Engine; [void][End]::TerminateProcess($old.Handle, 3221225477)
  [void](Wait-For { -not (Get-Process -Id $old.Id -ErrorAction SilentlyContinue) } 5); Start-Sleep 9; Test-Whole 'engine crashed' $true
  # The same, and the sign-in list is used before the engine is back. Quitting first, so it is not the third crash in a row.
  Engine quit | Out-Null; [void](Wait-For { -not (Get-Engine) }); Engine apply $look | Out-Null
  $old = Get-Engine; [void][End]::TerminateProcess($old.Handle, 3221225477); [void](Wait-For { -not (Get-Process -Id $old.Id -ErrorAction SilentlyContinue) } 5)
  Enter-Windows; Start-Sleep 9; Test-Whole 'engine crashed, look put away meanwhile' $true

  # The power goes in the middle of applying, and in the middle of putting back.
  Engine quit | Out-Null; Test-Whole 'quit once more' $false
  Edit-State { param($s) $s.theme = $s.resting.theme; $s.root = $s.resting.root; $s.resting = $null; $s.unfinished = $true }
  Start-Process $Exe 'run'; Test-Whole 'cut off while applying' $true
  Stop-All; Edit-State { param($s) $s.theme = $null }
  Start-Process $Exe 'run'; [void](Wait-For { (Get-Settings) -eq $lookOff })
  Check "cut off while putting back: the settings are back ($(Get-Settings))" ((Get-Settings) -eq $lookOff)

  # Three crashes in a row.
  Engine apply $look | Out-Null; Stop-All; $now = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
  Edit-State { param($s) $s.badStarts = @($now, $now, $now) }
  Start-Process $Exe 'run'; [void](Wait-For { (Get-Settings) -eq $lookOff })
  Check "stopped several times: the settings are back ($(Get-Settings))" ((Get-Settings) -eq $lookOff)

  # A studio that goes away in the middle of trying something out.
  $green = New-Theme 'plain' @{ wallpapers = $paint }; Engine apply $green | Out-Null; Start-Sleep 3
  $theme = Get-Content (Join-Path (New-Theme 'tried' @{ wallpapers = , @{ source = @{ type = 'color'; color = '#C2410C' } } }) 'theme.json') -Raw | ConvertFrom-Json -AsHashtable
  $pipe = [IO.Pipes.NamedPipeClientStream]::new('.', "winthemr-$([Security.Principal.WindowsIdentity]::GetCurrent().User.Value)", 'InOut'); $pipe.Connect(5000)
  $line = [Text.Encoding]::UTF8.GetBytes((@{ cmd = 'preview'; theme = $theme; root = ''; whileConnected = $true } | ConvertTo-Json -Depth 30 -Compress) + "`n")
  $pipe.Write($line, 0, $line.Length); $pipe.Flush(); Start-Sleep 3
  Check 'a preview shows' ([Pic]::Share((Shot 'whole-preview'), 0xC2410C, 400, 100, 400, 300) -gt 90)
  $pipe.Dispose(); Start-Sleep 3
  Check 'and ends with the studio' ([Pic]::Share((Shot 'whole-preview-gone'), 0x2FA36B, 400, 100, 400, 300) -gt 90)
  Engine restore | Out-Null; Test-Free 'at the end'
  Check 'nothing is left for the next sign-in' (-not (Get-Once))
}
function Get-SignInTask { Get-ScheduledTask "WinThemr $([Security.Principal.WindowsIdentity]::GetCurrent().User.Value)" -ErrorAction SilentlyContinue }
function Test-Task([string]$When, [bool]$There) { Check "$When`: the task for signing in is $(if ($There) { 'there' } else { 'gone' })" (Wait-For { [bool](Get-SignInTask) -eq $There } 15) }
# The task has to respect both ways of saying no. Anything else that starts an engine is named.
function Test-No([string]$When, [switch]$Look) {
  foreach ($no in 'refused', 'off') {
    Set-Boot $no; Stop-All; Start-ScheduledTask -InputObject (Get-SignInTask); Start-Sleep 5
    $who = Get-CimInstance Win32_Process -Filter "Name = 'winthemr-engine.exe'" | ForEach-Object { $by = Get-CimInstance Win32_Process -Filter "ProcessId = $($_.ParentProcessId)"; "$($_.CommandLine) by $($_.ParentProcessId) $($by.Name) $($by.CommandLine)" }
    if ($who) { Write-Host "  $When, $no`: $($who -join '; '), explorer is $((Get-Process explorer).Id -join ' ')" }
    if (-not $Look) { Check "$When, start with Windows is $no`: the task starts nothing" (-not (Get-Engine)) }
  }
  Set-Boot 'on'; Start-Process $Exe; [void](Wait-For { [bool](Get-Engine) })
}
# Nobody can sign in again on a runner. What counts can be played, though: our
# task runs while there is no Explorer yet, and nothing under Run has its turn.
function Test-Part-Signin {
  Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Boot {
  [DllImport("kernel32")] static extern bool TerminateProcess(IntPtr p, uint code);
  [DllImport("user32")] public static extern IntPtr GetShellWindow();
  [DllImport("user32")] static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32")] static extern int ReleaseDC(IntPtr h, IntPtr dc);
  [DllImport("gdi32")] static extern uint GetPixel(IntPtr dc, int x, int y);
  // With 0, Windows does not start it again.
  public static void End(IntPtr process) { TerminateProcess(process, 0); }
  // Whether the screen has this colour (0xBBGGRR) in four places.
  public static bool Shows(uint color) {
    var dc = GetDC(IntPtr.Zero); bool all = true;
    foreach (var x in new[] { 420, 560, 700, 840 }) { uint c = GetPixel(dc, x, 320); for (int s = 0; s < 24; s += 8) if (Math.Abs((int)(c >> s & 255) - (int)(color >> s & 255)) > 6) all = false; }
    ReleaseDC(IntPtr.Zero, dc); return all;
  }
}
'@
  $green = 0x6BA32F
  $look = New-Theme 'morning' @{ wallpapers = $paint; taskbar = @{ styled = $true; mode = 'full'; background = $flat; text = '#FFFFFFFF' }; windows = @{ darkSystem = $true; darkApps = $true }; icons = @{ pack = $pack } }
  Engine apply $look | Out-Null; Test-Task 'applied' $true; Set-Boot 'on'
  $does = (Get-SignInTask).Actions[0]
  Check "the task starts the installed engine ($($does.Execute) $($does.Arguments))" ($does.Execute -eq $Exe -and $does.Arguments -eq 'signing-in')
  Check 'the taskbar has its style' (Wait-For { (& $hook status | ConvertFrom-Json).explorer.attached } 30)

  Test-No 'before'
  # Keeps Windows from starting Explorer again before its time.
  Set-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon' AutoRestartShell 0 -Type DWord
  $block = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\explorer.exe'
  if (-not (Test-Path $block)) { New-Item -Force $block | Out-Null }
  # Signing in and out quickly, several times. The second time Explorer takes
  # longer than the hook waits for a taskbar.
  foreach ($late in 3, 14, 1) {
    Hide-Others
    # What Windows tells every program when somebody signs out: WM_ENDSESSION.
    [void][Win]::PostMessage([Bar]::FindWindowW('WinThemrHost', 'WinThemr'), 0x16, 1, 0)
    Check "$late s: the engine ends when somebody signs out" (Wait-For { -not (Get-Process winthemr-engine -ErrorAction SilentlyContinue) } 20)
    Set-ItemProperty $block Debugger "$env:SystemRoot\System32\systray.exe"
    Get-Process explorer -ErrorAction SilentlyContinue | ForEach-Object { [Boot]::End($_.Handle) }; Start-Sleep 2
    Check "$late s: there is no desktop" (-not (Get-Process explorer -ErrorAction SilentlyContinue))
    Start-ScheduledTask -InputObject (Get-SignInTask)
    Check "$late s: the engine starts without a desktop" (Wait-For { [bool](Get-Engine) } 10)
    Start-Sleep $late; $engine = (Get-Engine).Id
    Check "$late s: there is still no desktop" ([Boot]::GetShellWindow() -eq [IntPtr]::Zero)
    Remove-ItemProperty $block Debugger
    $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Process explorer; $desk = $wall = -1
    while ($clock.Elapsed.TotalSeconds -lt 40 -and $wall -lt 0) {
      if ($desk -lt 0 -and [Boot]::GetShellWindow() -ne [IntPtr]::Zero) { $desk = $clock.ElapsedMilliseconds }
      if ([Boot]::Shows($green)) { $wall = $clock.ElapsedMilliseconds } else { Start-Sleep -Milliseconds 30 }
    }
    Save-Screenshot "$Out\signin-$late-first.png"
    Check "$late s: the wallpaper comes with the desktop (desktop after $desk ms, ours after $wall ms)" ($wall -ge 0 -and $wall - $desk -lt 2500)
    $styled = Wait-For { (& $hook status | ConvertFrom-Json).explorer.attached } 40
    Check "$late s: the taskbar gets its style (after $([int]$clock.Elapsed.TotalSeconds) s)" $styled
    Start-Sleep 3; Clear-Desktop; Save-Screenshot "$Out\signin-$late-done.png"
    Check "$late s: it is still the same engine, and its wallpaper is still there" ((Get-Engine).Id -eq $engine -and [Boot]::Shows($green))
  }
  Write-Host "  the hook says: $(& $hook status)"
  $log = Get-Content "$env:WINTHEMR_DATA\logs\engine.log" -Raw; Write-Host $log
  Check 'the engine says that it was early' ($log -match "started before Windows' desktop")

  # Later Windows gets to its own lists, where we are as well.
  $once = (Get-Engine).Id; Start-Process $Exe -Wait; Enter-Windows; Check 'Windows'' own start changes nothing' ((Get-Engine).Id -eq $once)
  # A new Explorer gets to `signed-in` only now, and that one puts the look away as it should.
  Test-No 'right after signing in' -Look; [void](Wait-For { ((Get-Date) - (Get-Process explorer | Sort-Object StartTime | Select-Object -First 1).StartTime).TotalSeconds -gt 75 } 80)
  Test-No 'later'
  Engine quit | Out-Null; [void](Wait-For { -not (Get-Engine) }); Test-Task 'quit, so the look rests' $true
  Start-ScheduledTask -InputObject (Get-SignInTask); Check 'a resting look comes back' (Wait-For { [Boot]::Shows($green) } 20)
  Engine restore | Out-Null; Test-Task 'back to normal' $false

  # People do not have the rights this test has.
  Engine apply $look | Out-Null; Test-Task 'applied again' $true; Stop-All; Unregister-ScheduledTask -InputObject (Get-SignInTask) -Confirm:$false
  runas /trustlevel:0x20000 "$Exe"; Test-Task 'an engine without administrator rights' $true
  $gone = (Get-ItemProperty "$current\Uninstall\WinThemr").QuietUninstallString
  $file, $rest = [regex]::Match($gone, '^"(.+?)" (.+)$').Groups[1, 2].Value
  $p = Start-Process $file $rest -PassThru; Check 'uninstalling ends' ($p.WaitForExit(90000)); Test-Task 'uninstalled' $false
}
function Get-Apps {
  $found = [ordered]@{}
  $bar = [Windows.Automation.AutomationElement]::FromHandle([Bar]::FindWindowW('Shell_TrayWnd', $null))
  foreach ($e in $bar.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition)) { if ($e.Current.AutomationId -like 'Appid: *') { $found[$e.Current.AutomationId.Substring(7)] = $e.Current.BoundingRectangle } }
  $found
}
# A small piece of a screenshot: the middle of an icon.
function Get-Cell($Shot, $Rect) {
  $cell = [Shot]::new(); $cell.W = 20; $cell.H = 20; $cell.P = [int[]]::new(400)
  $x = [int]($Rect.X + $Rect.Width / 2 - 10); $y = [int]($Rect.Y + $Rect.Height / 2 - 10)
  for ($i = 0; $i -lt 20; $i++) { [Array]::Copy($Shot.P, ($y + $i) * $Shot.W + $x, $cell.P, $i * 20, 20) }
  $cell
}
function Test-Part-Icons {
  # Things people have on a desktop of their own.
  $desk = [Environment]::GetFolderPath('Desktop'); $shell = New-Object -ComObject WScript.Shell
  foreach ($l in @('Notes', 'notepad.exe'), @('Paint', 'mspaint.exe'), @('Edge', "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"), @('Terminal', 'cmd.exe')) { $s = $shell.CreateShortcut("$desk\$($l[0]).lnk"); $s.TargetPath = $l[1]; $s.Save() }
  New-Item -ItemType Directory -Force "$desk\Things" | Out-Null
  # Windows sorts brand new files once more at the first change, so that comes first.
  Engine apply (New-Theme 'warm' @{ wallpapers = $paint; icons = @{ pack = $pack } }) | Out-Null; Start-Sleep 4
  Engine apply (New-Theme 'plain' @{ wallpapers = $paint }) | Out-Null; Start-Sleep 5; Clear-Screen; [Win]::Move(700, 300); Start-Sleep 2
  $before = Shot 'icons-before'; $apps = Get-Apps
  $ways = [ordered]@{ 'on the Windows taskbar' = @{}; 'on a tinted taskbar' = @{ taskbar = @{ styled = $true; mode = 'full'; background = $glass; text = '#F2EFE6FF' } } }
  foreach ($way in $ways.Keys) {
    $id = $way -replace '\W+', '-'
    Engine apply (New-Theme "with-$id" (@{ wallpapers = $paint; icons = @{ pack = $pack } } + $ways[$way])) | Out-Null; Start-Sleep 5; [Win]::Move(700, 300)
    $on = Shot "icons-$id-on"; $onApps = Get-Apps
    # What the studio does for "Windows' own": the same look without the pack.
    Engine apply (New-Theme "without-$id" (@{ wallpapers = $paint } + $ways[$way])) | Out-Null; Start-Sleep 5; [Win]::Move(700, 300)
    $off = Shot "icons-$id-off"; $offApps = Get-Apps
    $w = [int]($size.Width * 0.6); $h = $size.Height - 60
    Write-Host "  $way`: desktop differs $([math]::Round([Pic]::DiffIn($before, $on, 0, 0, $w, $h, 24), 3))% with the pack, $([math]::Round([Pic]::DiffIn($before, $off, 0, 0, $w, $h, 24), 3))% without"
    Check "$way`: the desktop's own icons are back" ([Pic]::DiffIn($before, $off, 0, 0, $w, $h, 24) -lt 0.02)
    foreach ($app in $apps.Keys) {
      # Windows moves them all when an icon appears beside the clock.
      if (-not $onApps[$app] -or -not $offApps[$app]) { Check "$way`: $app is on the taskbar" $false; continue }
      $own = Get-Cell $before $apps[$app]
      $with = [Pic]::DiffIn($own, (Get-Cell $on $onApps[$app]), 0, 0, 20, 20, 60); $without = [Pic]::DiffIn($own, (Get-Cell $off $offApps[$app]), 0, 0, 20, 20, 60)
      Write-Host "  $app`: $([int]$with)% other with the pack, $([int]$without)% without"
      Check "$way`: $app has its own icon" ($without -lt $(if ($ways[$way].Count) { 45 } else { 6 }))
    }
    Engine restore | Out-Null; Start-Sleep 5; [Win]::Move(700, 300)
    Engine apply (New-Theme 'plain' @{ wallpapers = $paint }) | Out-Null; Start-Sleep 3
  }
}
# How much of the strip beside the bar shows the wallpaper.
function Get-Around([string]$Name) {
  $shot = Shot $Name -AsIs; $h = $size.Height
  $black = [Pic]::Share($shot, 0, 0, $h - 44, 6, 40); $green = [Pic]::Share($shot, 0x2FA36B, 0, $h - 44, 6, 40)
  Write-Host "  $Name`: beside the bar $([int]$green)% wallpaper, $([int]$black)% black"
  $green
}
function Test-Part-Floating {
  $bar = @{ styled = $true; mode = 'floating'; margin = 12; radius = 16; background = $flat; text = '#FFFFFFFF' }
  foreach ($clear in $null, $true, $false) { foreach ($dark in $true, $false) { foreach ($mode in 'floating', 'islands') {
    $id = "$mode-$(if ($dark) { 'dark' } else { 'light' })-$(if ($null -eq $clear) { 'asis' } elseif ($clear) { 'clear' } else { 'opaque' })"
    $w = @{ darkSystem = $dark; darkApps = $dark }; if ($null -ne $clear) { $w.transparency = $clear }
    Engine apply (New-Theme $id @{ wallpapers = $paint; taskbar = $bar + @{} | ForEach-Object { $_.mode = $mode; $_ }; windows = $w }) | Out-Null
    Start-Sleep 4; Clear-Desktop; [Win]::Move(500, 300)
    Check "$id`: the desktop shows around the bar" ((Get-Around "bar-$id") -gt 90)
  } } }
  # Things that make Explorer draw its bar again.
  $w = @{ darkSystem = $true; darkApps = $true; transparency = $true }
  Engine apply (New-Theme 'events' @{ wallpapers = $paint; taskbar = $bar; windows = $w }) | Out-Null; Start-Sleep 4
  $note = Start-Process notepad -PassThru; Start-Sleep 3
  (New-Object -ComObject WScript.Shell).AppActivate($note.Id) | Out-Null; [Win]::Keys(0x5B, 0x26); Start-Sleep 3
  Get-Around 'bar-maximised' | Out-Null
  Get-Process notepad | Stop-Process -Force; Start-Sleep 2; Clear-Desktop
  Check 'after a maximised window the desktop shows around the bar' ((Get-Around 'bar-after-maximised') -gt 90)
  [Win]::Keys(0x5B); Start-Sleep 2; [Win]::Keys(0x1B); Start-Sleep 1
  Check 'after Start the desktop shows around the bar' ((Get-Around 'bar-after-start') -gt 90)
  Get-Process explorer | Stop-Process -Force; Start-Sleep 12; if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 8 }; Clear-Desktop
  Check 'after Explorer restarted the desktop shows around the bar' ((Get-Around 'bar-after-explorer') -gt 90)
  # The studio shows every step from a full bar to a floating one and back.
  # A maximised window pauses wallpapers. One that is new meanwhile still has to show.
  $note = Start-Process notepad -PassThru
  [void](Wait-For { Get-Process notepad -ErrorAction SilentlyContinue | Where-Object MainWindowTitle }); Start-Sleep 3
  (New-Object -ComObject WScript.Shell).AppActivate($note.Id) | Out-Null; [Win]::Keys(0x5B, 0x26); Start-Sleep 3
  # The last one while the PC is busy: a slow start must not end in a black picture.
  foreach ($n in 1..3) {
    $film = New-Theme "film-$n" @{ wallpapers = , @{ source = @{ type = 'video'; asset = 'assets/film.mp4'; muted = $true } }; taskbar = $bar; windows = $w }
    New-Item -ItemType Directory -Force "$film\assets" | Out-Null; & ffmpeg -loglevel error -y -f lavfi -i "color=c=0x2FA36B:s=640x360:r=30:d=$(3 + $n)" -pix_fmt yuv420p "$film\assets\film.mp4"
    $load = if ($n -eq 3) { 1..(2 * [Environment]::ProcessorCount) | ForEach-Object { Start-Process ffmpeg '-loglevel error -f lavfi -i testsrc2=s=1920x1080:r=60:d=600 -f null -' -PassThru -WindowStyle Hidden } }
    Engine apply $film | Out-Null; Start-Sleep 8
    $load | ForEach-Object { Stop-Process $_ -Force -ErrorAction SilentlyContinue }
    Check "a new video ($n) shows around the bar while a window covers the desktop" (Wait-For { (Get-Around "bar-film-$n") -gt 90 } 25)
    Engine apply "$env:WINTHEMR_DATA\themes\events" | Out-Null; Start-Sleep 1
  }
  Get-Process notepad | Stop-Process -Force; Engine apply "$env:WINTHEMR_DATA\themes\events" | Out-Null; Start-Sleep 3
  $full = New-Theme 'full' @{ wallpapers = $paint; taskbar = @{ styled = $true; mode = 'full'; background = $glass }; windows = $w }
  1..8 | ForEach-Object { Engine preview $full | Out-Null; Start-Sleep -Milliseconds 200; Engine preview "$env:WINTHEMR_DATA\themes\events" | Out-Null; Start-Sleep -Milliseconds 200 }
  Start-Sleep 2; Check 'after quick changes the desktop shows around the bar' ((Get-Around 'bar-after-changes') -gt 90)
  Get-CimInstance Win32_VideoController | ForEach-Object { Write-Host "  screen: $($_.Name) $($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" }
  if (Get-Command Set-DisplayResolution -ErrorAction SilentlyContinue) {
    Set-DisplayResolution -Width 1280 -Height 720 -Force; Start-Sleep 5; $script:size = [Windows.Forms.SystemInformation]::PrimaryMonitorSize; Clear-Desktop
    Check 'after another resolution the desktop shows around the bar' ((Get-Around 'bar-after-resolution') -gt 90)
  }
  # What a crash or an update of the graphics driver does to every window.
  Get-Process dwm -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 10; Clear-Desktop
  Check 'after the graphics restarted the desktop shows around the bar' ((Get-Around 'bar-after-graphics') -gt 90)
}

# Updates start from the version that was published first.
$script:New = $Setup; if ($Part -eq 'update') { $Setup = (Resolve-Path $Old).Path }
$p = Start-Process $Setup '--silent' -PassThru -Wait; Check "setup installs ($($p.ExitCode))" ($p.ExitCode -eq 0)
Clear-Screen
try { & "Test-Part-$Part" } catch { Check "stopped: $_ $($_.ScriptStackTrace)" $false }
Get-ChildItem $env:WINTHEMR_DATA -Recurse -Include engine.log, hook-*.log -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "--- $($_.Name)"; Get-Content $_ -Tail 90 | Write-Host }
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Id = 1000, 1002 } -MaxEvents 10 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "crash: $($_.TimeCreated) $(($_.Message -split "`n")[0..3] -join ' ')" }
Write-Host "$script:failed failed"; exit [int]($script:failed -gt 0)
