//! Opening things through the shell. Targets are opened, never given
//! arguments, so a theme cannot smuggle a command line in.
use super::icon::shell_name;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_ASYNCOK, SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Opens an app id, file, folder, `shell:` name or web address. Runs on its own
/// short-lived thread because the shell can take a while to answer.
pub fn open(target: &str) {
    spawn(target.to_string(), false);
}

/// The same, after Windows asks for administrator rights.
pub fn open_as_admin(target: &str) {
    spawn(target.to_string(), true);
}

fn spawn(target: String, admin: bool) {
    std::thread::spawn(move || {
        super::watch::init_com();
        if let Err(e) = open_now(&target, admin) {
            eprintln!("Could not open {target}: {e}");
        }
    });
}

fn open_now(target: &str, admin: bool) -> windows::core::Result<()> {
    let file = HSTRING::from(expand(target));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_ASYNCOK | SEE_MASK_FLAG_NO_UI,
        lpVerb: if admin { w!("runas") } else { PCWSTR::null() },
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }
}

/// Plain program names such as `notepad.exe` and settings links stay as they
/// are; anything that looks like an app id goes through the apps folder.
fn expand(target: &str) -> String {
    let is_app_id = target.contains('!') && !target.contains(['\\', '/', ':']);
    if is_app_id || target.starts_with('{') {
        shell_name(target)
    } else {
        target.to_string()
    }
}

/// How an installed app is written in a theme.
pub fn app_target(id: &str) -> String {
    format!("shell:AppsFolder\\{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_app_ids_are_rewritten() {
        assert_eq!(expand("Contoso.App!Main"), "shell:AppsFolder\\Contoso.App!Main");
        for same in ["notepad.exe", "ms-settings:display", "https://example.com/!", "C:\\a!b.txt"] {
            assert_eq!(expand(same), same);
        }
    }
}
