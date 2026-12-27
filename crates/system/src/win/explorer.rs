//! The desktop's own icon view, through Explorer's automation interfaces.
use anyhow::anyhow;
use std::sync::mpsc;
use std::time::Duration;
use windows::core::Interface;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::*;

pub fn icon_size() -> anyhow::Result<i32> {
    with_desktop(|view| {
        let (mut mode, mut size) = (FOLDERVIEWMODE::default(), 0);
        // SAFETY: both out pointers live through the call.
        unsafe { view.GetViewModeAndIconSize(&mut mode, &mut size) }?;
        Ok(size)
    })
}

pub fn set_icon_size(size: i32) -> anyhow::Result<()> {
    with_desktop(move |view| {
        let (mut mode, mut old) = (FOLDERVIEWMODE::default(), 0);
        // SAFETY: both out pointers live through the call.
        unsafe { view.GetViewModeAndIconSize(&mut mode, &mut old)? };
        // SAFETY: plain call.
        unsafe { view.SetViewModeAndIconSize(mode, size) }
    })
}

pub fn icons_hidden() -> anyhow::Result<bool> {
    // SAFETY: plain call.
    with_desktop(|view| Ok(unsafe { view.GetCurrentFolderFlags() }? & FWF_NOICONS.0 as u32 != 0))
}

pub fn set_icons_hidden(hide: bool) -> anyhow::Result<()> {
    let flag = FWF_NOICONS.0 as u32;
    // SAFETY: plain call.
    with_desktop(move |view| unsafe { view.SetCurrentFolderFlags(flag, if hide { flag } else { 0 }) })
}

fn with_desktop<T: Send + 'static>(work: impl FnOnce(&IFolderView2) -> windows::core::Result<T> + Send + 'static) -> anyhow::Result<T> {
    on_own_thread(COINIT_APARTMENTTHREADED, move || work(&desktop_view()?))
}

fn desktop_view() -> windows::core::Result<IFolderView2> {
    // SAFETY: COM is ready on this thread, and every pointer lives long enough.
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let nothing = VARIANT::default();
        let mut handle = 0;
        let desktop = windows.FindWindowSW(&nothing, &nothing, SWC_DESKTOP, &mut handle, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let _: HWND = browser.GetWindow()?;
        browser.QueryActiveShellView()?.cast()
    }
}

/// Runs `work` on a fresh thread, so the caller's own COM mode does not matter
/// and a stuck Explorer cannot hold WinThemr up for long.
pub fn on_own_thread<T: Send + 'static>(mode: COINIT, work: impl FnOnce() -> windows::core::Result<T> + Send + 'static) -> anyhow::Result<T> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        // SAFETY: paired with CoUninitialize below on the same thread, after
        // `work` has dropped all its interfaces.
        let ready = unsafe { CoInitializeEx(None, mode) }.ok();
        let _ = send.send(ready.and_then(|()| work()));
        // SAFETY: see above.
        unsafe { CoUninitialize() };
    });
    let result = receive.recv_timeout(Duration::from_secs(10)).map_err(|_| anyhow!("Windows did not answer"))?;
    Ok(result?)
}
