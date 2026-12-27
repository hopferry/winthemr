# Reads Windows settings without using any WinThemr code, and builds a theme
# that touches every one of them.
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Runtime.InteropServices;
public static class WinSettings {
  [DllImport("user32", SetLastError = true)] static extern bool SystemParametersInfo(uint a, uint p, ref uint v, uint f);
  [DllImport("user32", SetLastError = true)] static extern bool SystemParametersInfo(uint a, uint p, uint[] v, uint f);
  [DllImport("user32", SetLastError = true)] static extern bool SystemParametersInfo(uint a, uint p, IntPtr v, uint f);
  [DllImport("user32")] public static extern uint GetDoubleClickTime();
  [DllImport("user32")] public static extern int GetSystemMetrics(int i);
  [DllImport("user32")] static extern IntPtr LoadCursor(IntPtr h, IntPtr id);
  [DllImport("user32")] static extern bool GetIconInfo(IntPtr h, out ICONINFO i);
  [DllImport("user32")] static extern bool GetCursorInfo(ref CURSORINFO i);
  [DllImport("user32")] static extern bool SetCursorPos(int x, int y);
  [DllImport("gdi32")] static extern int GetObject(IntPtr h, int n, out BITMAP b);
  [DllImport("gdi32")] static extern bool DeleteObject(IntPtr h);
  [DllImport("shell32")] static extern IntPtr SHAppBarMessage(uint m, ref APPBARDATA d);
  [DllImport("dwmapi")] static extern int DwmGetColorizationColor(out uint c, out bool o);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr p, IntPtr after, string c, string t);
  [DllImport("user32")] static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32")] static extern bool DrawIconEx(IntPtr dc, int x, int y, IntPtr i, int w, int h, uint step, IntPtr brush, uint flags);
  [DllImport("user32")] static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
  [DllImport("kernel32")] static extern IntPtr OpenProcess(uint a, bool i, uint pid);
  [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32")] static extern IntPtr VirtualAllocEx(IntPtr p, IntPtr a, IntPtr n, uint t, uint f);
  [DllImport("kernel32")] static extern bool VirtualFreeEx(IntPtr p, IntPtr a, IntPtr n, uint t);
  [DllImport("kernel32")] static extern bool ReadProcessMemory(IntPtr p, IntPtr a, int[] b, IntPtr n, IntPtr read);
  struct ICONINFO { public bool icon; public int x, y; public IntPtr mask, color; }
  struct CURSORINFO { public int size, flags; public IntPtr cursor; public int x, y; }
  struct BITMAP { public int type, width, height, stride; public short planes, bits; public IntPtr data; }
  struct APPBARDATA { public int size; public IntPtr hwnd; public uint cb, edge; public int l, t, r, b; public IntPtr l2; }

  public static uint Get(uint action) { uint v = 0; if (!SystemParametersInfo(action, 0, ref v, 0)) throw new System.ComponentModel.Win32Exception(); return v; }
  public static uint[] Curve() { var v = new uint[3]; SystemParametersInfo(3, 0, v, 0); return v; }
  public static uint MinimizeAnimation() { var v = new uint[] { 8, 0 }; SystemParametersInfo(0x48, 8, v, 0); return v[1]; }
  // Like the slider in Windows: live and saved.
  public static void SetPointerSpeed(int speed) { SystemParametersInfo(0x71, 0, new IntPtr(speed), 3); }
  public static bool Try(uint a, int v, uint f) { return SystemParametersInfo(a, 0, new IntPtr(v), f); }
  public static bool AutoHide() { var d = new APPBARDATA(); d.size = Marshal.SizeOf(d); return (SHAppBarMessage(4, ref d).ToInt64() & 1) != 0; }
  public static string Colorization() { uint c; bool o; DwmGetColorizationColor(out c, out o); return c.ToString("X8"); }
  static string Describe(IntPtr cursor) {
    ICONINFO i; if (!GetIconInfo(cursor, out i)) return "none";
    BITMAP b; GetObject(i.color != IntPtr.Zero ? i.color : i.mask, Marshal.SizeOf(typeof(BITMAP)), out b);
    DeleteObject(i.color); DeleteObject(i.mask);
    return b.width + "px hotspot " + i.x + "," + i.y;
  }
  /// A system cursor: 32512 arrow, 32649 hand, 32514 wait.
  public static string Cursor(int id) { return Describe(LoadCursor(IntPtr.Zero, new IntPtr(id))); }
  public static void DrawCursor(int id, string path) {
    var bmp = new System.Drawing.Bitmap(140, 140);
    using (var g = System.Drawing.Graphics.FromImage(bmp)) {
      g.Clear(System.Drawing.Color.Gray); var dc = g.GetHdc();
      DrawIconEx(dc, 0, 0, LoadCursor(IntPtr.Zero, new IntPtr(id)), 0, 0, 0, IntPtr.Zero, 3); g.ReleaseHdc(dc);
    }
    bmp.Save(path);
  }
  /// Asks the desktop's list view itself where each icon is.
  public static string[] IconPlaces() {
    IntPtr view = IntPtr.Zero;
    foreach (var name in new[] { "Progman", "WorkerW" })
      for (IntPtr top = IntPtr.Zero; view == IntPtr.Zero && (top = FindWindowEx(IntPtr.Zero, top, name, null)) != IntPtr.Zero;)
        view = FindWindowEx(top, IntPtr.Zero, "SHELLDLL_DefView", null);
    IntPtr list = FindWindowEx(view, IntPtr.Zero, "SysListView32", null);
    uint pid; GetWindowThreadProcessId(list, out pid);
    IntPtr process = OpenProcess(0x38, false, pid), size = new IntPtr(4096), memory = VirtualAllocEx(process, IntPtr.Zero, size, 0x3000, 4);
    var places = new string[SendMessage(list, 0x1004, IntPtr.Zero, IntPtr.Zero).ToInt32()];
    for (int i = 0; i < places.Length; i++) {
      SendMessage(list, 0x1010, new IntPtr(i), memory);
      var p = new int[2]; ReadProcessMemory(process, memory, p, new IntPtr(8), IntPtr.Zero); places[i] = p[0] + "," + p[1];
    }
    VirtualFreeEx(process, memory, IntPtr.Zero, 0x8000); CloseHandle(process);
    return places;
  }
  public static string CursorOnScreen() {
    mouse_event(1, 5, 5, 0, IntPtr.Zero); SetCursorPos(400, 300); System.Threading.Thread.Sleep(300);
    var i = new CURSORINFO(); i.size = Marshal.SizeOf(i); GetCursorInfo(ref i);
    return i.cursor == IntPtr.Zero ? "none" : Describe(i.cursor);
  }
}
'@
[void][Windows.UI.ViewManagement.UISettings, Windows.UI.ViewManagement, ContentType = WindowsRuntime]
[void][Windows.System.UserProfile.LockScreen, Windows.System.UserProfile, ContentType = WindowsRuntime]

