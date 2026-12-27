//! The icon next to the clock.
use crate::render::{Poster, RUNTIME, TRAY_MESSAGE};
use windows::{core::HSTRING, Win32::{Foundation::HWND, UI::{Shell::*, WindowsAndMessaging::*}}};

const ICON: &[u8] = include_bytes!("../../../../assets/brand/winthemr.ico");
const ID: u32 = 1;

pub struct Tray { owner: HWND, icon: HICON }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Choice { Studio, Pause(bool), NextTheme, Edit(bool), Restore, Quit }

impl Tray {
    pub fn new(owner: HWND) -> Self {
        let tray = Self { owner, icon: load_icon().unwrap_or_default() };
        tray.add();
        tray
    }
    fn data(&self) -> NOTIFYICONDATAW { NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.owner, uID: ID, ..Default::default() } }

    /// Also called after Explorer restarted, which forgets all icons.
    pub fn add(&self) {
        let mut d = self.data();
        (d.uFlags, d.uCallbackMessage, d.hIcon) = (NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP, TRAY_MESSAGE, self.icon);
        copy(&mut d.szTip, "WinThemr");
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        unsafe {
            if !Shell_NotifyIconW(NIM_ADD, &d).as_bool() { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &d);
        }
    }

    pub fn say(&self, title: &str, text: &str) {
        let mut d = self.data();
        (d.uFlags, d.dwInfoFlags) = (NIF_INFO, NIIF_USER | NIIF_RESPECT_QUIET_TIME);
        copy(&mut d.szInfoTitle, title);
        copy(&mut d.szInfo, text);
        unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
    }

    /// The menu answers with `Picked<Choice>`.
    pub fn menu(&self, poster: &Poster, at: (i32, i32), paused: bool, editing: bool) {
        use crate::apps::menu::{show, Row};
        show(poster, RUNTIME, at, true, vec![
            Row::item("Open WinThemr", Choice::Studio),
            Row::Line,
            Row::item("Next theme", Choice::NextTheme),
            Row::item(if editing { "Finish arranging" } else { "Arrange widgets" }, Choice::Edit(!editing)),
            Row::item(if paused { "Resume animations" } else { "Pause animations" }, Choice::Pause(!paused)),
            Row::Line,
            Row::item("Back to normal Windows", Choice::Restore),
            Row::item("Quit", Choice::Quit),
        ]);
    }
}
impl Drop for Tray {
    fn drop(&mut self) { unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &self.data()); let _ = DestroyIcon(self.icon); } }
}

fn copy(to: &mut [u16], text: &str) {
    let wide = HSTRING::from(text);
    let n = wide.len().min(to.len() - 1);
    to[..n].copy_from_slice(&wide[..n]);
    to[n] = 0;
}

/// Picks the best size out of the .ico file for this screen.
fn load_icon() -> Option<HICON> {
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON).max(16);
        // The directory: 6 bytes, then 16 bytes per picture.
        let count = u16::from_le_bytes([ICON[4], ICON[5]]) as usize;
        let entries = (0..count).filter_map(|i| ICON.get(6 + i * 16..22 + i * 16));
        let width = |e: &[u8]| if e[0] == 0 { 256 } else { i32::from(e[0]) };
        let best = entries.min_by_key(|e| { let w = width(e); if w >= size { w - size } else { 1000 + size - w } })?;
        let number = |at: usize| u32::from_le_bytes([best[at], best[at + 1], best[at + 2], best[at + 3]]) as usize;
        CreateIconFromResourceEx(ICON.get(number(12)..number(12) + number(8))?, true, 0x0003_0000, size, size, LR_DEFAULTCOLOR).ok()
    }
}
