//! Colours, corners and see-through for other apps' windows, using only
//! documented calls. Every window touched carries a mark, so everything can be
//! undone even after a crash.
use crate::apps::message_window::WinEvent;
use crate::apps::{comfort, running, AppEvent, Watcher};
use crate::render::{Component, Cx, RectI, SystemEvent};
use std::cell::Cell;
use std::ffi::c_void;
use std::rc::Rc;
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, COLORREF, HANDLE, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, RedrawWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST, RDW_ALLCHILDREN,
    RDW_ERASE, RDW_FRAME, RDW_INVALIDATE,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::*;

const NAME: &str = "dwm";
const MARK: PCWSTR = w!("WinThemr.Styled");
const STYLED: isize = 1;
/// We made the window layered, so we also have to take that away.
const LAYERED: isize = 2;
/// Nearly invisible while its opening is drawn over it.
const VEILED: isize = 4;
/// Windows' own animations are off for this window, because ours play.
const STILL: isize = 8;

const COLOR_DEFAULT: u32 = 0xFFFF_FFFF;
const COLOR_NONE: u32 = 0xFFFF_FFFE;

/// `None` means the app decides. Colours are `0x00BBGGRR`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    pub border: Option<u32>,
    pub inactive_border: Option<u32>,
    pub title_bar: Option<u32>,
    pub title_text: Option<u32>,
    pub corners: Option<i32>,
    pub backdrop: Option<i32>,
    /// 0..255 for windows without focus.
    pub inactive_alpha: Option<u8>,
}

