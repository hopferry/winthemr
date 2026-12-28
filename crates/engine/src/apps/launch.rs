//! Opening things through the shell. Targets are opened, never given
//! arguments, so a theme cannot smuggle a command line in.
use super::icon::shell_name;
use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::UI::Shell::{AssocQueryStringW, ShellExecuteExW, ASSOCF_NONE, ASSOCSTR_EXECUTABLE, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Stands for the browser the person chose in Windows, opened as it starts.
pub const BROWSER: &str = "browser:";

/// The program behind [`BROWSER`].
pub fn browser() -> Option<String> {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    let path_out = Some(PWSTR(path.as_mut_ptr()));
    unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, w!("http"), w!("open"), path_out, &mut len) }.ok().ok()?;
    let path = String::from_utf16_lossy(&path[..(len as usize).saturating_sub(1)]);
    std::path::Path::new(&path).is_file().then_some(path)
}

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
            crate::log!("could not open {target}: {e}");
        }
    });
}

fn open_now(target: &str, admin: bool) -> windows::core::Result<()> {
    let file = HSTRING::from(expand(target));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Our thread ends right after this, so Windows must finish before it
        // returns; otherwise the launch is lost now and then.
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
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
    if target.eq_ignore_ascii_case(BROWSER) {
        // Every PC has a handler for web addresses, even if not a program.
        return browser().unwrap_or_else(|| "https:".into());
    }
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
    fn knows_the_browser() {
        let program = browser().unwrap().to_lowercase();
        assert!(program.ends_with(".exe"), "{program}");
        assert_eq!(expand("browser:").to_lowercase(), program);
    }

    #[test]
    fn only_app_ids_are_rewritten() {
        assert_eq!(expand("Contoso.App!Main"), "shell:AppsFolder\\Contoso.App!Main");
        for same in ["notepad.exe", "ms-settings:display", "https://example.com/!", "C:\\a!b.txt"] {
            assert_eq!(expand(same), same);
        }
    }
}
