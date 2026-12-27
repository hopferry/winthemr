//! The desktop's own icon view, through Explorer's automation interfaces.
use anyhow::anyhow;
use std::sync::mpsc;
use std::time::Duration;
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::POINT;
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

/// See `merge::icons` for the format.
pub fn layout() -> anyhow::Result<String> {
    with_desktop(|view| {
        let mut lines = std::collections::BTreeMap::new();
        for (name, item) in items(view)? {
            // SAFETY: the item belongs to this view and is alive.
            let place = unsafe { view.GetItemPosition(item.0) }?;
            let line = format!("{},{} {name}", place.x, place.y);
            lines.insert(name, line);
        }
        Ok(lines.into_values().collect::<Vec<_>>().join("\n"))
    })
}

pub fn set_layout(layout: &str) -> anyhow::Result<()> {
    let layout = layout.to_string();
    with_desktop(move |view| {
        // SAFETY: plain call.
        if unsafe { view.GetCurrentFolderFlags() }? & FWF_AUTOARRANGE.0 as u32 != 0 {
            return Ok(());
        }
        let places = crate::merge::icons(&layout);
        let (mut ids, mut points) = (vec![], vec![]);
        let items = items(view)?;
        for (name, item) in &items {
            let place = places.get(name.as_str()).and_then(|p| p.split_once(','));
            if let Some((Ok(x), Ok(y))) = place.map(|(x, y)| (x.parse(), y.parse())) {
                ids.push(item.0.cast_const());
                points.push(POINT { x, y });
            }
        }
        if ids.is_empty() {
            return Ok(());
        }
        // SAFETY: both lists have the given length and outlive the call.
        unsafe { view.SelectAndPositionItems(ids.len() as u32, ids.as_ptr(), Some(points.as_ptr()), SVSI_POSITIONITEM.0 as u32) }
    })
}

/// An item id that Explorer handed over for us to free.
struct Item(*mut Common::ITEMIDLIST);
impl Drop for Item {
    fn drop(&mut self) {
        // SAFETY: allocated by COM for the caller, freed once.
        unsafe { CoTaskMemFree(Some(self.0.cast())) };
    }
}

fn items(view: &IFolderView2) -> windows::core::Result<Vec<(String, Item)>> {
    // SAFETY: every id and string is freed exactly once after its last use.
    unsafe {
        let folder: IShellFolder = view.GetFolder()?;
        let mut items = vec![];
        for i in 0..view.ItemCount(SVGIO_ALLVIEW)? {
            let item = Item(view.Item(i)?);
            let mut name = Common::STRRET::default();
            folder.GetDisplayNameOf(item.0, SHGDN_FORPARSING, &mut name)?;
            let mut text = PWSTR::null();
            StrRetToStrW(&mut name, Some(item.0), &mut text)?;
            let owned = text.to_string();
            CoTaskMemFree(Some(text.0.cast()));
            items.push((owned.unwrap_or_default(), item));
        }
        Ok(items)
    }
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
