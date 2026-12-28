//! Running windows the way a taskbar sees them, grouped by app.
use super::installed::{take_string, App};
use windows::core::{BOOL, GUID, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SetForegroundWindow, ShowWindowAsync,
    GWL_EXSTYLE, GW_OWNER, SC_CLOSE, SW_MINIMIZE, SW_RESTORE, WM_SYSCOMMAND, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

/// System.AppUserModel.ID
const APP_ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid: 5 };
/// File Explorer windows do not name their app.
const EXPLORER_ID: &str = "Microsoft.Windows.Explorer";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub hwnd: isize,
    pub title: String,
    /// App id when the window names one, otherwise the program path.
    pub app: String,
    /// Lowercase program path; empty when Windows will not tell (elevated).
    pub exe: String,
}

impl Window {
    /// Whether this window belongs to a pinned or installed app.
    pub fn belongs_to(&self, id: &str, exe: Option<&str>) -> bool {
        self.app.eq_ignore_ascii_case(id) || exe.is_some_and(|e| !self.exe.is_empty() && self.exe == e)
    }

    pub fn app_of<'a>(&self, apps: &'a [App]) -> Option<&'a App> {
        apps.iter()
            .find(|a| self.app.eq_ignore_ascii_case(&a.id))
            .or_else(|| apps.iter().find(|a| self.belongs_to(&a.id, a.exe.as_deref())))
    }
}

/// Every window that deserves a place in a taskbar, front to back.
pub fn list() -> Vec<Window> {
    unsafe extern "system" fn add(hwnd: HWND, found: LPARAM) -> BOOL {
        if is_app_window(hwnd) {
            (*(found.0 as *mut Vec<HWND>)).push(hwnd);
        }
        true.into()
    }
    let mut found: Vec<HWND> = vec![];
    unsafe {
        let _ = EnumWindows(Some(add), LPARAM(&mut found as *mut _ as isize));
    }
    // Asked afterwards: these calls can reach into other processes.
    found.into_iter().map(describe).collect()
}

pub fn is_app_window(hwnd: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || GetWindowTextLengthW(hwnd) == 0 {
            return false;
        }
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let forced = style & WS_EX_APPWINDOW.0 != 0;
        let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid());
        let quiet = style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0;
        (forced || !(owned || quiet)) && !is_cloaked(hwnd)
    }
}

/// Suspended Store apps and windows on other virtual desktops are "visible"
/// but cloaked.
pub fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
    }
    cloaked != 0
}

pub fn describe(hwnd: HWND) -> Window {
    let exe = program_of(hwnd);
    let app = window_app_id(hwnd).unwrap_or_else(|| {
        if exe.ends_with("\\explorer.exe") { EXPLORER_ID.into() } else { exe.clone() }
    });
    Window { hwnd: hwnd.0 as isize, title: title(hwnd), app, exe }
}

pub fn title(hwnd: HWND) -> String {
    let mut text = [0u16; 256];
    let len = unsafe { GetWindowTextW(hwnd, &mut text) };
    String::from_utf16_lossy(&text[..len as usize])
}

fn window_app_id(hwnd: HWND) -> Option<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd).ok()?;
        let value = store.GetValue(&APP_ID).ok()?;
        let id = take_string(PropVariantToStringAlloc(&value).ok()?);
        (!id.is_empty()).then_some(id)
    }
}

/// Lowercase path of the program that owns a window.
pub fn program_of(hwnd: HWND) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        if ok.is_ok() { String::from_utf16_lossy(&path[..len as usize]).to_lowercase() } else { String::new() }
    }
}

pub fn focus(hwnd: isize) {
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindowAsync(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

pub fn minimise(hwnd: isize) {
    unsafe {
        let _ = ShowWindowAsync(HWND(hwnd as *mut _), SW_MINIMIZE);
    }
}

/// Asks nicely, so the app can offer to save.
pub fn close(hwnd: isize) {
    unsafe {
        let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0));
    }
}

/// What a click on an app's icon does: focus it, minimise it when it is
/// already in front, or step through its windows. `front` is the window that
/// had focus before the click.
pub fn cycle(windows: &[isize], front: isize) {
    match windows.iter().position(|w| *w == front) {
        _ if windows.is_empty() => {}
        Some(_) if windows.len() == 1 => minimise(front),
        Some(at) => focus(windows[(at + 1) % windows.len()]),
        None => focus(windows[0]),
    }
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// The Windows Start menu or search has the focus.
pub fn stock_start_is_open() -> bool {
    let front = unsafe { GetForegroundWindow() };
    is_stock_start(front) && !is_cloaked(front)
}
/// Start or Search, shown or hidden.
pub fn is_stock_start(hwnd: HWND) -> bool {
    let program = program_of(hwnd);
    ["\\startmenuexperiencehost.exe", "\\searchhost.exe"].iter().any(|p| program.ends_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_windows_to_apps() {
        let apps = [
            App { id: "Contoso.Notes_1!App".into(), name: "Notes".into(), exe: None },
            App { id: "{GUID}\\ed.exe".into(), name: "Ed".into(), exe: Some("c:\\ed.exe".into()) },
        ];
        let window = |app: &str, exe: &str| Window { hwnd: 1, title: "t".into(), app: app.into(), exe: exe.into() };
        assert_eq!(window("contoso.notes_1!app", "").app_of(&apps).unwrap().name, "Notes");
        assert_eq!(window("c:\\ed.exe", "c:\\ed.exe").app_of(&apps).unwrap().name, "Ed");
        assert!(window("c:\\other.exe", "").app_of(&apps).is_none());
    }
}
