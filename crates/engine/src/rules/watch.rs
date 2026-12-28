//! Hears what happens in Windows. Each part is set up only while a rule needs
//! it and waits for Windows to call; nothing here looks at the keyboard.
use crate::{apps::{message_window::{MessageWindow, WinEvent}, running, watch::{AppEvent, Watcher}}, render::Poster};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use windows::{
    core::{w, GUID, PCWSTR, PWSTR},
    Win32::{
        Devices::DeviceAndDriverInstallation::*,
        Foundation::{HANDLE, HWND, LRESULT, RECT},
        Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
        NetworkManagement::IpHelper::{CancelMibChangeNotify2, NotifyNetworkConnectivityHintChange},
        Networking::WinSock::{NetworkConnectivityLevelHintInternetAccess, NL_NETWORK_CONNECTIVITY_HINT},
        System::{Com::CoTaskMemFree, Power::{RegisterPowerSettingNotification, UnregisterPowerSettingNotification, HPOWERNOTIFY}, Registry::*, SystemServices::GUID_BATTERY_PERCENTAGE_REMAINING},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};
use winthemr_theme::rules::Needs;

/// Sent to the rules part, from hooks on this thread and from others.
#[derive(Debug, Clone, PartialEq)]
pub enum News {
    Happened { event: &'static str, app: Option<String> },
    /// The window in front changed its size.
    Resized,
    Focused,
    /// The window of the game that was in front is gone.
    GameGone,
    Online(bool),
    Device(bool),
    BinChanged,
}

type Tell = Rc<dyn Fn(News)>;

#[derive(Default)]
pub struct Watch {
    apps: Option<Apps>,
    hooks: Vec<WinEvent>,
    hooked: (bool, bool),
    front: Option<Front>,
    follow_front: bool,
    network: Option<Network>,
    devices: Option<Devices>,
    bin: Option<Bin>,
    battery: Option<Battery>,
    last_focus: isize,
    follow_start: bool,
    start: Option<(HWND, [WinEvent; 2])>,
}

fn keep<T>(slot: &mut Option<T>, wanted: bool, make: impl FnOnce() -> Option<T>) { if !wanted { *slot = None; } else if slot.is_none() { *slot = make(); } }

impl Watch {
    pub fn set(&mut self, needs: &Needs, host: HWND, poster: &Poster) {
        let any = |names: &[&str]| names.iter().any(|n| needs.events.contains(*n));
        let to = poster.clone();
        let tell: Tell = Rc::new(move |n| to.to("rules", n));
        keep(&mut self.apps, needs.apps_running || any(&["appOpen", "appClose"]), || Apps::new(tell.clone()));
        let sizes = any(&["windowMinimize", "windowRestore", "windowMaximize"]);
        self.follow_front = needs.full_screen || any(&["windowMaximize", "windowRestore"]);
        let focus = self.follow_front || any(&["windowFocus", "startOpen", "startClose", "gameStart", "gameEnd"]);
        if self.hooked != (sizes, focus) {
            self.hooked = (sizes, focus);
            self.hooks.clear();
            if sizes {
                for (event, name) in [(EVENT_SYSTEM_MINIMIZESTART, "windowMinimize"), (EVENT_SYSTEM_MINIMIZEEND, "windowRestore")] {
                    let tell = tell.clone();
                    self.hooks.push(WinEvent::new(event, move |_, hwnd| tell(News::Happened { event: name, app: Some(program(hwnd)) })));
                }
            }
            if focus { let tell = tell.clone(); self.hooks.push(WinEvent::new(EVENT_SYSTEM_FOREGROUND, move |_, _| tell(News::Focused))); }
        }
        self.follow_start = any(&["startOpen", "startClose"]);
        if !self.follow_start { self.start = None; }
        if self.follow_front { if self.front.is_none() { self.follow(&tell); } } else { self.front = None; }
        keep(&mut self.network, any(&["networkOn", "networkOff"]), || Network::new(poster));
        keep(&mut self.devices, any(&["deviceOn", "deviceOff"]), || Some(Devices::new(poster)));
        keep(&mut self.bin, any(&["recycleBin"]), || Bin::new(tell.clone()));
        keep(&mut self.battery, any(&["batteryLow", "batteryFull"]), || Battery::new(host));
    }

    /// Another window is in front. True when it is an ordinary app window that
    /// was not in front before.
    pub fn focused(&mut self, poster: &Poster) -> bool {
        let to = poster.clone();
        if self.follow_front { self.follow(&(Rc::new(move |n| to.to("rules", n)) as Tell)); }
        // Start comes to the front first and shows itself a little later. When
        // it closes over an empty desktop, it stays in front and only hides.
        let front = unsafe { GetForegroundWindow() };
        if self.follow_start && self.start.as_ref().is_none_or(|s| s.0 != front) && running::is_stock_start(front) {
            let thread = unsafe { GetWindowThreadProcessId(front, None) };
            self.start = Some((front, [EVENT_OBJECT_UNCLOAKED, EVENT_OBJECT_CLOAKED].map(|event| { let to = poster.clone(); WinEvent::on_thread(event, thread, move |_, _| to.to("rules", News::Focused)) })));
        }
        let hwnd = running::foreground();
        if !running::is_app_window(HWND(hwnd as _)) { return false; }
        std::mem::replace(&mut self.last_focus, hwnd) != hwnd
    }

    /// Listens to the size of the front window only: Windows reports moves of
    /// everything on the screen, which would be far too much.
    fn follow(&mut self, tell: &Tell) {
        let hwnd = unsafe { GetForegroundWindow() };
        if self.front.as_ref().is_none_or(|f| f.hwnd != hwnd) { self.front = Front::new(hwnd, tell.clone()); }
    }

    /// `None` while nobody keeps the list; ask Windows then.
    pub fn is_running(&self, app: &str) -> Option<bool> { self.apps.as_ref().map(|a| a.has(app)) }
}

/// The program of a window as rules name it: `notepad.exe`. Store apps share
/// one host program, so they go by their package: `WindowsCalculator`.
pub fn program(hwnd: HWND) -> String {
    let path = running::program_of(hwnd);
    let file = path.rsplit('\\').next().unwrap_or("").to_string();
    if !file.is_empty() && file != "applicationframehost.exe" { return file; }
    let id = running::describe(hwnd).app;
    if id.contains('!') { id.split('_').next().unwrap_or(&id).rsplit('.').next().unwrap_or(&id).to_string() } else { file }
}

// ----------------------------------------------------------- apps and windows

struct Apps { open: Rc<RefCell<HashMap<isize, String>>>, _watcher: Watcher }
impl Apps {
    fn new(tell: Tell) -> Option<Self> {
        let open: Rc<RefCell<HashMap<isize, String>>> = Rc::new(RefCell::new(running::list().into_iter().map(|w| (w.hwnd, program(HWND(w.hwnd as _)))).collect()));
        let list = open.clone();
        let watcher = Watcher::new(move |event| match event {
            AppEvent::Opened(hwnd) => {
                let app = program(HWND(hwnd as _));
                if app.is_empty() || app == "winthemr-engine.exe" { return; }
                let first = !list.borrow().values().any(|a| *a == app);
                list.borrow_mut().insert(hwnd, app.clone());
                if first { tell(News::Happened { event: "appOpen", app: Some(app) }); }
            }
            AppEvent::Closed(hwnd) => {
                let Some(app) = list.borrow_mut().remove(&hwnd) else { return };
                if !list.borrow().values().any(|a| *a == app) { tell(News::Happened { event: "appClose", app: Some(app) }); }
            }
            _ => {}
        }).inspect_err(|e| crate::log!("rules: {}", e.message())).ok()?;
        Some(Self { open, _watcher: watcher })
    }
    fn has(&self, app: &str) -> bool { self.open.borrow().values().any(|a| winthemr_theme::rules::same_app(a, app)) }
}

struct Front { hwnd: HWND, _hook: WinEvent }
impl Front {
    fn new(hwnd: HWND, tell: Tell) -> Option<Self> {
        let thread = unsafe { GetWindowThreadProcessId(hwnd, None) };
        if hwnd.is_invalid() || thread == 0 { return None; }
        let state = move || unsafe { (IsZoomed(hwnd).as_bool(), IsIconic(hwnd).as_bool(), covers_monitor(hwnd)) };
        let was = std::cell::Cell::new(state());
        let hook = WinEvent::on_thread(EVENT_OBJECT_LOCATIONCHANGE, thread, move |_, moved| {
            if moved != hwnd { return; }
            let (before, now) = (was.get(), state());
            if before == now { return; }
            was.set(now);
            // Minimising has its own events.
            if !before.1 && !now.1 && before.0 != now.0 && !(now.2 && before.2) {
                tell(News::Happened { event: if now.0 { "windowMaximize" } else { "windowRestore" }, app: Some(program(hwnd)) });
            }
            if before.2 != now.2 { tell(News::Resized); }
        });
        Some(Self { hwnd, _hook: hook })
    }
}

fn covers_monitor(hwnd: HWND) -> bool {
    unsafe {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut r = RECT::default();
        if !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool() || GetWindowRect(hwnd, &mut r).is_err() { return false; }
        let m = info.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

/// A film, a game or a presentation fills the screen in front.
pub fn full_screen() -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.is_invalid() || !covers_monitor(front) { return false; }
    // A maximised window also reaches the edges when the taskbar hides itself,
    // but it still has its title bar.
    let style = unsafe { GetWindowLongW(front, GWL_STYLE) } as u32;
    if style & WS_CAPTION.0 == WS_CAPTION.0 && unsafe { IsZoomed(front) }.as_bool() { return false; }
    let class = crate::render::class_name(front);
    !matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "XamlExplorerHostIslandWindow") && !running::stock_start_is_open()
        && !program(front).starts_with("winthemr") && !program(front).eq_ignore_ascii_case("lockapp.exe")
}

/// Tells when a window is gone. Its program may go on for a while.
pub fn until_gone(hwnd: HWND, poster: &Poster) -> WinEvent {
    let (to, thread) = (poster.clone(), unsafe { GetWindowThreadProcessId(hwnd, None) });
    WinEvent::on_thread(EVENT_OBJECT_DESTROY, thread, move |_, gone| if gone == hwnd { to.to("rules", News::GameGone); })
}

/// Windows keeps its own list of the games it has recognised on this PC.
pub fn is_game(hwnd: HWND) -> bool {
    let path = running::program_of(hwnd);
    if path.is_empty() || path.contains("\\windows\\") { return false; }
    if unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN) { return true; }
    unsafe {
        let mut children = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!("System\\GameConfigStore\\Children"), None, KEY_READ, &mut children).is_err() { return false; }
        let mut found = false;
        for i in 0.. {
            let (mut name, mut len) = ([0u16; 128], 128);
            if RegEnumKeyExW(children, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None).is_err() { break; }
            let (mut value, mut size) = ([0u16; 600], 1200);
            if RegGetValueW(children, PCWSTR(name.as_ptr()), w!("MatchedExeFullPath"), RRF_RT_REG_SZ, None, Some(value.as_mut_ptr().cast()), Some(&mut size)).is_ok() {
                let end = value.iter().position(|c| *c == 0).unwrap_or(value.len());
                if String::from_utf16_lossy(&value[..end]).to_lowercase() == path { found = true; break; }
            }
        }
        let _ = RegCloseKey(children);
        found
    }
}

