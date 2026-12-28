# Helpers for tests that need the runner's desktop. Dot-source it, then call.
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class WtDesktop {
  [DllImport("user32")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32")] public static extern bool SetProcessDPIAware();
  [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32")] static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  public static void Tap(byte key) { keybd_event(key, 0, 0, IntPtr.Zero); keybd_event(key, 0, 2, IntPtr.Zero); }
  // Start and Search are the only shell windows of this class that take the focus.
  public static bool StartOpen() { var s = new System.Text.StringBuilder(99); GetClassName(GetForegroundWindow(), s, 99); return s.ToString() == "Windows.UI.Core.CoreWindow"; }
}
'@
# ARM runners start an outdated WSL at any moment, and its console covers the desktop.
$wsl = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe'
try { New-Item -Force $wsl | Out-Null; Set-ItemProperty $wsl Debugger "$env:SystemRoot\System32\systray.exe" } catch { "WSL prompt not blocked: $_" }
# After a restart of Explorer they ask for privacy settings before showing a taskbar.
$oobe = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE'
try { New-Item -Force $oobe | Out-Null; Set-ItemProperty $oobe DisablePrivacyExperience 1 -Type DWord } catch { "First-run questions not blocked: $_" }
Get-Process wsl* -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

function Clear-Desktop {
  # Runners keep a console (x64) or the first-run privacy screen (ARM) on top.
  Get-Process WWAHost, UserOOBEBroker -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  (New-Object -ComObject Shell.Application).MinimizeAll()
  Start-Sleep -Milliseconds 800
}
function Set-Start([bool]$Open) {
  for ($i = 0; $i -lt 3 -and [WtDesktop]::StartOpen() -ne $Open; $i++) {
    [WtDesktop]::Tap($(if ($Open) { 0x5B } else { 0x1B })); Start-Sleep -Milliseconds 1500
  }
}
function Save-Screenshot([string]$Path) {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  [void][WtDesktop]::SetProcessDPIAware()
  $b = [Windows.Forms.SystemInformation]::VirtualScreen
  $bmp = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
  New-Item -ItemType Directory -Force (Split-Path $Path) | Out-Null
  $bmp.Save($Path); $g.Dispose(); $bmp.Dispose()
}
