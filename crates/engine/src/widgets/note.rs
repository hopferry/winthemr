//! Writing in a note: a small Windows text box over the layer, so typing,
//! input methods, undo and the clipboard all work as usual. The text is kept in
//! `notes.json` on this PC and never becomes part of a theme.
use crate::render::{Poster, RectI, ThemeCtx};
use std::{cell::RefCell, collections::BTreeMap, path::PathBuf};
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND}, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::EM_SETSEL, Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    },
};
use winthemr_theme::{Rgba, TextStyle};

/// The user finished writing.
pub struct Written { pub key: String, pub text: String }

pub struct Notes { map: BTreeMap<String, String> }
impl Notes {
    fn file() -> PathBuf { winthemr_system::data_dir().join("notes.json") }
    pub fn load() -> Self { Self { map: std::fs::read(Self::file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() } }
    pub fn get(&self, key: &str) -> Option<String> { self.map.get(key).cloned() }
    pub fn set(&mut self, key: String, text: String) {
        if text.trim().is_empty() { self.map.remove(&key); } else { self.map.insert(key, text); }
        // Write aside and rename, so a crash cannot lose every note.
        let (file, aside) = (Self::file(), Self::file().with_extension("tmp"));
        if let Ok(json) = serde_json::to_vec_pretty(&self.map) {
            if let Err(e) = std::fs::write(&aside, json).and_then(|_| std::fs::rename(&aside, &file)) { crate::log!("notes: {e}"); }
        }
    }
}

struct Editor { edit: HWND, key: String, poster: Poster, font: HFONT, brush: HBRUSH, text: COLORREF, back: COLORREF }
thread_local! { static OPEN: RefCell<Option<Editor>> = const { RefCell::new(None) }; }

/// Opens the text box at `rect` (screen pixels).
pub fn edit(theme: &ThemeCtx, poster: &Poster, key: String, text: &str, style: &TextStyle, rect: RectI, scale: f32) -> windows::core::Result<()> {
    const CLASS: PCWSTR = w!("WinThemrNote");
    let ink = match &style.fill { winthemr_theme::Fill::Solid { color } => theme.rgba(color), _ => theme.rgba("$text") };
    let back = theme.rgba("$surface").over(theme.rgba("$bg"));
    let (ink, back) = (color(ink.over(back)), color(back));
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        // Registering a second time fails, which is fine.
        RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), hInstance: instance, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_IBEAM)?, ..Default::default() });
        let pad = (6.0 * scale) as i32;
        let window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, CLASS, w!("Note"), WS_POPUP, rect.x - pad, rect.y - pad, rect.w + pad * 2, rect.h + pad * 2, None, None, Some(instance), None)?;
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), 4);
        let boxed = WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32);
        let edit = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), &HSTRING::from(text.replace('\n', "\r\n")), WS_CHILD | WS_VISIBLE | boxed, pad, pad, rect.w, rect.h, Some(window), None, Some(instance), None)?;
        crate::render::share_with_gdi();
        let font = CreateFontW(-(style.size * scale) as i32, 0, 0, 0, style.weight as i32, style.italic as u32, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, &HSTRING::from(style.font.as_str()));
        SendMessageW(edit, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
        OPEN.set(Some(Editor { edit, key, poster: poster.clone(), font, brush: CreateSolidBrush(back), text: ink, back }));
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetForegroundWindow(window);
        let _ = SetFocus(Some(edit));
        let end = text.encode_utf16().count() + text.matches('\n').count();
        SendMessageW(edit, EM_SETSEL, Some(WPARAM(end)), Some(LPARAM(end as isize)));
    }
    Ok(())
}

fn color(c: Rgba) -> COLORREF { COLORREF(u32::from(c.r) | u32::from(c.g) << 8 | u32::from(c.b) << 16) }

extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CTLCOLOREDIT => if let Some(brush) = OPEN.with_borrow(|o| o.as_ref().map(|e| { let dc = HDC(wp.0 as _); SetTextColor(dc, e.text); SetBkColor(dc, e.back); e.brush })) { return LRESULT(brush.0 as isize); },
            WM_ERASEBKGND => if let Some(brush) = OPEN.with_borrow(|o| o.as_ref().map(|e| e.brush)) {
                let mut r = RECT::default();
                let _ = GetClientRect(hwnd, &mut r);
                FillRect(HDC(wp.0 as _), &r, brush);
                return LRESULT(1);
            },
            WM_ACTIVATE if wp.0 & 0xffff == 0 => { let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); }
            WM_CLOSE => {
                if let Some(e) = OPEN.take() {
                    let mut text = vec![0u16; GetWindowTextLengthW(e.edit) as usize + 1];
                    let n = GetWindowTextW(e.edit, &mut text) as usize;
                    e.poster.to("widgets", Written { key: e.key, text: String::from_utf16_lossy(&text[..n]).replace("\r\n", "\n") });
                    let _ = DestroyWindow(hwnd);
                    let _ = DeleteObject(e.font.into());
                    let _ = DeleteObject(e.brush.into());
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}
