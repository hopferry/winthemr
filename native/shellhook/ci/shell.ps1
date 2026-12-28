# Helpers for driving the real taskbar and Start menu in CI. Dot-source it.
. "$PSScriptRoot/../../../scripts/ci/desktop.ps1"
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class WtShell {
  [DllImport("user32")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, string l, uint flags, uint ms, out IntPtr r);
  public static void Announce(string what) { IntPtr r; SendMessageTimeoutW((IntPtr)0xffff, 0x1A, IntPtr.Zero, what, 2, 3000, out r); }
  public struct RECT { public int L, T, R, B; }
  public static void Tap(byte vk) { keybd_event(vk, 0, 0, UIntPtr.Zero); keybd_event(vk, 0, 2, UIntPtr.Zero); }
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string c, string t);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, System.Text.StringBuilder s, int n);
  // The taskbar's window exists a while before its content.
  public static bool TaskbarReady() { return FindWindowExW(FindWindowW("Shell_TrayWnd", null), IntPtr.Zero, "Windows.UI.Composition.DesktopWindowContentBridge", null) != IntPtr.Zero; }
  public static string TaskbarChildren() {
    var names = new System.Collections.Generic.List<string>(); IntPtr bar = FindWindowW("Shell_TrayWnd", null), child = IntPtr.Zero;
    while (bar != IntPtr.Zero && (child = FindWindowExW(bar, child, null, null)) != IntPtr.Zero) { var s = new System.Text.StringBuilder(200); GetClassNameW(child, s, 200); names.Add(s.ToString()); }
    return string.Join(", ", names);
  }
  [DllImport("user32")] static extern IntPtr GetForegroundWindow();
  public static uint ForegroundPid() { uint pid; GetWindowThreadProcessId(GetForegroundWindow(), out pid); return pid; }
  // Real pixels at any scale, also after the scale changes.
  [DllImport("user32")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
  public static uint TaskbarPid() { uint pid; GetWindowThreadProcessId(FindWindowW("Shell_TrayWnd", null), out pid); return pid; }
}
'@
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[void][WtDesktop]::SetProcessDPIAware()
[void][WtShell]::SetThreadDpiAwarenessContext([IntPtr]-4)

function Invoke-Hook([string]$Command) {
  $text = & $script:HookExe $Command | Out-String
  $script:HookExit = $LASTEXITCODE
  Write-Host "> $Command (exit $script:HookExit) $($text.Substring(0, [Math]::Min(1500, $text.Length)))"
  $text | ConvertFrom-Json -Depth 100
}
function Set-Style($Style) {
  $dir = Join-Path $env:WINTHEMR_DATA 'hook'
  New-Item -ItemType Directory -Force $dir | Out-Null
  $Style | ConvertTo-Json -Depth 20 | Set-Content -Encoding utf8NoBOM (Join-Path $dir 'style.json')
}
# After a restart of Explorer the ARM runner would ask for privacy settings
# before it shows a taskbar.
function Disable-FirstRun {
  $key = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE'
  New-Item -Force $key | Out-Null
  Set-ItemProperty $key DisablePrivacyExperience 1 -Type DWord
}
# The ARM runner starts with a message about its paging file on top.
function Close-Messages {
  # These open or close windows and tray icons of their own while we compare.
  Get-Process WindowsTerminal -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -like '*wsl*' | Stop-Process -Force -ErrorAction SilentlyContinue
  Get-Process wsl*, OneDrive* -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  foreach ($title in 'System Properties') {
    $h = [WtShell]::FindWindowW('#32770', $title)
    if ($h -ne [IntPtr]::Zero) { [void][WtShell]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Milliseconds 300 }
  }
}
function Test-StartOpen { $id = [WtShell]::ForegroundPid(); [bool](Get-Process -Id $id -ErrorAction SilentlyContinue | Where-Object ProcessName -in StartMenuExperienceHost, SearchHost) }
function Open-Start {
  foreach ($try in 1..3) {
    [WtShell]::Tap(0x5B)
    foreach ($i in 1..15) { Start-Sleep -Milliseconds 200; if (Test-StartOpen) { Start-Sleep -Milliseconds 1200; return } }
  }
  throw 'Start did not open'
}
# The engine switches Windows between dark and light along with a theme, apps
# and taskbar together. People can also have a dark taskbar with light apps.
function Set-WindowsMode([switch]$Dark, [switch]$NoWait, [switch]$LightApps) {
  $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
  $value = [int](-not $Dark)
  $apps = [int](-not $Dark -or $LightApps); $now = Get-ItemProperty $key
  if ($now.SystemUsesLightTheme -eq $value -and $now.AppsUseLightTheme -eq $apps) { return }
  Set-ItemProperty $key AppsUseLightTheme $apps -Type DWord
  Set-ItemProperty $key SystemUsesLightTheme $value -Type DWord
  [WtShell]::Announce('ImmersiveColorSet'); if (-not $NoWait) { Start-Sleep 2 }
}
function Close-Start { [WtShell]::Tap(0x1B); Start-Sleep -Milliseconds 1200 }

