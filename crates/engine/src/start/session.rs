//! The user's name and picture, and the power choices.
use windows::core::{w, Result, HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Power::{GetPwrCapabilities, SetSuspendState, SYSTEM_POWER_CAPABILITIES};
use windows::Win32::System::Shutdown::{
    ExitWindowsEx, LockWorkStation, EWX_HYBRID_SHUTDOWN, EWX_LOGOFF, EWX_POWEROFF, EWX_REBOOT, EXIT_WINDOWS_FLAGS,
    SHTDN_REASON_FLAG_PLANNED, SHTDN_REASON_MAJOR_OTHER,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::WindowsProgramming::GetUserNameW;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    Lock,
    SignOut,
    Sleep,
    Restart,
    ShutDown,
}

impl Power {
    pub const ALL: [Power; 5] = [Power::Lock, Power::SignOut, Power::Sleep, Power::Restart, Power::ShutDown];

    pub fn label(self) -> &'static str {
        match self {
            Power::Lock => "Lock",
            Power::SignOut => "Sign out",
            Power::Sleep => "Sleep",
            Power::Restart => "Restart",
            Power::ShutDown => "Shut down",
        }
    }

    /// Segoe Fluent Icons.
    pub fn glyph(self) -> &'static str {
        match self {
            Power::Lock => "E72E",
            Power::SignOut => "F3B1",
            Power::Sleep => "E708",
            Power::Restart => "E777",
            Power::ShutDown => "E7E8",
        }
    }

    /// These close every app, so they need a second press.
    pub fn needs_confirm(self) -> bool {
        matches!(self, Power::SignOut | Power::Restart | Power::ShutDown)
    }

    pub fn is_available(self) -> bool {
        let mut can = SYSTEM_POWER_CAPABILITIES::default();
        self != Power::Sleep || unsafe { GetPwrCapabilities(&mut can) } != 0 && can.SystemS1 | can.SystemS3 | can.AoAc != 0
    }

    /// Never forced: apps with unsaved work can still ask or refuse.
    pub fn run(self) -> Result<()> {
        unsafe {
            match self {
                Power::Lock => LockWorkStation(),
                Power::Sleep => {
                    // Returns after waking up, so it gets its own thread.
                    std::thread::spawn(|| SetSuspendState(0, 0, 0));
                    Ok(())
                }
                Power::SignOut => exit(EWX_LOGOFF),
                Power::Restart => exit(EWX_REBOOT),
                Power::ShutDown => exit(EWX_POWEROFF | EWX_HYBRID_SHUTDOWN),
            }
        }
    }
}

unsafe fn exit(how: EXIT_WINDOWS_FLAGS) -> Result<()> {
    allow_shutdown()?;
    ExitWindowsEx(how, SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_FLAG_PLANNED)
}

unsafe fn allow_shutdown() -> Result<()> {
    let mut token = HANDLE::default();
    OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token)?;
    let mut id = LUID::default();
    let result = LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut id).and_then(|_| {
        let wanted = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: id, Attributes: SE_PRIVILEGE_ENABLED }] };
        AdjustTokenPrivileges(token, false, Some(&wanted), 0, None, None)
    });
    let _ = CloseHandle(token);
    result
}

/// The friendly name when the account has one, otherwise the account name.
pub fn user_name() -> String {
    let mut text = [0u16; 256];
    let mut len = text.len() as u32;
    unsafe {
        if GetUserNameExW(NameDisplay, Some(PWSTR(text.as_mut_ptr())), &mut len) != 0 && len > 0 {
            return String::from_utf16_lossy(&text[..len as usize]);
        }
        len = text.len() as u32;
        match GetUserNameW(Some(PWSTR(text.as_mut_ptr())), &mut len) {
            Ok(()) => String::from_utf16_lossy(&text[..len.saturating_sub(1) as usize]),
            Err(_) => String::new(),
        }
    }
}

/// The account picture file, when the user has set one.
pub fn user_picture() -> Option<std::path::PathBuf> {
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let key = HSTRING::from(format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AccountPicture\\Users\\{}", user_sid()?));
    let mut path = [0u16; 512];
    let mut bytes = (path.len() * 2) as u32;
    unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &key, w!("Image192"), RRF_RT_REG_SZ, None, Some(path.as_mut_ptr().cast()), Some(&mut bytes)) }.ok().ok()?;
    let len = (bytes as usize / 2).saturating_sub(1);
    let path = std::path::PathBuf::from(String::from_utf16_lossy(&path[..len]));
    path.exists().then_some(path)
}

fn user_sid() -> Option<String> {
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_USER};
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut buffer = [0u64; 16]; // aligned for TOKEN_USER
        let mut len = 0;
        let read = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), size_of_val(&buffer) as u32, &mut len);
        let _ = CloseHandle(token);
        read.ok()?;
        let user = &*(buffer.as_ptr() as *const TOKEN_USER);
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text).ok()?;
        let sid = text.to_string().ok();
        windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(text.0.cast())));
        sid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_who_is_here() {
        assert!(!user_name().is_empty());
        assert!(user_sid().unwrap().starts_with("S-1-5-"));
    }

    #[test]
    fn closing_apps_needs_a_second_press() {
        let asks: Vec<_> = Power::ALL.into_iter().filter(|p| p.needs_confirm()).collect();
        assert_eq!(asks, [Power::SignOut, Power::Restart, Power::ShutDown]);
    }
}