$areas = [ordered]@{
  Cursors = 'HKCU\Control Panel\Cursors'; Mouse = 'HKCU\Control Panel\Mouse'; Desktop = 'HKCU\Control Panel\Desktop'
  Accent = 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
  Advanced = 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
  Icons = 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID'
  Personalize = 'HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
  Dwm = 'HKCU\Software\Microsoft\Windows\DWM'; Accessibility = 'HKCU\Software\Microsoft\Accessibility'
  Sounds = 'HKCU\AppEvents'
  LockScreen = 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager'
}

function Get-Snapshot {
  $registry = [ordered]@{}
  foreach ($name in $areas.Keys) {
    $file = Join-Path $env:TEMP "$name.reg"
    Remove-Item $file -ErrorAction SilentlyContinue
    cmd /c "reg export `"$($areas[$name])`" `"$file`" /y >nul 2>&1"
    # Usage data that Windows itself keeps changing.
    $noise = 'TaskbarStateLastRun|ContentDeliveryManager\\(Health|SubscribedContent|Subscriptions)'
    # One line per value, with its key in front.
    $key = ''; $text = if (Test-Path $file) { [IO.File]::ReadAllText($file) -replace '\\\r\n\s+', '' } else { '' }
    $registry[$name] = @('area') + @($text -split '\r\n' | ForEach-Object { if ($_ -like '`[*') { $key = $_; $_ } elseif ($_) { "$key $_" } } | Where-Object { $_ -notmatch $noise })
  }
  # The search key itself holds usage data that changes all the time.
  $desktop = (New-Object -ComObject Shell.Application).Windows().FindWindowSW(0, $null, 8, [ref]0, 1).Document
  $ui = New-Object Windows.UI.ViewManagement.UISettings
  $live = [ordered]@{
    PointerSpeed = [WinSettings]::Get(0x70); Curve = [WinSettings]::Curve(); ScrollLines = [WinSettings]::Get(0x68)
    DoubleClick = [WinSettings]::GetDoubleClickTime(); Swapped = [WinSettings]::GetSystemMetrics(23)
    Animations = @(0x1042, 0x1002, 0x1004, 0x1006, 0x1014, 0x1016 | ForEach-Object { [WinSettings]::Get($_) })
    Minimize = [WinSettings]::MinimizeAnimation(); AutoHide = [WinSettings]::AutoHide()
    Arrow = [WinSettings]::Cursor(32512); Hand = [WinSettings]::Cursor(32649); OnScreen = [WinSettings]::CursorOnScreen()
    SearchBox = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search').SearchboxTaskbarMode
    Colorization = [WinSettings]::Colorization(); Accent = "$($ui.GetColorValue('Accent'))"
    AccentDark1 = "$($ui.GetColorValue('AccentDark1'))"; UiAnimations = $ui.AnimationsEnabled; Transparency = $ui.AdvancedEffectsEnabled
    IconPlaces = [WinSettings]::IconPlaces(); IconSize = $desktop.IconSize; IconsHidden = ($desktop.FolderFlags -band 0x1000) -ne 0
    LockScreen = "$([Windows.System.UserProfile.LockScreen]::OriginalImageFile)"
    Terminal = [IO.File]::ReadAllText("$env:LOCALAPPDATA\Microsoft\Windows Terminal\settings.json")
  }
  @{ Registry = $registry; Live = $live }
}