# Crash dumps of Explorer and Start, with a stack for the log.
function Enable-CrashDumps([string]$Folder) {
  New-Item -ItemType Directory -Force $Folder | Out-Null
  foreach ($exe in 'explorer.exe', 'StartMenuExperienceHost.exe') {
    $key = "HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps\$exe"
    New-Item -Force $key | Out-Null
    Set-ItemProperty $key DumpFolder (Resolve-Path $Folder).Path
    Set-ItemProperty $key DumpType 1 -Type DWord
  }
}
function Show-CrashDumps([string]$Folder, [string]$Symbols) {
  $cdb = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\Debuggers\*\cdb.exe' -ErrorAction SilentlyContinue |
    Where-Object FullName -match $(if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { '\\x64' }) | Select-Object -First 1
  foreach ($dump in Get-ChildItem $Folder -Filter *.dmp -ErrorAction SilentlyContinue | Select-Object -First 2) {
    Write-Host "== $($dump.Name)"
    if ($cdb) {
      $path = "$((Resolve-Path $Symbols).Path);srv*$env:RUNNER_TEMP\sym*https://msdl.microsoft.com/download/symbols"
      & $cdb.FullName -z $dump.FullName -y $path -c '.ecxr; kc 40; lm m winthemr*; q' | Select-Object -Last 70 | Write-Host
    }
  }
}

# Share of pixels (0-100) that differ clearly between two screenshots, within
# an area. A negative Y counts from the bottom.
function Compare-Area([string]$A, [string]$B, [int]$X, [int]$Y, [int]$W, [int]$H) {
  $one = [Drawing.Bitmap]::new((Resolve-Path $A).Path); $two = [Drawing.Bitmap]::new((Resolve-Path $B).Path)
  if ($Y -lt 0) { $Y += $one.Height }
  $different = 0; $total = 0
  for ($py = $Y; $py -lt $Y + $H; $py += 2) {
    for ($px = $X; $px -lt $X + $W; $px += 3) {
      $p = $one.GetPixel($px, $py); $q = $two.GetPixel($px, $py); $total++
      if ([Math]::Abs($p.R - $q.R) + [Math]::Abs($p.G - $q.G) + [Math]::Abs($p.B - $q.B) -gt 40) { $different++ }
    }
  }
  $one.Dispose(); $two.Dispose()
  [Math]::Round(100 * $different / $total, 2)
}
# The same button must be the active one in every picture.
function Select-Notepad { Close-Messages; [void](New-Object -ComObject WScript.Shell).AppActivate((Get-Process notepad)[0].Id) }

