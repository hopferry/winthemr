# Reports what kind of desktop a CI runner has, so tests know what they can rely on.
$ErrorActionPreference = 'Continue'
$out = New-Item -ItemType Directory -Force probe-out
$cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
"OS: $($cv.ProductName) $($cv.DisplayVersion) $($cv.CurrentBuild).$($cv.UBR) arch $env:PROCESSOR_ARCHITECTURE"
"Session: $((Get-Process -Id $PID).SessionId) interactive=$([Environment]::UserInteractive)"
"Admin: $(([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators'))"
Get-CimInstance Win32_VideoController | ForEach-Object { "GPU: $($_.Name) $($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" }
Get-Process explorer, StartMenuExperienceHost, ShellHost, SearchHost, dwm -ErrorAction SilentlyContinue | Format-Table Name, Id, SessionId, StartTime | Out-String
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class W {
  public delegate bool P(IntPtr h, IntPtr l);
  [DllImport("user32")] public static extern bool EnumWindows(P p, IntPtr l);
  [DllImport("user32")] public static extern bool EnumChildWindows(IntPtr h, P p, IntPtr l);
  [DllImport("user32", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] public static extern long GetWindowLongPtrW(IntPtr h, int i);
  [DllImport("user32")] public static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);
  public static string C(IntPtr h){ var s=new StringBuilder(256); GetClassName(h,s,256); return s.ToString(); }
  public static List<string> Kids(IntPtr h){ var o=new List<string>(); EnumChildWindows(h,(c,l)=>{ o.Add(C(c)+" vis="+IsWindowVisible(c)); return true; },IntPtr.Zero); return o; }
}
'@
foreach ($pass in 'before', 'after 0x052C') {
  $prog = [W]::FindWindow('Progman', $null); $tray = [W]::FindWindow('Shell_TrayWnd', $null)
  "[$pass] Progman=$prog exstyle=0x$('{0:X}' -f [W]::GetWindowLongPtrW($prog, -20)) Tray=$tray"
  if ($prog -ne 0) { [W]::Kids($prog) | ForEach-Object { "   progman > $_" } }
  if ($tray -ne 0 -and $pass -eq 'before') { [W]::Kids($tray) | Select-Object -First 25 | ForEach-Object { "   tray > $_" } }
  $r = [IntPtr]::Zero; [void][W]::SendMessageTimeoutW($prog, 0x052C, [IntPtr]0xD, [IntPtr]1, 0, 1000, [ref]$r)
  Start-Sleep 1
}
try {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [Windows.Forms.SystemInformation]::VirtualScreen
  $bmp = New-Object Drawing.Bitmap $b.Width, $b.Height
  [Drawing.Graphics]::FromImage($bmp).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
  $bmp.Save("$out\desktop.png"); "Screenshot $($b.Width)x$($b.Height)"
} catch { "Screenshot failed: $_" }