function New-EverythingTheme([string]$Folder) {
  Add-Type -AssemblyName System.Drawing
  New-Item -ItemType Directory -Force "$Folder\assets" | Out-Null
  $bmp = New-Object Drawing.Bitmap 640, 360
  $g = [Drawing.Graphics]::FromImage($bmp); $g.Clear([Drawing.Color]::Purple); $g.Dispose()
  $bmp.Save("$Folder\assets\lock.png")
  $icon = [Drawing.Icon]::FromHandle((New-Object Drawing.Bitmap $bmp, 32, 32).GetHicon())
  $stream = [IO.File]::Create("$Folder\assets\pc.ico"); $icon.Save($stream); $stream.Close()
  Copy-Item "$env:SystemRoot\Cursors\cross_r.cur" "$Folder\assets\cross.cur"
  Copy-Item "$env:SystemRoot\Media\tada.wav" "$Folder\assets\hello.wav"
  @{
    meta = @{ id = 'everything' }
    palette = @{ accent = '#E0218A' }
    windows = @{ accent = '$accent'; darkApps = $true; darkSystem = $true; transparency = $false; accentOnTitleBars = $true; accentOnTaskbar = $true; animations = $false }
    taskbar = @{ alignment = 'left'; autoHide = $true; showSearch = $false; showWidgetsButton = $false; showTaskView = $false }
    mouse = @{ size = 64; speed = 15; acceleration = $false; scrollLines = 7; doubleClickMs = 650; swapButtons = $true
      cursors = @{ builtin = 'blade'; fill = '#FFFFFF'; files = @{ Cross = 'assets/cross.cur' } } }
    icons = @{ showDesktopIcons = $false; desktopSize = 96; hideShortcutArrow = $true; system = @{ thisPc = 'assets/pc.ico'; recycleEmpty = 'assets/pc.ico' } }
    sounds = @{ pack = 'silent'; events = @{ SystemHand = 'assets/hello.wav' } }
    lockScreen = @{ image = 'assets/lock.png' }
    terminal = @{ background = '#101020'; foreground = '#FFFFFF'; opacity = 80; font = 'Cascadia Mono' }
  } | ConvertTo-Json -Depth 6 | ForEach-Object { [IO.File]::WriteAllText("$Folder\theme.json", $_) }
}

