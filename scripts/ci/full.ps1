<#
.SYNOPSIS
  Uses the finished setup exe like a person would: install with a look, switch
  looks, open the studio, uninstall, and check that Windows is as it was.
  It changes the PC it runs on, so it is only for CI.
#>
param([Parameter(Mandatory)][string]$Setup, [string]$Out = 'full-out', [string[]]$Looks = @('linen', 'northern-lights', 'grand-hotel'))
$ErrorActionPreference = 'Stop'
. $PSScriptRoot/desktop.ps1
$Setup = (Resolve-Path $Setup).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$dir = "$env:LOCALAPPDATA\Programs\WinThemr"
$script:bad = 0
function Check([string]$What, [bool]$Ok, [string]$More = '') {
  if ($Ok) { "  ok    $What $More" } else { $script:bad++; "::error::$What $More" }
}
function Run([string]$Exe, [string[]]$Arguments, [int]$Seconds = 90) {
  $p = Start-Process $Exe $Arguments -PassThru -RedirectStandardOutput "$Out\last.txt" -RedirectStandardError "$Out\last-err.txt"
  $null = $p.Handle # keeps the exit code readable
  if (-not $p.WaitForExit($Seconds * 1000)) { $p.Kill(); return 'timeout' }
  $p.ExitCode
}
# What a person would notice if it did not come back.
function Get-Look {
  $values = [ordered]@{}
  foreach ($at in @('Control Panel\Desktop', 'WallPaper'), @('Control Panel\Cursors', 'Arrow'), @('Control Panel\Cursors', 'Hand'),
    @('Control Panel\Mouse', 'MouseSensitivity'), @('Software\Microsoft\Windows\DWM', 'AccentColor'), @('Software\Microsoft\Windows\DWM', 'ColorPrevalence'),
    @('Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'AppsUseLightTheme'), @('Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'SystemUsesLightTheme'),
    @('Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'EnableTransparency'), @('Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced', 'TaskbarAl'),
    @('AppEvents\Schemes\Apps\.Default\SystemNotification\.Current', '(default)'), @('Software\Microsoft\Windows\CurrentVersion\Run', 'WinThemr')) {
    $values[$at -join ' > '] = "$((Get-ItemProperty "HKCU:\$($at[0])" -ErrorAction SilentlyContinue).($at[1]))"
  }
  $values
}
# Average colour distance between two screenshots inside one band of the screen, 0..255.
function Get-Change([string]$A, [string]$B, [double]$From, [double]$To) {
  $x = [Drawing.Bitmap]::new("$Out\$A.png"); $y = [Drawing.Bitmap]::new("$Out\$B.png"); $sum = 0; $n = 0
  for ($j = [int]($x.Height * $From); $j -lt [int]($x.Height * $To); $j += 9) { for ($i = 4; $i -lt $x.Width; $i += 13) {
    $p = $x.GetPixel($i, $j); $q = $y.GetPixel($i, $j); $n++
    $sum += ([math]::Abs($p.R - $q.R) + [math]::Abs($p.G - $q.G) + [math]::Abs($p.B - $q.B)) / 3 } }
  $x.Dispose(); $y.Dispose(); [math]::Round($sum / [math]::Max(1, $n), 1)
}
# The desktop must really look different, and the hook must follow the theme.
function Test-Look([string]$Look, [string]$Shot) {
  $theme = Get-Content "$PSScriptRoot/../../content/themes/$Look.json" -Raw | ConvertFrom-Json
  $change = Get-Change '00-before' $Shot 0.1 0.9
  Check "$Look is on the desktop" ($change -gt 15) "(average change $change)"
  [void](Run "$dir\winthemr-hook.exe" @('status') 20)
  $hook = Get-Content "$Out\last.txt" -Raw | ConvertFrom-Json
  # Painted icons need the hook too, also on an otherwise normal taskbar.
  $wanted = $theme.taskbar.styled -eq $true -or ($theme.icons.pack -and $theme.icons.pack.taskbar -ne $false)
  Check "${Look}: the taskbar hook is $(if ($wanted) { 'on' } else { 'off' })" ($hook.explorer.attached -eq $wanted)
}
function Save-Look([string]$Name) { Clear-Desktop; Set-Start $false; Start-Sleep 1; Save-Screenshot "$Out\$Name.png" }

function Save-Start([string]$Name) { Set-Start $true; Start-Sleep 1; Save-Screenshot "$Out\$Name.png"; Set-Start $false }

# The runner's own console only stays down the second time.
Clear-Desktop; Set-Start $true; Set-Start $false; Clear-Desktop
Save-Look '00-before'; Save-Start '00-before-start'
$before = Get-Look
$explorer = (Get-Process explorer | Sort-Object StartTime | Select-Object -First 1).Id

$code = Run $Setup @('--silent', '--theme', $Looks[0])
Check 'setup installs' ($code -eq 0) "(exit code $code)"
foreach ($f in 'WinThemr.exe', 'winthemr-engine.exe', 'winthemr-hook.exe', 'winthemr_shell.dll') { Check "$f is installed" (Test-Path "$dir\$f") }
Start-Sleep 6
Check 'the engine is running' ([bool](Get-Process winthemr-engine -ErrorAction SilentlyContinue))
Save-Look "01-$($Looks[0])"
Test-Look $Looks[0] "01-$($Looks[0])"
foreach ($look in $Looks | Select-Object -Skip 1) {
  $code = Run "$dir\winthemr-engine.exe" @('apply', "builtin:$look")
  Check "$look applies" ($code -eq 0) "(exit code $code)"
  Start-Sleep 5; Save-Look "02-$look"; Test-Look $look "02-$look"
}
"hook: $(Run "$dir\winthemr-hook.exe" @('status') 20)"; Get-Content "$Out\last.txt"
"engine: $(Run "$dir\winthemr-engine.exe" @('stats') 20)"; Get-Content "$Out\last.txt"

$studio = Start-Process "$dir\WinThemr.exe" -PassThru
$clock = [Diagnostics.Stopwatch]::StartNew()
# The first start of the web view takes long on a busy runner.
while (-not $studio.HasExited -and $studio.MainWindowTitle -ne 'WinThemr' -and $clock.Elapsed.TotalSeconds -lt 40) { Start-Sleep -Milliseconds 250; $studio.Refresh() }
Check 'the studio opens its window' (-not $studio.HasExited -and $studio.MainWindowTitle -eq 'WinThemr') "('$($studio.MainWindowTitle)' after $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s)"
Start-Sleep 5
Check 'the studio stays open' (-not $studio.HasExited)
Save-Screenshot "$Out\03-studio.png"
if (-not $studio.HasExited) { $studio.Refresh(); [void]$studio.CloseMainWindow(); Check 'the studio closes completely' ($studio.WaitForExit(10000)) }

# Explorer or Start may crash on anyone; the style must come back by itself.
Check 'Explorer never restarted' ([bool](Get-Process -Id $explorer -ErrorAction SilentlyContinue))
function Get-Hook { [void](Run "$dir\winthemr-hook.exe" @('status') 20); Get-Content "$Out\last.txt" -Raw | ConvertFrom-Json }
$styled = Get-Hook
Get-Process explorer, StartMenuExperienceHost -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 4
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer }
Set-Start $true; Set-Start $false # Windows starts the Start menu when it is needed
foreach ($part in 'explorer', 'start') {
  if (-not $styled.$part.attached) { "  note  $part was not styled by this look"; continue }
  for ($i = 0; $i -lt 15 -and -not ($now = Get-Hook).$part.attached; $i++) { Start-Sleep 1 }
  Check "the style of $part comes back after a crash" ($now.$part.attached -and $now.$part.pid -ne $styled.$part.pid) "(process $($styled.$part.pid) -> $($now.$part.pid))"
}
if ($script:bad) { # uninstalling removes these
  Get-Hook | ConvertTo-Json -Depth 6
  Get-ChildItem "$env:LOCALAPPDATA\WinThemr\hook\disabled*" -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name): $(Get-Content $_ -Raw)" }
  Get-ChildItem "$env:LOCALAPPDATA\WinThemr" -Recurse -Include engine.log, hook-*.log -ErrorAction SilentlyContinue | ForEach-Object { "--- $($_.Name)"; Get-Content $_ -Tail 40 }
}
$explorer = (Get-Process explorer | Sort-Object StartTime | Select-Object -First 1).Id
Save-Look '03-after-crash'

$code = Run "$dir\uninstall.exe" @('--uninstall', '--silent', '--remove-data') 120
Check 'uninstall works' ($code -eq 0) "(exit code $code)"
Start-Sleep 5
Check 'no WinThemr program is left running' (-not (Get-Process WinThemr, winthemr-engine, winthemr-hook -ErrorAction SilentlyContinue))
Check 'the program folder is gone' (-not (Test-Path $dir))
Check 'the data folder is gone' (-not (Test-Path "$env:LOCALAPPDATA\WinThemr"))
$after = Get-Look
foreach ($key in $before.Keys) { Check "$key is back" ($before[$key] -eq $after[$key]) "($($before[$key]) -> $($after[$key]))" }
Check 'uninstalling did not restart Explorer' ([bool](Get-Process -Id $explorer -ErrorAction SilentlyContinue))
Save-Look '04-after'
$left = Get-Change '00-before' '04-after' 0.1 0.9
Save-Start '04-after-start'
$start = Get-Change '00-before-start' '04-after-start' 0.1 0.9
Check 'Start looks as it did' ($start -lt 6) "(average change $start)"
Check 'the desktop looks as it did' ($left -lt 6) "(average change $left)"
"$($script:bad) failed"; exit [int]($script:bad -gt 0)
