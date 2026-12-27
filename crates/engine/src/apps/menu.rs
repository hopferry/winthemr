//! Right-click menus. They are ordinary Windows menus, so the keyboard and
//! screen readers work. Each runs on its own thread because a menu blocks the
//! thread that shows it, and the desktop should keep moving.
use super::message_window::MessageWindow;
use crate::render::Poster;
use windows::core::{w, HSTRING, PCSTR, PCWSTR};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Row<T> {
    Item(String, T),
    /// A greyed heading.
    Title(String),
    Line,
}

impl<T> Row<T> {
    pub fn item(text: &str, value: T) -> Self {
        Self::Item(text.into(), value)
    }
}

/// Shows a menu near a screen position and sends the chosen value to
/// `component`. Nothing is sent when the user picks nothing. `above` opens it
/// upwards, for menus at the bottom of the screen.
pub fn show<T: Send + 'static>(poster: &Poster, component: &'static str, at: (i32, i32), above: bool, rows: Vec<Row<T>>) {
    let poster = poster.clone();
    let _ = std::thread::Builder::new().name("menu".into()).stack_size(256 * 1024).spawn(move || {
        if let Some(chosen) = pick(at, above, rows) {
            poster.to(component, chosen);
        }
    });
}

fn pick<T>(at: (i32, i32), above: bool, mut rows: Vec<Row<T>>) -> Option<T> {
    unsafe {
        follow_dark_mode();
        let owner = MessageWindow::new(|_, _, _, _| None).ok()?;
        let menu = CreatePopupMenu().ok()?;
        for (i, row) in rows.iter().enumerate() {
            // "&" would otherwise underline the next letter.
            let _ = match row {
                Row::Item(text, _) => AppendMenuW(menu, MF_STRING, i + 1, &HSTRING::from(text.replace('&', "&&"))),
                Row::Title(text) => AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, &HSTRING::from(text.replace('&', "&&"))),
                Row::Line => AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()),
            };
        }
        // Without focus a menu would not close when the user clicks elsewhere.
        let _ = SetForegroundWindow(owner.0);
        let align = if above { TPM_BOTTOMALIGN } else { TPM_TOPALIGN };
        let chosen = TrackPopupMenu(menu, align | TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, at.0, at.1, None, owner.0, None);
        let _ = DestroyMenu(menu);
        match rows.drain(..).nth((chosen.0 as usize).checked_sub(1)?) {
            Some(Row::Item(_, value)) => Some(value),
            _ => None,
        }
    }
}

/// Windows draws classic menus light unless a program opts in. The switch has
/// no public name, so it is looked up and simply skipped if it ever goes away.
unsafe fn follow_dark_mode() {
    const ALLOW_DARK: i32 = 1;
    if let Ok(themes) = LoadLibraryW(w!("uxtheme.dll")) {
        let ordinal = PCSTR(135 as *const u8);
        if let Some(set_mode) = GetProcAddress(themes, ordinal) {
            let set_mode: extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
            set_mode(ALLOW_DARK);
        }
        // Newer builds cache menu colours until told otherwise.
        if let Some(flush) = GetProcAddress(themes, PCSTR(136 as *const u8)) {
            let flush: extern "system" fn() = std::mem::transmute(flush);
            flush();
        }
    }
}
