//! One hidden window that hears what happens in Windows: Explorer restarts,
//! screens, power, session lock, focus changes, hotkeys and the tray icon.
use super::window::class_name;
use anyhow::Result;
use std::{cell::{Cell, RefCell}, collections::VecDeque, sync::atomic::{AtomicU32, Ordering}};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Power::*, RemoteDesktop::*, SystemServices::*},
        UI::{Accessibility::{SetWinEventHook, HWINEVENTHOOK}, WindowsAndMessaging::*},
    },
};

#[derive(Debug, Clone, PartialEq)]
pub enum SystemEvent {
    /// Explorer started again; anything attached to it is gone.
    ExplorerRestarted,
    /// Screens, their scale or the taskbar area changed. `apply` follows.
    DisplaysChanged,
    /// Plugged in, on battery, or battery saver switched.
    PowerChanged,
    DisplayOff(bool),
    Locked(bool),
    /// The PC is about to sleep; there are about two seconds.
    Sleeping,
    Awake,
    /// Somebody set the clock or the time zone.
    ClockChanged,
    /// Another window has focus, or one was moved, minimised or restored.
    ForegroundChanged,
    /// Accent colour or light/dark mode changed in Windows.
    ColorsChanged,
    Hotkey(i32),
    Tray { message: u32, x: i32, y: i32 },
    /// The computer is shutting down or the user signs out.
    SessionEnding,
    Timer(usize),
}

pub const TRAY_MESSAGE: u32 = WM_APP + 1;
/// From the watchdog: this thread still handles messages if it gets here.
pub const ARE_YOU_THERE: u32 = WM_APP + 77;
pub static UNANSWERED: AtomicU32 = AtomicU32::new(0);
pub const WINDOW_CLASS: PCWSTR = w!("WinThemrHost");
/// Display changes arrive in bursts; wait until they stop.
const DISPLAY_TIMER: usize = 1;

thread_local! {
    static QUEUE: RefCell<VecDeque<SystemEvent>> = RefCell::default();
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}
fn push(event: SystemEvent) {
    QUEUE.with_borrow_mut(|q| if q.back() != Some(&event) { q.push_back(event) });
}
pub(super) fn next_event() -> Option<SystemEvent> { QUEUE.with_borrow_mut(|q| q.pop_front()) }

pub(super) fn create() -> Result<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), hInstance: instance, lpszClassName: WINDOW_CLASS, ..Default::default() };
        if RegisterClassExW(&class) == 0 { return Err(windows::core::Error::from_thread().into()); }
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        // A real top-level window: message-only windows do not hear broadcasts.
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, WINDOW_CLASS, w!("WinThemr"), WS_POPUP, 0, 0, 0, 0, None, None, Some(instance), None)?;
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        for setting in [&GUID_CONSOLE_DISPLAY_STATE, &GUID_POWER_SAVING_STATUS] {
            let _ = RegisterPowerSettingNotification(HANDLE(hwnd.0), setting, DEVICE_NOTIFY_WINDOW_HANDLE);
        }
        for (from, to) in [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND)] {
            let _ = SetWinEventHook(from, to, None, Some(focus_changed), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        }
        Ok(hwnd)
    }
}

unsafe extern "system" fn focus_changed(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) { push(SystemEvent::ForegroundChanged); }

pub fn desktop_has_focus() -> bool { matches!(class_name(unsafe { GetForegroundWindow() }).as_str(), "WorkerW" | "Progman") }

extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_DISPLAYCHANGE | WM_DPICHANGED => { SetTimer(Some(hwnd), DISPLAY_TIMER, 400, None); }
            WM_SETTINGCHANGE => {
                let area = if lp.0 == 0 { String::new() } else { PCWSTR(lp.0 as _).to_string().unwrap_or_default() };
                if wp.0 as u32 == SPI_SETWORKAREA.0 { SetTimer(Some(hwnd), DISPLAY_TIMER, 400, None); }
                if area == "ImmersiveColorSet" { push(SystemEvent::ColorsChanged); }
            }
            WM_TIMER => {
                let _ = KillTimer(Some(hwnd), wp.0);
                push(if wp.0 == DISPLAY_TIMER { SystemEvent::DisplaysChanged } else { SystemEvent::Timer(wp.0) });
            }
            WM_TIMECHANGE => push(SystemEvent::ClockChanged),
            WM_HOTKEY => push(SystemEvent::Hotkey(wp.0 as i32)),
            ARE_YOU_THERE => UNANSWERED.store(0, Ordering::Relaxed),
            WM_WTSSESSION_CHANGE => match wp.0 as u32 {
                WTS_SESSION_LOCK => push(SystemEvent::Locked(true)),
                WTS_SESSION_UNLOCK => push(SystemEvent::Locked(false)),
                _ => {}
            },
            WM_POWERBROADCAST => {
                match wp.0 as u32 {
                    PBT_POWERSETTINGCHANGE => {
                        let setting = &*(lp.0 as *const POWERBROADCAST_SETTING);
                        if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE { push(SystemEvent::DisplayOff(setting.Data[0] == 0)); }
                        else { push(SystemEvent::PowerChanged); }
                    }
                    PBT_APMPOWERSTATUSCHANGE => push(SystemEvent::PowerChanged),
                    PBT_APMSUSPEND => push(SystemEvent::Sleeping),
                    PBT_APMRESUMEAUTOMATIC => push(SystemEvent::Awake),
                    _ => {}
                }
                return LRESULT(1);
            }
            WM_QUERYENDSESSION => return LRESULT(1),
            WM_ENDSESSION if wp.0 != 0 => push(SystemEvent::SessionEnding),
            TRAY_MESSAGE => push(SystemEvent::Tray { message: (lp.0 & 0xffff) as u32, x: i32::from(wp.0 as i16), y: i32::from((wp.0 >> 16) as i16) }),
            m if m == TASKBAR_CREATED.get() && m != 0 => push(SystemEvent::ExplorerRestarted),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    LRESULT(0)
}