// ------------------------------------------------------------------- hardware

struct Network { handle: HANDLE, poster: *mut Poster }
impl Network {
    fn new(poster: &Poster) -> Option<Self> {
        unsafe extern "system" fn changed(context: *const core::ffi::c_void, hint: NL_NETWORK_CONNECTIVITY_HINT) {
            (*context.cast::<Poster>()).to("rules", News::Online(hint.ConnectivityLevel == NetworkConnectivityLevelHintInternetAccess));
        }
        let poster = Box::into_raw(Box::new(poster.clone()));
        let mut handle = HANDLE::default();
        // The first call comes at once and says how things are.
        let result = unsafe { NotifyNetworkConnectivityHintChange(Some(changed), Some(poster.cast_const().cast()), 1, &mut handle) };
        if result.is_err() { crate::log!("rules: no network events ({result:?})"); unsafe { drop(Box::from_raw(poster)); } return None; }
        Some(Self { handle, poster })
    }
}
/// Cancelling waits for a call that is under way, so the poster is free then.
impl Drop for Network { fn drop(&mut self) { unsafe { let _ = CancelMibChangeNotify2(self.handle); drop(Box::from_raw(self.poster)); } } }

const USB_DEVICE: GUID = GUID::from_u128(0xa5dcbf10_6530_11d2_901f_00c04fb951ed);
const VOLUME: GUID = GUID::from_u128(0x53f5630d_b6bf_11d0_94f2_00a0c91efb8b);

