//! Turns shell messages into events. Costs nothing while nothing happens.
use super::message_window::MessageWindow;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LRESULT};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows::Win32::UI::Shell::{
    FOLDERID_AppsFolder, SHChangeNotifyDeregister, SHChangeNotifyEntry, SHChangeNotifyRegister, SHGetKnownFolderIDList,
    KF_FLAG_DEFAULT, SHCNE_ALLEVENTS, SHCNRF_NewDelivery, SHCNRF_ShellLevel,
};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEvent {
    Opened(isize),
    Closed(isize),
    /// 0 when the desktop or a window without a taskbar place has focus.
    Focused(isize),
    /// Title or icon changed.
    Changed(isize),
    /// Wants attention.
    Flash(isize),
    /// An app was installed, updated or removed.
    AppsChanged,
    /// Explorer started again; the taskbar is new.
    TaskbarCreated,
}

const WM_APPS_CHANGED: u32 = WM_APP + 1;
const TIMER_APPS: usize = 1;

/// Calls back on the thread that made it, which must pump messages.
pub struct Watcher {
    window: MessageWindow,
    notify: u32,
}

impl Watcher {
    pub fn new(on_event: impl Fn(AppEvent) + 'static) -> Result<Self> {
        unsafe {
            let shell_hook = RegisterWindowMessageW(w!("SHELLHOOK"));
            let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
            let window = MessageWindow::new(move |hwnd, msg, w, l| {
                match msg {
                    // An installer causes dozens of notifications; answer the last one.
                    WM_APPS_CHANGED => drop(SetTimer(Some(hwnd), TIMER_APPS, 1500, None)),
                    WM_TIMER if w.0 == TIMER_APPS => {
                        let _ = KillTimer(Some(hwnd), TIMER_APPS);
                        on_event(AppEvent::AppsChanged);
                    }
                    _ if msg == taskbar_created => on_event(AppEvent::TaskbarCreated),
                    _ if msg == shell_hook => on_event(shell_event(w.0 as u32, l.0)?),
                    _ => return None,
                }
                Some(LRESULT(0))
            })?;
            let _ = RegisterShellHookWindow(window.0);
            let notify = watch_apps_folder(window.0);
            Ok(Self { window, notify })
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        unsafe {
            let _ = SHChangeNotifyDeregister(self.notify);
            let _ = DeregisterShellHookWindow(self.window.0);
        }
    }
}

fn shell_event(code: u32, window: isize) -> Option<AppEvent> {
    Some(match code & 0x7fff {
        HSHELL_WINDOWCREATED => AppEvent::Opened(window),
        HSHELL_WINDOWDESTROYED => AppEvent::Closed(window),
        HSHELL_WINDOWACTIVATED => AppEvent::Focused(window),
        HSHELL_REDRAW if code & HSHELL_HIGHBIT != 0 => AppEvent::Flash(window),
        HSHELL_REDRAW => AppEvent::Changed(window),
        _ => return None,
    })
}

unsafe fn watch_apps_folder(hwnd: HWND) -> u32 {
    let Ok(folder) = SHGetKnownFolderIDList(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT.0 as u32, None) else { return 0 };
    let entry = SHChangeNotifyEntry { pidl: folder, fRecursive: true.into() };
    let id = SHChangeNotifyRegister(hwnd, SHCNRF_ShellLevel | SHCNRF_NewDelivery, SHCNE_ALLEVENTS.0 as i32, WM_APPS_CHANGED, 1, &entry);
    CoTaskMemFree(Some(folder as *const _));
    id
}

/// Shell objects want a single-threaded apartment. Safe to call twice.
pub fn init_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    }
}
