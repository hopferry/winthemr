//! Theme hotkeys. Windows does the listening (`RegisterHotKey`), so no key
//! press other than the chosen ones ever reaches WinThemr.
mod keys;

use crate::render::{Command, Component, Cx, SystemEvent};
use anyhow::Result;
pub use keys::Combo;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT};
use winthemr_theme::{ipc::Event, Action, Hotkey};

/// Ids below this belong to the runtime.
const FIRST_ID: i32 = 100;

#[derive(Default)]
pub struct Hotkeys {
    wanted: Vec<Hotkey>,
    active: Vec<(i32, Action)>,
    host: HWND,
}

impl Component for Hotkeys {
    fn name(&self) -> &'static str { "hotkeys" }

    fn apply(&mut self, cx: &mut Cx) -> Result<()> {
        // `apply` also runs for new screens; do not let go of keys for that.
        if self.wanted == cx.theme.theme.hotkeys && self.host == cx.host_window { return Ok(()); }
        self.release();
        self.host = cx.host_window;
        self.wanted = cx.theme.theme.hotkeys.clone();
        for (id, hotkey) in (FIRST_ID..).zip(&self.wanted) {
            match register(self.host, id, &hotkey.keys) {
                Ok(()) => self.active.push((id, hotkey.action.clone())),
                Err(message) => {
                    crate::log!("hotkey: {message}");
                    cx.send(Command::Notify(Event::Notice { message }));
                }
            }
        }
        Ok(())
    }

    fn on_system(&mut self, cx: &mut Cx, event: &SystemEvent) {
        if let SystemEvent::Hotkey(id) = event {
            if let Some((_, action)) = self.active.iter().find(|(i, _)| i == id) { cx.run(action); }
        }
    }

    fn stop(&mut self, _cx: &mut Cx) {
        self.release();
        *self = Self::default();
    }
}

impl Hotkeys {
    fn release(&mut self) {
        for (id, _) in self.active.drain(..) {
            unsafe { let _ = UnregisterHotKey(Some(self.host), id); }
        }
    }
}

/// The message explains in plain words why a shortcut does not work.
fn register(hwnd: HWND, id: i32, keys: &str) -> Result<(), String> {
    let combo = Combo::parse(keys)?;
    let modifiers = HOT_KEY_MODIFIERS(combo.modifiers) | MOD_NOREPEAT;
    unsafe { RegisterHotKey(Some(hwnd), id, modifiers, combo.key) }.map_err(|_| {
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
        // Without a window, hotkeys belong to this thread.
        let none = HWND::default();
        assert_eq!(register(none, 901, "Ctrl+Alt+Shift+F11"), Ok(()));
        let taken = register(none, 902, "Ctrl+Alt+Shift+F11").unwrap_err();
        assert!(taken.starts_with("Another app already uses Ctrl+Alt+Shift+F11"), "{taken}");
        assert!(register(none, 903, "Ctrl+Nope").is_err());
        unsafe { UnregisterHotKey(Some(none), 901) }.unwrap();
    }
}