struct Devices { handles: Vec<HCMNOTIFICATION>, poster: *mut Poster }
impl Devices {
    fn new(poster: &Poster) -> Self {
        unsafe extern "system" fn changed(_: HCMNOTIFICATION, context: *const core::ffi::c_void, action: CM_NOTIFY_ACTION, _: *const CM_NOTIFY_EVENT_DATA, _: u32) -> u32 {
            let on = match action { CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL => true, CM_NOTIFY_ACTION_DEVICEINTERFACEREMOVAL => false, _ => return 0 };
            (*context.cast::<Poster>()).to("rules", News::Device(on));
            0
        }
        let poster = Box::into_raw(Box::new(poster.clone()));
        let handles = [USB_DEVICE, VOLUME].into_iter().filter_map(|class| unsafe {
            let mut filter = CM_NOTIFY_FILTER { cbSize: size_of::<CM_NOTIFY_FILTER>() as u32, FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE, ..Default::default() };
            filter.u.DeviceInterface.ClassGuid = class;
            let mut handle = HCMNOTIFICATION::default();
            (CM_Register_Notification(&filter, Some(poster.cast_const().cast()), Some(changed), &mut handle) == CR_SUCCESS).then_some(handle)
        }).collect();
        Self { handles, poster }
    }
}
impl Drop for Devices { fn drop(&mut self) { unsafe { for h in self.handles.drain(..) { let _ = CM_Unregister_Notification(h); } drop(Box::from_raw(self.poster)); } } }

