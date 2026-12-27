//! The screens. The primary one is always first.
use super::RectI;
use windows::{
    core::BOOL,
    Win32::{Foundation::{LPARAM, RECT}, Graphics::Gdi::*, UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI}, UI::WindowsAndMessaging::MONITORINFOF_PRIMARY},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    /// All of it, in physical pixels.
    pub rect: RectI,
    /// Without the taskbar.
    pub work: RectI,
    /// Pixels per DIP.
    pub scale: f32,
    pub primary: bool,
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn add(handle: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        unsafe {
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(handle, &mut info).as_bool() {
                let (mut x, mut y) = (96, 96);
                let _ = GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut x, &mut y);
                (*(list.0 as *mut Vec<Monitor>)).push(Monitor { rect: info.rcMonitor.into(), work: info.rcWork.into(), scale: x as f32 / 96.0,
                    primary: info.dwFlags & MONITORINFOF_PRIMARY != 0 });
            }
        }
        true.into()
    }
    let mut list: Vec<Monitor> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&mut list as *mut _ as isize)); }
    list.sort_by_key(|m| (!m.primary, m.rect.x, m.rect.y));
    // Remote sessions can briefly have no screen at all.
    if list.is_empty() { list.push(Monitor { rect: RectI::new(0, 0, 1280, 720), work: RectI::new(0, 0, 1280, 720), scale: 1.0, primary: true }); }
    list
}
