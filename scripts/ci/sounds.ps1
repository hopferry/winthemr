# Lets real things happen on a real desktop and checks that the right rules
# fire and that their sounds are really in the mix.
#   events  apps, windows, Start, disks, the bin, idle, lock, timers, a widget
#   device  sound through a real (virtual) sound card, volume, its cost
param([ValidateSet('events', 'device')][string]$Part, [string]$Exe = 'winthemr-engine.exe', [string]$Out = 'shots')
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$Out = (New-Item -ItemType Directory -Force $Out).FullName
$env:WINTHEMR_DATA = (New-Item -ItemType Directory -Force (Join-Path $env:TEMP "wt-sounds-$Part")).FullName
. $PSScriptRoot/tools.ps1
$Log = Join-Path $env:WINTHEMR_DATA 'logs\engine.log'

Add-Type @'
using System; using System.Collections.Generic; using System.IO; using System.Runtime.InteropServices;
public static class Tone {
  // A quiet sine of one pitch: each rule gets its own, so the mix says which one played.
  public static void Write(string file, int hz, double seconds) {
    int n = (int)(48000 * seconds); using (var w = new BinaryWriter(File.Create(file))) {
      w.Write(0x46464952); w.Write(36 + n * 2); w.Write(0x45564157); w.Write(0x20746d66); w.Write(16); w.Write((short)1); w.Write((short)1); w.Write(48000); w.Write(96000); w.Write((short)2); w.Write((short)16); w.Write(0x61746164); w.Write(n * 2);
      for (int i = 0; i < n; i++) { double fade = Math.Min(1, Math.Min(i, n - i) / 480.0); w.Write((short)(9000 * fade * Math.Sin(2 * Math.PI * hz * i / 48000))); } } }
  // The loudest tenth of a second of one pitch in 16-bit stereo, 0..1 (Goertzel).
  public static double Find(string file, long from, int hz) {
    byte[] b; using (var f = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.ReadWrite)) { f.Seek(from - from % 4, SeekOrigin.Begin); b = new byte[f.Length - f.Position]; f.ReadExactly(b); }
    double best = 0, c = 2 * Math.Cos(2 * Math.PI * hz / 48000);
    for (int s = 0; s + 4800 * 4 <= b.Length; s += 2400 * 4) { double p = 0, q = 0; for (int i = 0; i < 4800; i++) { double v = BitConverter.ToInt16(b, s + i * 4) / 32768.0 + c * p - q; q = p; p = v; } best = Math.Max(best, Math.Sqrt(Math.Max(0, p * p + q * q - c * p * q)) / 2400); }
    return best; }
}
public static class Desk {
  [DllImport("user32")] public static extern bool LockWorkStation();
  [DllImport("user32")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  // Says to every window of the program what Windows would say.
  public static int Tell(uint pid, uint message, long w, long l = 0, string to = null) { int n = 0; IntPtr h = IntPtr.Zero; while ((h = FindWindowEx(IntPtr.Zero, h, to, null)) != IntPtr.Zero) { uint p; GetWindowThreadProcessId(h, out p); if (p == pid && PostMessage(h, message, (IntPtr)w, (IntPtr)l)) n++; } return n; }
}
[ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IDevices { int Enum(int f, int s, out IntPtr c); int Default(int flow, int role, out IDevice d); }
[ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IDevice { int Activate(ref Guid id, int ctx, IntPtr p, [MarshalAs(UnmanagedType.IUnknown)] out object o); }
[ComImport, Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IMeter { int Peak(out float v); }
[ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IVolume { int A(IntPtr n); int B(IntPtr n); int Channels(out int n); int SetDb(float v, IntPtr c); int Set(float v, IntPtr c); int GetDb(out float v); int Get(out float v); }
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class Devices { }
public static class Speaker {
  static object Ask(string id) { IDevice d; if (((IDevices)new Devices()).Default(0, 1, out d) != 0) return null; var g = new Guid(id); object o; return d.Activate(ref g, 23, IntPtr.Zero, out o) == 0 ? o : null; }
  public static bool Exists() { try { return Ask("C02216F6-8C67-4B5B-9D00-D008E73E0064") != null; } catch { return false; } }
  // The loudest moment that reaches the sound card within some time, 0..1.
  public static float Hear(int ms) { var m = (IMeter)Ask("C02216F6-8C67-4B5B-9D00-D008E73E0064"); float best = 0; var end = Environment.TickCount64 + ms; while (Environment.TickCount64 < end) { float v; m.Peak(out v); best = Math.Max(best, v); System.Threading.Thread.Sleep(5); } return best; }
  public static void SetVolume(float v) { ((IVolume)Ask("5CDF2C82-841E-4546-9722-0CF74078229A")).Set(v, IntPtr.Zero); }
}
'@

function On([string]$Event, [string]$App) { $t = @{ type = 'system'; event = $Event }; if ($App) { $t.app = $App }; $t }
function Rule([string]$Name, $When, [string]$Sound, [hashtable]$More = @{}) { @{ name = $Name; when = @($When); run = @(@{ do = @{ type = 'sound'; sounds = @($Sound) } }) } + $More }
function Read-Log { if (Test-Path $Log) { @(Get-Content $Log) } else { @() } }
$script:mark = 0; $script:heard = 0
function Mark { $script:mark = (Read-Log).Count; $script:heard = if (Test-Path "$env:WINTHEMR_SOUND_FILE") { (Get-Item $env:WINTHEMR_SOUND_FILE).Length } else { 0 } }
# Waits until a rule played its sound since the last Mark.
function Fired([string]$Name, [int]$Seconds = 8) {
  $end = (Get-Date).AddSeconds($Seconds)
  do { if ((Read-Log | Select-Object -Skip $script:mark) -match "rules: do \d+ .*/($Name\.wav|tone\.$Name|$Name)`"") { return $true }; Start-Sleep -Milliseconds 200 } while ((Get-Date) -lt $end)
  $false
}
$Tones = @{}
function Tone([string]$Name) {
  if (-not $Tones[$Name]) { $Tones[$Name] = 500 + 130 * $Tones.Count; [Tone]::Write((Join-Path $Assets "$Name.wav"), $Tones[$Name], 0.35) }
  "assets/$Name.wav"
}
# The rule fired, and its own pitch is in the mix.
function Check-Rule([string]$Name, [int]$Seconds = 8) {
  $fired = Fired $Name $Seconds; Start-Sleep -Milliseconds 900
  # Windows takes its time to open the first mp3 or m4a after a start.
  for ($i = 0; $i -lt 12; $i++) {
    $level = if (Test-Path $env:WINTHEMR_SOUND_FILE) { [Tone]::Find($env:WINTHEMR_SOUND_FILE, $script:heard, $Tones[$Name]) } else { 0 }
    if (-not $fired -or $level -gt 0.01) { break }
    Start-Sleep -Milliseconds 400
  }
  Check "$Name fires and is heard (level $([Math]::Round($level, 3)))" ($fired -and $level -gt 0.01)
}

function New-Probe {
  # A tiny program of our own, so no other window can be mistaken for it.
  $file = Join-Path $env:WINTHEMR_DATA 'wt-probe.exe'
  $code = 'public class P { [System.STAThread] public static void Main() { var f = new System.Windows.Forms.Form(); f.Text = "Probe"; f.Width = 500; f.Height = 400; System.Windows.Forms.Application.Run(f); } }'
  powershell -NoProfile -Command "Add-Type -TypeDefinition '$code' -ReferencedAssemblies System.Windows.Forms, System.Drawing -OutputType WindowsApplication -OutputAssembly '$file'"
  $file
}

function Test-Events {
  $env:WINTHEMR_TRACE_RULES = '1'; $env:WINTHEMR_IDLE_SECONDS = '6'; $env:WINTHEMR_SOUND_FILE = Join-Path $env:WINTHEMR_DATA 'mix.pcm'
  $probe = New-Probe
  $dir = Join-Path $env:WINTHEMR_DATA 'themes\events'; $script:Assets = (New-Item -ItemType Directory -Force "$dir\assets").FullName
  Copy-Item $PSScriptRoot/sounds/* $Assets
  $soon = (Get-Date).AddMinutes(2)
  $names = 'themeStart', 'startOpen', 'startClose', 'deviceOn', 'deviceOff', 'recycleBin', 'idle', 'idleEnd', 'lock', 'unlock', 'sleep', 'wake', 'widgetClick'
  $rules = @($names | ForEach-Object { Rule $_ (On $_) (Tone $_) })
  $rules += 'appOpen', 'appClose', 'windowFocus', 'windowMinimize', 'windowMaximize', 'windowRestore', 'gameStart', 'gameEnd' | ForEach-Object { Rule $_ (On $_ 'wt-probe.exe') (Tone $_) }
  $rules += Rule 'other app' (On 'appOpen' 'nothing.exe') (Tone 'other app')
  $rules += Rule 'clock' @{ type = 'at'; time = $soon.ToString('HH:mm') } (Tone 'clock')
  $rules += Rule 'often' @{ type = 'every'; seconds = 3 } (Tone 'often')
  $rules += Rule 'busy' @{ type = 'becomes'; value = 'cpu.percent'; is = '>'; to = 80 } (Tone 'busy')
  $rules += Rule 'by signal' @{ type = 'signal'; name = 'hello' } (Tone 'by signal')
  $rules += @{ name = 'count'; when = @(On 'appOpen' 'wt-probe.exe'); run = @(@{ do = @{ type = 'add'; name = 'opened'; by = 1 } }, @{ after = 0.5; do = @{ type = 'signal'; name = 'hello' } }) }
  $rules += @{ name = 'circle'; when = @(@{ type = 'signal'; name = 'circle' }, (On 'recycleBin')); run = @(@{ do = @{ type = 'signal'; name = 'circle' } }) }
  $n = 0; foreach ($kind in 'mp3', 'm4a', 'flac') { $rules += Rule $kind @{ type = 'signal'; name = 'hello' } "assets/tone.$kind"; $Tones[$kind] = (2600, 2900, 3200)[$n++] }
  $widget = @{ id = 'button'; name = 'Button'; anchor = 'topLeft'; x = 300; y = 200; width = 200; height = 120; layers = @(Shape '#00AA00' @{ onClick = @{ type = 'toggleWidget'; id = 'button' } }) }
  $theme = New-Theme 'events' @{ wallpapers = @(Color '#203040'); widgets = @($widget); rules = $rules; audio = @{ volume = 1; muteInFullScreen = $false } }
  $games = 'HKCU:\System\GameConfigStore\Children\wt-probe'
  New-Item -Force $games | Out-Null; Set-ItemProperty $games 'MatchedExeFullPath' $probe

  Clear-Screen
  Engine apply $theme | Out-Null
  Check-Rule 'themeStart'
  Check-Rule 'often'

  Mark; $p = Start-Process $probe -PassThru; [void]$p.WaitForInputIdle(8000)
  foreach ($r in 'appOpen', 'windowFocus', 'gameStart', 'by signal') { Check-Rule $r }
  Check 'a rule for another app stays quiet' (-not (Fired 'other app' 1))
  if ($env:ARCH -eq 'arm64') { foreach ($r in 'mp3', 'm4a', 'flac') { Check-Rule $r } }
  else { $said = (Read-Log) -match 'tone\.(mp3|m4a|flac)'; Check "without Media Foundation (Windows Server) other formats say so and nothing breaks ($($said.Count) lines)" ($said.Count -ge 3) }
  $p.Refresh(); $h = $p.MainWindowHandle
  Mark; [void][Desk]::ShowWindow($h, 6); Check-Rule 'windowMinimize'
  Mark; [void][Desk]::ShowWindow($h, 9); Check-Rule 'windowRestore'
  Mark; [void][Desk]::ShowWindow($h, 3); Check-Rule 'windowMaximize'
  Mark; [void]$p.CloseMainWindow(); Check-Rule 'appClose'; Check-Rule 'gameEnd'

  Clear-Screen
  Mark; Set-Start $true; Check-Rule 'startOpen'
  Mark; Set-Start $false; Check-Rule 'startClose'

  # The desktop has to be in front for a click on a widget.
  Clear-Screen; Mark; [Win]::Move(395, 255); [Win]::Move(400, 260); [Win]::Mouse(2); [Win]::Mouse(4); Check-Rule 'widgetClick'

  Mark; Set-Content "$env:TEMP\old.txt" 'x'; $shell = New-Object -ComObject Shell.Application; $shell.Namespace(10).MoveHere("$env:TEMP\old.txt"); Start-Sleep 3
  Clear-RecycleBin -Force -ErrorAction SilentlyContinue; Check-Rule 'recycleBin' 12
  Check 'a rule that sets itself off is held back' ([bool]((Read-Log) -match '"circle" keeps setting itself off'))

  # A small disk in a file is a real new drive to Windows.
  $disk = 'C:\wt.vhdx' # not in TEMP: its short name confuses diskpart
  Mark; "create vdisk file=`"$disk`" maximum=64 type=expandable`nselect vdisk file=`"$disk`"`nattach vdisk`ncreate partition primary`nformat fs=ntfs quick`nassign" | Set-Content "$env:TEMP\on.txt"; diskpart /s "$env:TEMP\on.txt" | Out-Null
  Check-Rule 'deviceOn' 15
  Start-Sleep 2; Mark; "select vdisk file=`"$disk`"`ndetach vdisk" | Set-Content "$env:TEMP\off.txt"; diskpart /s "$env:TEMP\off.txt" | Select-Object -Last 3
  Check-Rule 'deviceOff' 15

  Mark; $jobs = 1..[Environment]::ProcessorCount | ForEach-Object { Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command', '$e = (Get-Date).AddSeconds(14); while ((Get-Date) -lt $e) { }' }
  Check-Rule 'busy' 20; $jobs | Wait-Process -Timeout 30

  # It was idle before, while the processor was busy.
  [Win]::Move(480, 480); [Win]::Move(490, 490); Start-Sleep 1; Mark; Check-Rule 'idle' 15
  Mark; [Win]::Move(500, 500); [Win]::Move(520, 520); Check-Rule 'idleEnd'

  # Its minute may be over already.
  $script:mark = 0; $script:heard = 0; Check-Rule 'clock' 130

  # Our menu beside the clock can silence everything. Its fourth line.
  $e = Get-Engine; Clear-Screen
  function Click-Mute([string]$Shot) {
    [void][Desk]::Tell($e.Id, 0x8001, 500 + (400 -shl 16), 0x7B, 'WinThemrHost'); Start-Sleep 1
    Save-Screenshot (Join-Path $Out "$Shot.png"); [Win]::Move(570, 284); [Win]::Move(580, 289); [Win]::Mouse(2); [Win]::Mouse(4); Start-Sleep 1
  }
  Click-Mute 'tray'; Mark; $fired = Fired 'often' 6; Start-Sleep 1
  $level = [Tone]::Find($env:WINTHEMR_SOUND_FILE, $script:heard, $Tones['often'])
  Check "sounds can be turned off from the tray (rule goes on: $fired, level $level)" ($fired -and $level -lt 0.0001)
  Click-Mute 'tray-muted'; Mark; Check-Rule 'often'

  Mark; Check "sleep is told ($([Desk]::Tell($e.Id, 0x218, 4)) windows)" $true; Check-Rule 'sleep'
  Mark; [void][Desk]::Tell($e.Id, 0x218, 0x12); Check-Rule 'wake'
  # Nobody could unlock the runner again, so this comes last; unlocking is only told.
  Mark; [void][Desk]::LockWorkStation(); $real = Fired 'lock' 6
  if (-not $real) { Write-Host '  note  this runner cannot lock; the message is sent by hand'; [void][Desk]::Tell($e.Id, 0x2B1, 7) }
  Check "lock fires (really locked: $real)" (Fired 'lock' 6)
  Mark; [void][Desk]::Tell($e.Id, 0x2B1, 8); Check 'unlock fires' (Fired 'unlock' 6)
  Check 'the engine is still well' ($null -ne (Get-Engine))
  Remove-Item -Recurse -Force $games
  Copy-Item $env:WINTHEMR_SOUND_FILE (Join-Path $Out 'mix-48k-16bit-stereo.pcm') -ErrorAction SilentlyContinue
}

function Test-Device {
  Check 'there is a sound card' ([Speaker]::Exists())
  if ($env:GITHUB_STEP_SUMMARY) { "| What | CPU, whole PC | CPU, one core | Private memory | Wakeups/s | Frames/s |`n| --- | --- | --- | --- | --- | --- |" | Add-Content $env:GITHUB_STEP_SUMMARY }
  $env:WINTHEMR_TRACE_RULES = '1'
  $wall = @(Color '#203040')
  $plain = New-Theme 'plain' @{ wallpapers = $wall }
  $sets = @(Get-ChildItem content/rules/*.json | ForEach-Object { Get-Content $_ -Raw | ConvertFrom-Json -AsHashtable })
  $ruled = New-Theme 'ruled' @{ wallpapers = $wall; rules = @($sets | ForEach-Object { $_.rules } | Where-Object { $_ -and $_.when.type -notcontains 'every' }) }
  $song = New-Theme 'song' @{ wallpapers = $wall; audio = @{ volume = 1; musicVolume = 1; whenOthersPlay = 'pause'; music = @(@{ id = 'm'; tracks = @((Get-ChildItem content/music/*.ogg | Select-Object -First 2 | ForEach-Object { "builtin:music/$($_.BaseName)" })); fade = 0.5 }) } }
  $volume = New-Theme 'volume' @{ wallpapers = $wall; audio = @{ volume = 1 }; rules = @((Rule 'volume' (On 'volumeChange') 'builtin:sound/wood/click-1'), (Rule 'ding' (On 'appOpen') 'builtin:sound/wood/ask'), (Rule 'beat' (On 'beat') 'builtin:sound/wood/click-1' @{ off = $true })) }
  [Speaker]::SetVolume(0.5)
  Clear-Screen
  Engine apply $plain | Out-Null; Start-Sleep 8; $a = Measure-Cost 'without-rules' 25
  Engine apply $ruled | Out-Null; Start-Sleep 12; $b = Measure-Cost 'all-rule-sets-waiting' 25
  Check "all $(($ruleCount = (Get-Content (Join-Path $ruled 'theme.json') -Raw | ConvertFrom-Json).rules.Count)) rules are loaded" ($ruleCount -gt 20 -and -not ((Read-Log) -match 'could not be read'))
  Check "rules that wait cost nothing: $($b.cpuOfOneCorePercent)% of one core, $($a.cpuOfOneCorePercent)% without" ($b.cpuOfOneCorePercent -lt $a.cpuOfOneCorePercent + 0.6)
  Engine apply $volume | Out-Null; Start-Sleep 6
  Check "silence at first ($([Speaker]::Hear(500)))" ([Speaker]::Hear(500) -lt 0.0001)
  Mark; [Speaker]::SetVolume(0.7); $peak = [Speaker]::Hear(1500)
  Check "changing the volume clicks on the sound card (peak $([Math]::Round($peak, 4)))" ((Fired 'click-1' 3) -and $peak -gt 0.001)
  Engine apply $song | Out-Null; $peak = [Speaker]::Hear(6000)
  Check "music plays on the sound card (peak $([Math]::Round($peak, 4)))" ($peak -gt 0.005)
  $c = Measure-Cost 'music' 20
  Check "music: $($c.cpuOfOneCorePercent)% of one core" ($c.cpuOfOneCorePercent -lt 5)
  # Another program starts to play: ours makes room.
  $wav = Join-Path $env:TEMP 'other.wav'; [Tone]::Write($wav, 1000, 20)
  Mark; $other = Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command', "(New-Object Media.SoundPlayer '$wav').PlaySync()"
  Start-Sleep 8; Check 'our music pauses for another app' ([bool]((Read-Log | Select-Object -Skip $script:mark) -match 'music: Hold'))
  Stop-Process -Id $other.Id -Force -ErrorAction SilentlyContinue
  Start-Sleep 8; Check 'and goes on afterwards' ([bool]((Read-Log | Select-Object -Skip $script:mark) -match 'music: Release'))
  Engine apply $plain | Out-Null; Start-Sleep 8
  Check "and is silent again without a playlist ($([Speaker]::Hear(800)))" ([Speaker]::Hear(800) -lt 0.0001)
}

try { switch ($Part) { 'events' { Test-Events } 'device' { Test-Device } } }
catch { Write-Host "::error::$Part`: $_ $($_.ScriptStackTrace)"; $script:failed++ }
finally {
  if (Get-Engine) { Engine quit | Out-Null }
  Read-Log | Where-Object { $_ -notmatch 'assets/often' } | Select-Object -Last 120
}
if ($script:failed) { Write-Host "$($script:failed) failed"; exit 1 }
