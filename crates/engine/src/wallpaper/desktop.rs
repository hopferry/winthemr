//! Finds the place between the desktop picture and the desktop icons.
//!
//! Older Windows 11: a message to Progman makes Explorer split the desktop, and
//! the picture gets its own top-level WorkerW; windows inside it are behind the
//! icons. 24H2 and newer: Progman is composited, icons (SHELLDLL_DefView) and
//! picture (WorkerW) are both its children, so our window goes between them.
use super::RectI;
use windows::{
    core::{w, BOOL},
    Win32::{Foundation::*, Graphics::Gdi::MapWindowPoints, UI::WindowsAndMessaging::*},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Desktop {
    pub parent: HWND,
    /// Our windows go directly below this sibling.
    icons: Option<HWND>,
}

impl Desktop {
    pub fn find() -> Option<Self> {
        unsafe {
            let progman = FindWindowW(w!("Progman"), None).ok()?;
            // Undocumented but stable since Windows 8: split picture and icons.
            for step in [0xD, 0x1] { SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(step & 1), SMTO_NORMAL, 1000, None); }
            let icons = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None).ok();
            if let Some(icons) = icons {
                let composited = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP.0 != 0;
                let worker = picture_window(progman).filter(|_| !composited);
                return Some(match worker { Some(parent) => Self { parent, icons: None }, None => Self { parent: progman, icons: Some(icons) } });
            }
            picture_window(progman).map(|parent| Self { parent, icons: None })
        }
    }

    /// For the log: which of the two layouts was found.
    pub fn describe(&self) -> &'static str { if self.icons.is_some() { "placed below the icons in Progman" } else { "placed in the picture's own window" } }

    pub fn is_alive(&self) -> bool { unsafe { IsWindow(Some(self.parent)).as_bool() } }

    /// Screen pixels to positions inside the parent.
    pub fn to_parent(&self, rect: RectI) -> RectI {
        let mut p = [POINT { x: rect.x, y: rect.y }];
        unsafe { MapWindowPoints(None, Some(self.parent), &mut p); }
        RectI::new(p[0].x, p[0].y, rect.w, rect.h)
    }

    /// Whether a window put behind the icons is in front of the ones that are
    /// there already.
    pub fn new_is_in_front(&self) -> bool { self.icons.is_some() }

    /// Explorer reorders its windows now and then, so this is repeated.
    pub fn put_behind_icons(&self, window: HWND) {
        let after = self.icons.unwrap_or(HWND_BOTTOM);
        unsafe {
            if self.icons.is_some() && GetWindow(window, GW_HWNDPREV).ok() == self.icons { return; }
            let _ = SetWindowPos(window, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }

    /// Makes Explorer paint the user's own picture again. Windows tells every
    /// open program about it and waits for each, so not on the window thread.
    pub fn repaint_original(&self) {
        std::thread::spawn(|| unsafe { let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SPIF_SENDCHANGE); });
    }
}

/// The WorkerW right below the one that holds the icons.
unsafe fn picture_window(progman: HWND) -> Option<HWND> {
    unsafe extern "system" fn look(top: HWND, found: LPARAM) -> BOOL {
        unsafe {
            if FindWindowExW(Some(top), None, w!("SHELLDLL_DefView"), None).is_err() { return true.into(); }
            if let Ok(worker) = FindWindowExW(None, Some(top), w!("WorkerW"), None) { *(found.0 as *mut Option<HWND>) = Some(worker); }
            false.into()
        }
    }
    let mut found = None;
    unsafe { let _ = EnumWindows(Some(look), LPARAM(&mut found as *mut _ as isize)); }
    found.filter(|w: &HWND| *w != progman)
}