impl Look {
    /// `color` resolves a theme colour to red, green, blue, alpha.
    pub fn from_theme(style: &winthemr_theme::WindowStyle, color: impl Fn(&str) -> [u8; 4]) -> Self {
        let resolve = |c: &Option<String>| c.as_deref().map(|c| colorref(color(c)));
        Self {
            border: resolve(&style.border_color),
            inactive_border: resolve(&style.inactive_border_color),
            title_bar: resolve(&style.title_bar_color),
            title_text: resolve(&style.title_text_color),
            corners: style.corners.as_deref().and_then(|c| Some(match c {
                "square" => DWMWCP_DONOTROUND.0,
                "round" => DWMWCP_ROUND.0,
                "roundSmall" => DWMWCP_ROUNDSMALL.0,
                _ => return None,
            })),
            backdrop: style.backdrop.as_deref().and_then(|b| Some(match b {
                "none" => DWMSBT_NONE.0,
                "mica" => DWMSBT_MAINWINDOW.0,
                "acrylic" => DWMSBT_TRANSIENTWINDOW.0,
                "tabbed" => DWMSBT_TABBEDWINDOW.0,
                _ => return None,
            })),
            inactive_alpha: style.inactive_opacity.filter(|o| *o < 100).map(|o| (o.max(20) * 255 / 100) as u8),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Fully transparent means "no border" rather than black.
fn colorref([r, g, b, a]: [u8; 4]) -> u32 {
    if a == 0 { COLOR_NONE } else { u32::from_le_bytes([r, g, b, 0]) }
}

/// Keeps every suitable window styled until dropped. Must live on a thread
/// that pumps messages.
pub struct WindowStyler {
    look: Rc<Look>,
    _focus: WinEvent,
    _uncloak: WinEvent,
}

impl WindowStyler {
    pub fn new(look: Look) -> Self {
        let front = running::foreground();
        for hwnd in all_windows() {
            style(hwnd, &look, hwnd.0 as isize == front);
        }
        let look = Rc::new(look);
        let last = Rc::new(Cell::new(front));
        let on_focus = {
            let look = look.clone();
            move |_: u32, hwnd: HWND| {
                let before = HWND(last.replace(hwnd.0 as isize) as *mut _);
                if before != hwnd && unsafe { IsWindow(Some(before)) }.as_bool() {
                    style(before, &look, false);
                }
                style(hwnd, &look, true);
            }
        };
        // Focus catches nearly every new window. Uncloaking catches the ones
        // that open behind others, without the flood of plain "show" events.
        let on_uncloak = {
            let look = look.clone();
            move |_: u32, hwnd: HWND| style(hwnd, &look, hwnd.0 as isize == running::foreground())
        };
        Self {
            look,
            _focus: WinEvent::new(EVENT_SYSTEM_FOREGROUND, on_focus),
            _uncloak: WinEvent::new(EVENT_OBJECT_UNCLOAKED, on_uncloak),
        }
    }

    /// For windows the shell announces (`AppEvent::Opened`) before they have focus.
    pub fn window_opened(&self, hwnd: isize) {
        style(HWND(hwnd as *mut _), &self.look, hwnd == running::foreground());
    }
}

impl Drop for WindowStyler {
    fn drop(&mut self) {
        // Not what `arrange` did to a window; that part looks after itself.
        for hwnd in all_windows() { undo(hwnd, STYLED | LAYERED); }
    }
}

/// Styles windows while a theme asks for it.
#[derive(Default)]
pub struct WindowStyles {
    look: Look,
    active: Option<(WindowStyler, Watcher)>,
}

impl Component for WindowStyles {
    fn name(&self) -> &'static str { NAME }

    fn start(&mut self, _cx: &mut Cx) -> anyhow::Result<()> {
        // Left over if the engine was ended by force last time.
        undo_all();
        Ok(())
    }

    fn apply(&mut self, cx: &mut Cx) -> anyhow::Result<()> {
        // Contrast themes set these colours for readability; leave them alone.
        let look = if comfort::high_contrast() { Look::default() } else {
            Look::from_theme(&cx.theme.theme.windows, |c| { let c = cx.theme.rgba(c); [c.r, c.g, c.b, c.a] })
        };
        if look == self.look { return Ok(()); }
        // Undo first: a window keeps the attributes a new look does not set.
        self.active = None;
        self.look = look.clone();
        if !look.is_empty() {
            let poster = cx.poster.clone();
            self.active = Some((WindowStyler::new(look), Watcher::new(move |event| poster.to(NAME, event))?));
        }
        Ok(())
    }

    fn on_message(&mut self, _cx: &mut Cx, message: Box<dyn std::any::Any + Send>) {
        if let (Some((styler, _)), Ok(event)) = (&self.active, message.downcast::<AppEvent>()) {
            if let AppEvent::Opened(hwnd) = *event { styler.window_opened(hwnd); }
        }
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        if *event == SystemEvent::ColorsChanged { let _ = self.apply(cx); }
    }

    fn stop(&mut self, _cx: &mut Cx) { *self = Self::default(); }
}

/// Puts every window we touched back, also those left by a crashed engine.
/// Returns how many there were.
pub fn undo_all() -> usize {
    all_windows().into_iter().filter(|h| undo(*h, STYLED | LAYERED | VEILED | STILL)).count()
}

/// Every top-level window, front to back.
pub fn all_windows() -> Vec<HWND> {
    unsafe extern "system" fn add(hwnd: HWND, found: LPARAM) -> BOOL {
        (*(found.0 as *mut Vec<HWND>)).push(hwnd);
        true.into()
    }
    let mut found = vec![];
    unsafe {
        let _ = EnumWindows(Some(add), LPARAM(&mut found as *mut _ as isize));
    }
    found
}

fn mark(hwnd: HWND) -> isize {
    unsafe { GetPropW(hwnd, MARK).0 as isize }
}

fn set_mark(hwnd: HWND, value: isize) -> bool {
    unsafe { SetPropW(hwnd, MARK, Some(HANDLE(value as *mut _))).is_ok() }
}

/// The mark goes on before the change: if it cannot be set we could never undo.
fn add_mark(hwnd: HWND, bit: isize) -> bool {
    set_mark(hwnd, mark(hwnd) | bit)
}

fn remove_mark(hwnd: HWND, bits: isize) {
    match mark(hwnd) & !bits {
        0 => unsafe { let _ = RemovePropW(hwnd, MARK); },
        rest => { set_mark(hwnd, rest); }
    }
}

fn style(hwnd: HWND, look: &Look, active: bool) {
    if !is_suitable(hwnd) {
        return;
    }
    let new = mark(hwnd) & STYLED == 0;
    if new {
        if !add_mark(hwnd, STYLED) {
            return;
        }
        let attributes = [
            (DWMWA_CAPTION_COLOR, look.title_bar.map(|c| if c == COLOR_NONE { COLOR_DEFAULT } else { c })),
            (DWMWA_TEXT_COLOR, look.title_text.filter(|c| *c != COLOR_NONE)),
            (DWMWA_WINDOW_CORNER_PREFERENCE, look.corners.map(|c| c as u32)),
            (DWMWA_SYSTEMBACKDROP_TYPE, look.backdrop.map(|b| b as u32)),
        ];
        for (attribute, value) in attributes {
            if let Some(value) = value {
                set(hwnd, attribute, value);
            }
        }
    }
    // Only a colour of its own for windows without focus has to follow the focus.
    if new || look.inactive_border.is_some() {
        if let Some(color) = if active { look.border } else { look.inactive_border.or(look.border) } {
            set(hwnd, DWMWA_BORDER_COLOR, color);
        } else if !new {
            set(hwnd, DWMWA_BORDER_COLOR, COLOR_DEFAULT);
        }
    }
    if let Some(alpha) = look.inactive_alpha {
        set_alpha(hwnd, if active { 255 } else { alpha });
    }
}

fn set(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE, value: u32) {
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, attribute, &value as *const u32 as *const c_void, 4);
    }
}

fn set_alpha(hwnd: HWND, alpha: u8) {
    unsafe {
        if mark(hwnd) & VEILED != 0 {
            return;
        }
        let ours = mark(hwnd) & LAYERED != 0;
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        if !ours {
            // Windows that are already layered manage their own see-through.
            if alpha == 255 || style as u32 & WS_EX_LAYERED.0 != 0 {
                return;
            }
            add_mark(hwnd, LAYERED);
            SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as i32);
        }
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
    }
}

