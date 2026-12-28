# A window that uses everything a taskbar button can show.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
[ComImport, Guid("ea1afb91-9e28-4b86-90e9-9e9f8a5eefaf"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface ITaskbarList3 {
  void HrInit(); void AddTab(IntPtr h); void DeleteTab(IntPtr h); void ActivateTab(IntPtr h); void SetActiveAlt(IntPtr h); void MarkFullscreenWindow(IntPtr h, bool on);
  void SetProgressValue(IntPtr h, ulong done, ulong total); void SetProgressState(IntPtr h, int state);
  void RegisterTab(IntPtr t, IntPtr m); void UnregisterTab(IntPtr t); void SetTabOrder(IntPtr t, IntPtr b); void SetTabActive(IntPtr t, IntPtr m, uint r);
  void ThumbBarAddButtons(IntPtr h, uint n, IntPtr b); void ThumbBarUpdateButtons(IntPtr h, uint n, IntPtr b); void ThumbBarSetImageList(IntPtr h, IntPtr l);
  void SetOverlayIcon(IntPtr h, IntPtr icon, [MarshalAs(UnmanagedType.LPWStr)] string text);
}
public static class WtBadge {
  [DllImport("user32")] public static extern bool FlashWindow(IntPtr h, bool on);
  public static void Show(IntPtr h, IntPtr icon) {
    var bar = (ITaskbarList3)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("56FDF344-FD6D-11d0-958A-006097C9A090")));
    bar.HrInit(); bar.SetProgressValue(h, 60, 100); bar.SetOverlayIcon(h, icon, "busy");
  }
}
'@
$form = [Windows.Forms.Form]@{ Text = 'Badge'; StartPosition = 'Manual'; Left = 700; Top = 60; Width = 300; Height = 120 }
$timer = [Windows.Forms.Timer]@{ Interval = 1500 }
$timer.add_Tick({ $timer.Stop(); [WtBadge]::Show($form.Handle, [Drawing.SystemIcons]::Error.Handle); [void][WtBadge]::FlashWindow($form.Handle, $true) })
$form.add_Shown({ $timer.Start() })
[Windows.Forms.Application]::Run($form)