struct Bin { window: MessageWindow, id: u32 }
impl Bin {
    fn new(tell: Tell) -> Option<Self> {
        const CHANGED: u32 = WM_APP + 2;
        const SETTLED: usize = 1;
        unsafe {
            let window = MessageWindow::new(move |hwnd, msg, w, _| match msg {
                // Emptying reports every single file.
                CHANGED => { SetTimer(Some(hwnd), SETTLED, 300, None); Some(LRESULT(0)) }
                WM_TIMER if w.0 == SETTLED => { let _ = KillTimer(Some(hwnd), SETTLED); tell(News::BinChanged); Some(LRESULT(0)) }
                _ => None,
            }).ok()?;
            let folder = SHGetKnownFolderIDList(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT.0 as u32, None).ok()?;
            let entry = SHChangeNotifyEntry { pidl: folder, fRecursive: true.into() };
            let id = SHChangeNotifyRegister(window.0, SHCNRF_ShellLevel | SHCNRF_InterruptLevel | SHCNRF_NewDelivery, SHCNE_ALLEVENTS.0 as i32, CHANGED, 1, &entry);
            CoTaskMemFree(Some(folder.cast_const().cast()));
            (id != 0).then_some(Self { window, id })
        }
    }
}
impl Drop for Bin { fn drop(&mut self) { unsafe { let _ = SHChangeNotifyDeregister(self.id); } let _ = self.window.0; } }

/// How many things are in the Recycle Bin, on all drives.
pub fn bin_count() -> Option<i64> {
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.ok()?;
    Some(info.i64NumItems)
}

/// Makes Windows send `PowerChanged` for every percent, too.
struct Battery(HPOWERNOTIFY);
impl Battery { fn new(host: HWND) -> Option<Self> { unsafe { RegisterPowerSettingNotification(HANDLE(host.0), &GUID_BATTERY_PERCENTAGE_REMAINING, DEVICE_NOTIFY_WINDOW_HANDLE) }.ok().map(Self) } }
impl Drop for Battery { fn drop(&mut self) { unsafe { let _ = UnregisterPowerSettingNotification(self.0); } } }

