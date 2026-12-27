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
function Open-Start { [WtShell]::Tap(0x5B); Start-Sleep -Milliseconds 2000 }
function Close-Start { [WtShell]::Tap(0x1B); Start-Sleep -Milliseconds 1200 }
