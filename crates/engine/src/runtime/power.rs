//! When nobody can see the desktop, nothing is drawn. This finds out.
use crate::{render::{class_name, Monitor, Power, RectI}, sources::meters};
use windows::{core::BOOL, Win32::{Foundation::{HWND, LPARAM, RECT}, Graphics::Dwm::*, System::Threading::GetCurrentProcessId, UI::WindowsAndMessaging::*}};
use winthemr_theme::Performance;

pub fn read_battery(power: &mut Power) {
    let b = meters::battery();
    (power.on_battery, power.battery_saver) = (b.on_battery, b.saver);
}

/// For every monitor: is its desktop hidden behind windows?
pub fn covered(monitors: &[Monitor], wanted: &Performance) -> Vec<bool> {
    if !wanted.pause_when_covered && !wanted.pause_on_fullscreen { return vec![false; monitors.len()]; }
    let mut windows: Vec<RectI> = vec![];
    unsafe { let _ = EnumWindows(Some(add), LPARAM(&mut windows as *mut _ as isize)); }
    monitors.iter().map(|m| {
        let full_screen = windows.iter().any(|w| w.x <= m.rect.x && w.y <= m.rect.y && w.right() >= m.rect.right() && w.bottom() >= m.rect.bottom());
        (wanted.pause_on_fullscreen && full_screen) || (wanted.pause_when_covered && hides(&windows, m.work))
    }).collect()
}

/// Checks a grid of points; a few visible pixels between windows do not count.
fn hides(windows: &[RectI], area: RectI) -> bool {
    const N: i32 = 12;
    (0..N).all(|i| (0..N).all(|j| {
        let (x, y) = (area.x + area.w * (2 * i + 1) / (2 * N), area.y + area.h * (2 * j + 1) / (2 * N));
        windows.iter().any(|w| w.contains(x, y))
    }))
}

/// Collects windows that really hide what is behind them.
unsafe extern "system" fn add(hwnd: HWND, list: LPARAM) -> BOOL {
    unsafe {
        let next = BOOL(1);
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() { return next; }
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32);
        if ex.contains(WS_EX_TRANSPARENT) || ex.contains(WS_EX_TOOLWINDOW) { return next; }
        if ex.contains(WS_EX_LAYERED) {
            let (mut alpha, mut flags) = (255, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
            // Windows drawn with their own transparency do not answer here.
            if GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), Some(&mut flags)).is_err() || (flags.contains(LWA_ALPHA) && alpha < 250) { return next; }
        }
        let mut process = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut process));
        if process == GetCurrentProcessId() { return next; }
        // Store apps leave invisible windows behind; they are "cloaked".
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        if cloaked != 0 || matches!(class_name(hwnd).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") { return next; }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), size_of::<RECT>() as u32).is_err() && GetWindowRect(hwnd, &mut r).is_err() { return next; }
        if r.right > r.left && r.bottom > r.top { (*(list.0 as *mut Vec<RectI>)).push(r.into()); }
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_halves_hide_the_desktop_but_one_does_not() {
        let area = RectI::new(0, 0, 1000, 800);
        let (left, right) = (RectI::new(0, 0, 498, 800), RectI::new(502, 0, 498, 800));
        assert!(hides(&[left, right], area));
        assert!(!hides(&[left], area));
    }
}