/// Takes back the parts named in `what`.
fn undo(hwnd: HWND, what: isize) -> bool {
    let what = mark(hwnd) & what;
    if what == 0 {
        return false;
    }
    if what & STYLED != 0 {
        set(hwnd, DWMWA_BORDER_COLOR, COLOR_DEFAULT);
        set(hwnd, DWMWA_CAPTION_COLOR, COLOR_DEFAULT);
        set(hwnd, DWMWA_TEXT_COLOR, COLOR_DEFAULT);
        set(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT.0 as u32);
        set(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_AUTO.0 as u32);
    }
    if what & STILL != 0 {
        set(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, 0);
    }
    if what & LAYERED != 0 {
        stop_layering(hwnd);
    }
    remove_mark(hwnd, what);
    true
}

fn stop_layering(hwnd: HWND) {
    unsafe {
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
        SetWindowLongW(hwnd, GWL_EXSTYLE, GetWindowLongW(hwnd, GWL_EXSTYLE) & !(WS_EX_LAYERED.0 as i32));
        let _ = RedrawWindow(Some(hwnd), None, None, RDW_ERASE | RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN);
    }
}

/// Hides a window without closing or moving it, until dropped. It still takes
/// clicks and keys. The mark brings it back even if the engine is ended.
pub struct Veil {
    hwnd: HWND,
    /// How see-through it was, when it was already layered by us.
    before: Option<u8>,
}

impl Veil {
    /// `None` when this window has to stay as it is.
    pub fn new(hwnd: HWND) -> Option<Self> {
        unsafe {
            let ours = mark(hwnd) & LAYERED != 0;
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            if mark(hwnd) & VEILED != 0 || (!ours && style as u32 & WS_EX_LAYERED.0 != 0) { return None; }
            let mut before = None;
            if ours {
                let mut alpha = 255;
                let _ = GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), None);
                before = Some(alpha);
            }
            if !add_mark(hwnd, VEILED | LAYERED) { return None; }
            let veil = Self { hwnd, before };
            if !ours { SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as i32); }
            // Not 0: Windows would send clicks to what is behind, and may stop drawing it.
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 1, LWA_ALPHA).ok()?;
            Some(veil)
        }
    }
}

impl Drop for Veil {
    fn drop(&mut self) {
        // Someone else may have undone everything in the meantime.
        if mark(self.hwnd) & VEILED == 0 { return; }
        match self.before {
            Some(alpha) => unsafe { let _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), alpha, LWA_ALPHA); },
            None if mark(self.hwnd) & LAYERED != 0 => {
                stop_layering(self.hwnd);
                remove_mark(self.hwnd, LAYERED);
            }
            None => {}
        }
        remove_mark(self.hwnd, VEILED);
    }
}