function Test-Everything($Now) {
  $l = $Now.Live
  Check 'pointer speed' $l.PointerSpeed 15
  Check 'acceleration' $l.Curve @(0, 0, 0)
  Check 'scroll lines' $l.ScrollLines 7
  Check 'double click' $l.DoubleClick 650
  Check 'swapped buttons' $l.Swapped 1
  Check 'animations' @($l.Animations + $l.Minimize) @(0, 0, 0, 0, 0, 0, 0)
  Check 'animations for apps' $l.UiAnimations $false
  Check 'transparency for apps' $l.Transparency $false
  Check 'taskbar hides' $l.AutoHide $true
  Check 'arrow' $l.Arrow '64px hotspot 6,6'
  Check 'arrow on screen' $l.OnScreen $l.Arrow
  Check 'accent for apps' $l.Accent '#FFE0218A'
  # Windows mixes some gray into it: 0078D4 becomes 006FC4.
  Check 'accent for window frames' $l.Colorization.Substring(2) 'CE1E7F'
  Check 'icon size' $l.IconSize 96
  Check 'icons hidden' $l.IconsHidden $true
  Check 'lock screen' ($l.LockScreen -match '\.png$') $true
  $t = ($l.Terminal -replace '(?m)//(?!/).*$', '') | ConvertFrom-Json
  Check 'terminal scheme' @($t.profiles.defaults.colorScheme, $t.schemes[0].name, $t.profiles.defaults.opacity) @('WinThemr', 'WinThemr', 80)
  Check 'terminal comments' ($l.Terminal -match '// my own notes') $true
  $get = { param($key, $name) (Get-Item "HKCU:\$key").GetValue($name) }
  $cv = 'Software\Microsoft\Windows\CurrentVersion'
  Check 'dark' @((& $get "$cv\Themes\Personalize" 'AppsUseLightTheme'), (& $get "$cv\Themes\Personalize" 'SystemUsesLightTheme')) @(0, 0)
  Check 'taskbar options' @((& $get "$cv\Explorer\Advanced" 'TaskbarAl'), (& $get "$cv\Explorer\Advanced" 'ShowTaskViewButton'), (& $get "$cv\Search" 'SearchboxTaskbarMode')) @(0, 0, 0)
  Check 'sound' (Test-Path (& $get 'AppEvents\Schemes\Apps\.Default\SystemHand\.Current' '')) $true
  Check 'silence' (& $get 'AppEvents\Schemes\Apps\.Default\SystemAsterisk\.Current' '') ''
  Check 'this PC icon' (& $get "$cv\Explorer\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\DefaultIcon" '').EndsWith('.ico,0') $true
  Check 'every pointer file exists' @('Arrow', 'Hand', 'Wait', 'Crosshair', 'Pin' | Where-Object { -not (Test-Path (& $get 'Control Panel\Cursors' $_)) }) @()
}
