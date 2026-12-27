# Helpers for tests that need the runner's desktop. Dot-source it, then call.
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class WtDesktop {
  [DllImport("user32")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32")] public static extern bool SetProcessDPIAware();
}
'@
function Clear-Desktop {
  # Runners keep a console (x64) or the first-run privacy screen (ARM) on top.
  Get-Process WWAHost, UserOOBEBroker -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  (New-Object -ComObject Shell.Application).MinimizeAll()
  Start-Sleep -Milliseconds 800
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