/// Switches Windows' own opening, closing and minimising off for one window.
pub fn keep_still(hwnd: HWND, on: bool) {
    let was = mark(hwnd) & STILL != 0;
    if was == on || (on && !add_mark(hwnd, STILL)) { return; }
    set(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, on as u32);
    if !on { remove_mark(hwnd, STILL); }
}

/// An ordinary window of another app, on the screen now, that we may touch.
pub fn is_suitable(hwnd: HWND) -> bool {
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let framed = style & (WS_CAPTION.0 | WS_THICKFRAME.0) != 0 && style & WS_CHILD.0 == 0;
        framed
            && IsWindowVisible(hwnd).as_bool()
            && !running::is_cloaked(hwnd)
            && !is_shell_window(hwnd)
            && !is_ours_or_elevated(hwnd)
            && !is_fullscreen(hwnd)
    }
}

fn is_shell_window(hwnd: HWND) -> bool {
    let mut name = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, &mut name) } as usize;
    let name = String::from_utf16_lossy(&name[..len]);
    ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "XamlExplorerHostIslandWindow",
        "Windows.UI.Core.CoreWindow", "TopLevelWindowForOverflowXamlIsland"].contains(&name.as_str())
}

/// Elevated windows ignore us, and half-styled windows look broken.
fn is_ours_or_elevated(hwnd: HWND) -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return true;
        }
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return true };
        let elevated = is_elevated(process).unwrap_or(true);
        let _ = CloseHandle(process);
        elevated && !is_elevated(GetCurrentProcess()).unwrap_or(false)
    }
}

unsafe fn is_elevated(process: HANDLE) -> windows::core::Result<bool> {
    let mut token = HANDLE::default();
    OpenProcessToken(process, TOKEN_QUERY, &mut token)?;
    let mut info = TOKEN_ELEVATION::default();
    let mut len = 0;
    let result = GetTokenInformation(token, TokenElevation, Some(&mut info as *mut _ as *mut c_void), size_of::<TOKEN_ELEVATION>() as u32, &mut len);
    let _ = CloseHandle(token);
    result.map(|_| info.TokenIsElevated != 0)
}

/// Whether the window in front fills this monitor.
pub fn is_fullscreen_on(hwnd: isize, monitor: RectI) -> bool {
    let hwnd = HWND(hwnd as *mut _);
    let mut window = RECT::default();
    let on_it = unsafe { GetWindowRect(hwnd, &mut window) }.is_ok() && monitor.contains((window.left + window.right) / 2, (window.top + window.bottom) / 2);
    on_it && !is_shell_window(hwnd) && is_fullscreen(hwnd)
}

/// Covers its whole monitor, taskbar included: a game, a film, a slideshow.
pub fn is_fullscreen(hwnd: HWND) -> bool {
    unsafe {
        let mut window = RECT::default();
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetWindowRect(hwnd, &mut window).is_err() || !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool() {
            return false;
        }
        let m = info.rcMonitor;
        let covers = window.left <= m.left && window.top <= m.top && window.right >= m.right && window.bottom >= m.bottom;
        // A maximised window can reach past the edges but keeps its caption.
        covers && !(IsZoomed(hwnd).as_bool() && GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winthemr_theme::WindowStyle;

    #[test]
    fn reads_a_theme() {
        let style = WindowStyle { border_color: Some("x".into()), corners: Some("square".into()), backdrop: Some("default".into()),
            inactive_opacity: Some(5), ..Default::default() };
        let look = Look::from_theme(&style, |_| [0x11, 0x22, 0x33, 255]);
        assert_eq!(look.border, Some(0x332211));
        assert_eq!(look.corners, Some(DWMWCP_DONOTROUND.0));
        assert_eq!(look.backdrop, None);
        assert_eq!(look.inactive_alpha, Some(51), "never below 20 percent");
        assert_eq!(look.inactive_border, None, "the same as with focus");
        assert!(Look::from_theme(&WindowStyle { inactive_opacity: Some(100), ..Default::default() }, |_| [0; 4]).is_empty());
        assert_eq!(colorref([9, 9, 9, 0]), COLOR_NONE);
    }
}
