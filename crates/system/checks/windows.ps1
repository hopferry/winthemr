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
  [DllImport("gdi32")] static extern int GetObject(IntPtr h, int n, out BITMAP b);
  [DllImport("gdi32")] static extern bool DeleteObject(IntPtr h);
  [DllImport("shell32")] static extern IntPtr SHAppBarMessage(uint m, ref APPBARDATA d);
  [DllImport("dwmapi")] static extern int DwmGetColorizationColor(out uint c, out bool o);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr p, IntPtr after, string c, string t);
  [DllImport("user32")] static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32")] static extern bool DrawIconEx(IntPtr dc, int x, int y, IntPtr i, int w, int h, uint step, IntPtr brush, uint flags);
  [DllImport("kernel32")] static extern IntPtr OpenProcess(uint a, bool i, uint pid);
  [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32")] static extern IntPtr VirtualAllocEx(IntPtr p, IntPtr a, IntPtr n, uint t, uint f);
  [DllImport("kernel32")] static extern bool VirtualFreeEx(IntPtr p, IntPtr a, IntPtr n, uint t);
  [DllImport("kernel32")] static extern bool ReadProcessMemory(IntPtr p, IntPtr a, int[] b, IntPtr n, IntPtr read);
  struct ICONINFO { public bool icon; public int x, y; public IntPtr mask, color; }
  struct BITMAP { public int type, width, height, stride; public short planes, bits; public IntPtr data; }
  struct APPBARDATA { public int size; public IntPtr hwnd; public uint cb, edge; public int l, t, r, b; public IntPtr l2; }

  [DllImport("shell32")] public static extern void SHChangeNotify(int e, uint f, IntPtr a, IntPtr b);
  [DllImport("user32")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32")] static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
  public static void Click(int x, int y) { SetCursorPos(x, y); mouse_event(2, 0, 0, 0, IntPtr.Zero); mouse_event(4, 0, 0, 0, IntPtr.Zero); }
  public static uint Get(uint action) { uint v = 0; if (!SystemParametersInfo(action, 0, ref v, 0)) throw new System.ComponentModel.Win32Exception(); return v; }
  public static uint[] Curve() { var v = new uint[3]; SystemParametersInfo(3, 0, v, 0); return v; }
  public static uint MinimizeAnimation() { var v = new uint[] { 8, 0 }; SystemParametersInfo(0x48, 8, v, 0); return v[1]; }
  // Like the slider in Windows: live and saved.
  public static void SetPointerSpeed(int speed) { SystemParametersInfo(0x71, 0, new IntPtr(speed), 3); }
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
}
'@
[void][Windows.UI.ViewManagement.UISettings, Windows.UI.ViewManagement, ContentType = WindowsRuntime]
[void][Windows.System.UserProfile.LockScreen, Windows.System.UserProfile, ContentType = WindowsRuntime]

Add-Type -AssemblyName System.Drawing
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

# What is really on the screen, not what a setting says.
function Get-PixelColor([int]$X, [int]$Y) {
  $bmp = New-Object Drawing.Bitmap 1, 1
  $g = [Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($X, $Y, 0, 0, $bmp.Size); $g.Dispose()
  $bmp.GetPixel(0, 0).Name
}
function Get-PixelBrightness([int]$X, [int]$Y) { [Drawing.Color]::FromArgb([Convert]::ToInt32((Get-PixelColor $X $Y), 16)).GetBrightness() }

# The colour of the line under the active app on the taskbar.
function Get-Underline {
  Add-Type -AssemblyName System.Windows.Forms
  $form = New-Object Windows.Forms.Form -Property @{ Text = 'Probe'; Width = 200; Height = 120; StartPosition = 'Manual'; Location = '20,300'; TopMost = $true }
  $form.Show()
  # Only a click surely gives a window the focus.
  [WinSettings]::Click(120, 380)
  foreach ($i in 1..30) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 50 }
  $strip = New-Object Drawing.Bitmap 1024, 12
  $g = [Drawing.Graphics]::FromImage($strip); $g.CopyFromScreen(0, 756, 0, 0, $strip.Size); $g.Dispose()
  $form.Close()
  $count = @{}
  foreach ($y in 0..11) { foreach ($x in 0..1023) {
    $c = $strip.GetPixel($x, $y)
    # Gray is not an accent, and C42B1C with its tint means "wants attention".
    if ($c.GetSaturation() -gt 0.3 -and -not ($c.R -gt 180 -and $c.GetHue() -lt 12)) { $count[$c.Name]++ }
  } }
  # Explorer may stay one step of red behind, which nobody can see: `announce_accent` in slot.rs.
  $name = "$(($count.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 1).Name)"
  if ($name) { '{0:x8}' -f ([Convert]::ToInt64($name, 16) -band 0xfffeffff) } else { '' }
}
# The colours Explorer and Start really draw.
function Get-ShellColors {
  $line = Get-Underline
  Set-Start $true; Start-Sleep 1
  $start = Get-PixelColor 700 690
  Set-Start $false; Start-Sleep 1
  [ordered]@{ Taskbar = Get-PixelColor 800 766; Underline = $line; Start = $start }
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
    Arrow = [WinSettings]::Cursor(32512); Hand = [WinSettings]::Cursor(32649)
    SearchBox = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search').SearchboxTaskbarMode
    Colorization = [WinSettings]::Colorization(); Accent = "$($ui.GetColorValue('Accent'))"
    Shades = @('AccentLight3', 'AccentLight2', 'AccentLight1', 'Accent', 'AccentDark1', 'AccentDark2', 'AccentDark3' | ForEach-Object { "$($ui.GetColorValue($_))" })
    UiAnimations = $ui.AnimationsEnabled; Transparency = $ui.AdvancedEffectsEnabled
    DesktopFiles = Get-DesktopFiles
    # Explorer numbers icons anew after a file was renamed.
    IconPlaces = @([WinSettings]::IconPlaces() | Sort-Object); IconSize = $desktop.IconSize; IconsHidden = ($desktop.FolderFlags -band 0x1000) -ne 0
    LockScreen = "$([Windows.System.UserProfile.LockScreen]::OriginalImageFile)"
    TaskbarIsLight = (Get-PixelBrightness 800 766) -ge 0.5
    Terminal = [IO.File]::ReadAllText("$env:LOCALAPPDATA\Microsoft\Windows Terminal\settings.json")
  }
  @{ Registry = $registry; Live = $live }
}

