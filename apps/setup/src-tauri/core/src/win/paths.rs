//! Folders of the current user, asked from Windows because they can be moved.
use std::path::{Path, PathBuf};
use windows::{core::GUID, Win32::{System::Com::CoTaskMemFree, UI::Shell::{SHGetKnownFolderPath, FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, KF_FLAG_DEFAULT}}};

fn known(id: &GUID) -> Option<PathBuf> {
    // SAFETY: Windows returns a string that we copy and then free, also on failure.
    unsafe {
        let text = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = text.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(text.0 as _));
        path
    }
}

pub fn local_app_data() -> PathBuf {
    known(&FOLDERID_LocalAppData).or_else(|| std::env::var_os("LOCALAPPDATA").map(Into::into)).expect("Windows has no local app data folder")
}
pub fn default_program_dir() -> PathBuf { local_app_data().join("Programs").join("WinThemr") }
pub fn data_dir() -> PathBuf {
    std::env::var_os("WINTHEMR_DATA").filter(|v| !v.is_empty()).map_or_else(|| local_app_data().join("WinThemr"), Into::into)
}
pub fn start_menu_shortcut() -> Option<PathBuf> { known(&FOLDERID_Programs).map(|p| p.join("WinThemr.lnk")) }
pub fn desktop_shortcut() -> Option<PathBuf> { known(&FOLDERID_Desktop).map(|p| p.join("WinThemr.lnk")) }

/// Compares paths the way Windows does: case and slashes don't matter.
pub fn same(a: &Path, b: &Path) -> bool { normal(a) == normal(b) }
pub fn is_inside(path: &Path, dir: &Path) -> bool { normal(path).starts_with(&format!("{}\\", normal(dir))) }
fn normal(p: &Path) -> String {
    let p = std::path::absolute(p).unwrap_or_else(|_| p.into());
    p.to_string_lossy().trim_start_matches(r"\\?\").trim_end_matches('\\').to_lowercase()
}
