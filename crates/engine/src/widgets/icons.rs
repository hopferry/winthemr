//! Where the desktop icons are, so widgets can keep out of their way.
use crate::render::{Poster, RectI};
use std::time::Duration;
use windows::{
    core::{Interface, Result},
    Win32::{
        Foundation::POINT,
        Graphics::Gdi::ClientToScreen,
        System::{Com::*, Variant::VARIANT},
        UI::{Shell::*, WindowsAndMessaging::IsWindowVisible},
    },
};

/// Sent to whoever looked: the space every icon takes, in screen pixels.
pub struct DesktopIcons(pub Vec<RectI>);

/// Looks now, and again when Explorer has settled after a theme change.
/// Explorer may be slow to answer, so this has its own short-lived thread.
pub fn look(poster: &Poster) { look_for("widgets", poster, &[0, 3000]); }
/// Looks after each of these pauses, in milliseconds.
pub fn look_for(component: &'static str, poster: &Poster, pauses: &'static [u64]) {
    let poster = poster.clone();
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        for pause in pauses {
            std::thread::sleep(Duration::from_millis(*pause));
            match read() { Ok(icons) => poster.to(component, DesktopIcons(icons)), Err(e) => crate::log!("desktop icons: {}", e.message()) }
        }
        unsafe { CoUninitialize(); }
    });
}

fn read() -> Result<Vec<RectI>> {
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut unused = 0;
        let desktop = windows.FindWindowSW(&VARIANT::default(), &VARIANT::default(), SWC_DESKTOP, &mut unused, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let view = browser.QueryActiveShellView()?;
        let window = view.GetWindow()?;
        // "Show desktop icons" is switched off.
        if !IsWindowVisible(window).as_bool() { return Ok(vec![]); }
        let view: IFolderView2 = view.cast()?;
        let (mut mode, mut size) = (FOLDERVIEWMODE::default(), 48);
        view.GetViewModeAndIconSize(&mut mode, &mut size)?;
        let mut cell = POINT::default();
        view.GetSpacing(&mut cell)?;
        let mut zero = POINT::default();
        let _ = ClientToScreen(window, &mut zero);
        let mut icons = vec![];
        for i in 0..view.ItemCount(SVGIO_ALLVIEW)?.min(500) {
            let item = view.Item(i)?;
            let at = view.GetItemPosition(item);
            CoTaskMemFree(Some(item.cast_const().cast()));
            // The position is the picture's; the name below it is wider.
            let at = at?;
            icons.push(RectI::new(zero.x + at.x - (cell.x - size) / 2, zero.y + at.y, cell.x, cell.y.min(size + size / 2 + 16)));
        }
        Ok(icons)
    }
}