# Things a person has on the desktop: programs, a web address, a folder.
function New-DesktopThings {
  $desk = [Environment]::GetFolderPath('Desktop'); $shell = New-Object -ComObject WScript.Shell
  $make = { param($path, $target, $arguments, $icon) $l = $shell.CreateShortcut($path); $l.TargetPath = $target; if ($arguments) { $l.Arguments = $arguments }; if ($icon) { $l.IconLocation = $icon }; $l.Save() }
  & $make "$desk\Notes.lnk" "$env:SystemRoot\System32\notepad.exe"
  & $make "$desk\Prompt.lnk" "$env:SystemRoot\System32\cmd.exe" $null "$env:SystemRoot\System32\shell32.dll,44"
  & $make "$desk\My script.lnk" "$env:SystemRoot\System32\cmd.exe" '/c echo hi'
  & $make "$([Environment]::GetFolderPath('CommonDesktopDirectory'))\Shared.lnk" "$env:SystemRoot\System32\notepad.exe"
  New-Item -ItemType Directory -Force "$desk\Stuff" | Out-Null
  # This PC next to the Recycle Bin.
  $show = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel'
  New-Item -Force $show | Out-Null; Set-ItemProperty $show '{20D04FE0-3AEA-1069-A2D8-08002B30309D}' 0
  Update-Shell; Start-Sleep 3
}
function Update-Shell { [void][WinSettings]::SHChangeNotify(0x8000000, 0x1000, [IntPtr]::Zero, [IntPtr]::Zero) }

# Name, date and exact content of every shortcut, and the look of every folder.
function Get-DesktopFiles {
  @(Get-ChildItem ([Environment]::GetFolderPath('Desktop')) | Sort-Object Name | ForEach-Object {
    $file = if ($_.PSIsContainer) { "$($_.FullName)\desktop.ini" } else { $_.FullName }
    "$($_.Name) $($_.LastWriteTimeUtc.Ticks) $($_.Attributes) $(if (Test-Path $file) { (Get-FileHash $file).Hash })"
  })
}

# One flat colour per role, easy to find on a screenshot.
$packColors = [ordered]@{ files = '#E6194B'; folder = '#F58231'; trash = '#3CB44B'; trashFull = '#3CB44B'; notes = '#4363D8'; terminal = '#911EB4' }
function New-Pack([string]$Folder) {
  New-Item -ItemType Directory -Force "$Folder\assets" | Out-Null
  $files = @{}
  foreach ($role in $packColors.Keys) {
    $bmp = New-Object Drawing.Bitmap 256, 256
    $g = [Drawing.Graphics]::FromImage($bmp); $g.SmoothingMode = 'AntiAlias'
    $g.FillEllipse((New-Object Drawing.SolidBrush ([Drawing.ColorTranslator]::FromHtml($packColors[$role]))), 8, 8, 240, 240); $g.Dispose()
    $bmp.Save("$Folder\assets\$role.png"); $bmp.Dispose(); $files[$role] = "assets/$role.png"
  }
  @{ files = $files }
}
# The roles whose colour shows somewhere on the desktop.
function Get-RolesShown([string]$Screenshot) {
  $bmp = New-Object Drawing.Bitmap $Screenshot; $seen = @{}
  for ($x = 2; $x -lt 300; $x += 3) { for ($y = 2; $y -lt 720; $y += 3) { $seen[$bmp.GetPixel($x, $y).Name.Substring(2)]++ } }
  $bmp.Dispose()
  @($packColors.Keys | Where-Object { $_ -ne 'trashFull' -and $seen[$packColors[$_].Substring(1).ToLower()] -gt 20 })
}

# Explorer draws icons again when it finds the time.
function Wait-Roles([string]$Screenshot, [string[]]$Wanted) {
  foreach ($try in 1..8) {
    # Runners open consoles on top of the icons at any time.
    Set-Start $false; Clear-Desktop
    Start-Sleep 1; Save-Screenshot $Screenshot
    $shown = @(Get-RolesShown $Screenshot)
    if ("$shown" -eq "$Wanted") { break }
  }
  , $shown
}

function New-EverythingTheme([string]$Folder) {
  $pack = New-Pack $Folder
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
    icons = @{ showDesktopIcons = $false; desktopSize = 96; hideShortcutArrow = $true; system = @{ thisPc = 'assets/pc.ico'; recycleEmpty = 'assets/pc.ico' }; pack = $pack }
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
  # Programs are always told 32 pixels; the real size is checked separately.
  Check 'arrow' $l.Arrow '32px hotspot 3,3'
  Check 'accent for apps' $l.Accent '#FFE0218A'
  $palette = (Get-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent').GetValue('AccentPalette')
  Check 'all shades for apps' $l.Shades @(0..6 | ForEach-Object { '#FF{0:X2}{1:X2}{2:X2}' -f $palette[$_ * 4], $palette[$_ * 4 + 1], $palette[$_ * 4 + 2] })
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
