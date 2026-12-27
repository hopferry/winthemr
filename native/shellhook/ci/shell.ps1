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
  public struct RECT { public int L, T, R, B; }
  public static void Tap(byte vk) { keybd_event(vk, 0, 0, UIntPtr.Zero); keybd_event(vk, 0, 2, UIntPtr.Zero); }
  public static uint TaskbarPid() { uint pid; GetWindowThreadProcessId(FindWindowW("Shell_TrayWnd", null), out pid); return pid; }
}
'@
[void][WtDesktop]::SetProcessDPIAware()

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
# The ARM runner starts with a message about its paging file on top.
function Close-Messages {
  foreach ($title in 'System Properties') {
    $h = [WtShell]::FindWindowW('#32770', $title)
    if ($h -ne [IntPtr]::Zero) { [void][WtShell]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Milliseconds 300 }
  }
}
function Open-Start { [WtShell]::Tap(0x5B); Start-Sleep -Milliseconds 2000 }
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
