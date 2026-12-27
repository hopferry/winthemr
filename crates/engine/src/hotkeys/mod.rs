//! Theme hotkeys. Windows does the listening (`RegisterHotKey`), so no key
//! press other than the chosen ones ever reaches WinThemr.
mod keys;

use crate::apps::message_window::MessageWindow;
pub use keys::Combo;
use windows::Win32::Foundation::{HWND, LRESULT};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT};
use windows::Win32::UI::WindowsAndMessaging::WM_HOTKEY;
use winthemr_theme::{Action, Hotkey};

/// Active until dropped. Must live on a thread that pumps messages.
pub struct Hotkeys {
    window: MessageWindow,
    count: usize,
}

impl Hotkeys {
    /// Registers what it can; the messages say what did not work and why.
    pub fn new(wanted: &[Hotkey], run: impl Fn(&Action) + 'static) -> windows::core::Result<(Self, Vec<String>)> {
        let actions: Vec<Action> = wanted.iter().map(|h| h.action.clone()).collect();
        let window = MessageWindow::new(move |_, msg, id, _| {
            (msg == WM_HOTKEY).then(|| {
                if let Some(action) = actions.get(id.0) {
                    run(action);
                }
                LRESULT(0)
            })
        })?;
        let problems = wanted.iter().enumerate().filter_map(|(id, h)| register(window.0, id, &h.keys).err()).collect();
        Ok((Self { window, count: wanted.len() }, problems))
    }
}

impl Drop for Hotkeys {
    fn drop(&mut self) {
        for id in 0..self.count {
            unsafe {
                let _ = UnregisterHotKey(Some(self.window.0), id as i32);
            }
        }
    }
}

fn register(hwnd: HWND, id: usize, keys: &str) -> Result<(), String> {
    let combo = Combo::parse(keys)?;
    let modifiers = HOT_KEY_MODIFIERS(combo.modifiers) | MOD_NOREPEAT;
    unsafe { RegisterHotKey(Some(hwnd), id as i32, modifiers, combo.key) }.map_err(|_| {
        if combo.uses_win() {
            format!("Windows or another app already uses {keys}. Try a shortcut with Ctrl+Alt instead.")
        } else {
            format!("Another app already uses {keys}. Pick a different shortcut.")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_a_conflict() {
        let hotkey = |keys: &str| Hotkey { keys: keys.into(), action: Action::None };
        let (_first, problems) = Hotkeys::new(&[hotkey("Ctrl+Alt+Shift+F11")], |_| {}).unwrap();
        assert!(problems.is_empty(), "{problems:?}");
        let (_second, problems) = Hotkeys::new(&[hotkey("Ctrl+Alt+Shift+F11"), hotkey("Ctrl+Nope")], |_| {}).unwrap();
        assert_eq!(problems.len(), 2);
        assert!(problems[0].starts_with("Another app already uses Ctrl+Alt+Shift+F11"), "{}", problems[0]);
    }
}