# Waits for a quiet desktop and photographs how Windows looks by itself.
function Save-StockLook([switch]$SearchIcon) {
  if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') {
    # Something on this runner starts an outdated WSL at any moment, which opens
    # a terminal and asks to be updated. Have it start a program that just ends.
    $wsl = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe'
    New-Item -Force $wsl | Out-Null
    Set-ItemProperty $wsl Debugger "$env:SystemRoot\System32\systray.exe"
    # That taskbar is so full that Explorer soon folds the search box into an
    # icon, and it never unfolds it by itself.
    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion'
    Set-ItemProperty "$key\Explorer\Advanced" ShowTaskViewButton 0 -Type DWord
    if ($SearchIcon) { Set-ItemProperty "$key\Search" SearchboxTaskbarMode 1 -Type DWord }
    [WtShell]::Announce('TraySettings')
  }
  Close-Messages; Clear-Desktop
  notepad; Start-Sleep 2
  [void][WtShell]::SetCursorPos(5, 300)
  Set-WindowsMode
  # The first time Start takes long to open, and programs from the runner's own
  # start-up may still be opening and closing.
  Open-Start; Close-Start; Start-Sleep 5
  $script:width = [Windows.Forms.SystemInformation]::PrimaryMonitorSize.Width
  Save-Screenshot "$Out/stock.png"
  foreach ($i in 1..15) {
    Close-Messages; Select-Notepad; Start-Sleep 2; Copy-Item "$Out/stock.png" "$Out/earlier.png" -Force; Save-Screenshot "$Out/stock.png"
    if ((Compare-Area "$Out/earlier.png" "$Out/stock.png" 0 -48 $width 48) -lt 0.5) { break }
  }
  Remove-Item "$Out/earlier.png"
  Open-Start; Save-Screenshot "$Out/stock-start.png"; Close-Start
}
function Assert-Stock([string]$Name, [string]$Stock = 'stock') {
  Close-Messages; Select-Notepad; Start-Sleep 2
  [void][WtShell]::SetCursorPos(5, 300)
  # Windows draws its magnifier with a short animation; a picture taken in the
  # middle of that is no difference that stays.
  foreach ($try in 1..4) {
    Save-Screenshot "$Out/$Name.png"
    $left = Compare-Area "$Out/$Stock.png" "$Out/$Name.png" 0 -48 ($width - 240) 48
    if ($left -lt 0.2) { break }
    Write-Host "  $Name differs by $left%, looking again"; Start-Sleep 2
  }
  Open-Start; Save-Screenshot "$Out/$Name-start.png"; Close-Start
  # The clock moves on, so the tray gets some slack.
  $tray = Compare-Area "$Out/$Stock.png" "$Out/$Name.png" ($width - 240) -48 240 48
  $menu = Compare-Area "$Out/$Stock-start.png" "$Out/$Name-start.png" ([int]($width / 2) - 300) 120 600 480
  Assert-That ($left -lt 0.2) "${Name}: stock taskbar is back ($left%)"
  Assert-That ($tray -lt 6) "${Name}: stock tray is back ($tray%)"
  Assert-That ($menu -lt 1) "${Name}: stock Start is back ($menu%)"
}

$script:Failures = @()
function Assert-That([bool]$Ok, [string]$What) {
  Write-Host "$(if ($Ok) { 'ok  ' } else { 'FAIL' }) $What"
  if (-not $Ok) { $script:Failures += $What }
}
function Wait-Taskbar([uint32]$NotPid = 0) {
  foreach ($i in 1..240) {
    $now = [WtShell]::TaskbarPid()
    if ($now -and $now -ne $NotPid -and [WtShell]::TaskbarReady()) { Start-Sleep 2; return }
    Start-Sleep -Milliseconds 250
  }
  Write-Host "Explorer $(Get-Process explorer -ErrorAction SilentlyContinue | ForEach-Object Id), taskbar of $([WtShell]::TaskbarPid()) holds: $([WtShell]::TaskbarChildren())"
  Save-Screenshot "$Out/no-taskbar.png"
  throw 'The taskbar did not come back'
}
function Complete-Test([string]$Out, [string]$Bin) {
  Copy-Item "$env:WINTHEMR_DATA/logs" "$Out/logs" -Recurse -Force -ErrorAction SilentlyContinue
  if ($script:Failures) {
    Get-Content "$Out/logs/*" -Tail 60 -ErrorAction SilentlyContinue | Write-Host
    Show-CrashDumps "$Out/dumps" $Bin
    throw "$($script:Failures.Count) checks failed: $($script:Failures -join '; ')"
  }
}
