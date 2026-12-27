//! Recently used files, from the shortcuts Windows keeps in the Recent folder.
use super::installed::take_string;
use std::time::SystemTime;
use windows::core::w;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::Shell::{FOLDERID_Recent, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recent {
    pub name: String,
    /// The shortcut itself; opening it opens the file.
    pub target: String,
}

/// The newest `max` files, without folders and web pages. Empty when the user
/// switched "Show recently opened items" off in Windows.
pub fn list(max: usize) -> Vec<Recent> {
    if !is_allowed() {
        return vec![];
    }
    let Ok(folder) = (unsafe { SHGetKnownFolderPath(&FOLDERID_Recent, KF_FLAG_DEFAULT, None).map(|p| take_string(p)) }) else {
        return vec![];
    };
    let mut links: Vec<(SystemTime, Recent)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let file = entry.file_name().into_string().ok()?;
            let name = document_name(&file)?.to_string();
            let time = entry.metadata().ok()?.modified().ok()?;
            Some((time, Recent { name, target: entry.path().to_string_lossy().into_owned() }))
        })
        .collect();
    links.sort_by(|a, b| b.0.cmp(&a.0));
    links.truncate(max);
    links.into_iter().map(|(_, r)| r).collect()
}

fn is_allowed() -> bool {
    let (mut on, mut size) = (1u32, 4u32);
    unsafe {
        let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced");
        let _ = RegGetValueW(HKEY_CURRENT_USER, key, w!("Start_TrackDocs"), RRF_RT_REG_DWORD, None, Some(&mut on as *mut _ as *mut _), Some(&mut size));
    }
    on != 0
}

/// `report.docx.lnk` is a document; `Pictures.lnk` is a folder.
fn document_name(file: &str) -> Option<&str> {
    let name = file.strip_suffix(".lnk").or_else(|| file.strip_suffix(".LNK"))?;
    let (stem, ext) = name.rsplit_once('.')?;
    (!stem.is_empty() && (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric())).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_documents_only() {
        assert_eq!(document_name("report.docx.lnk"), Some("report.docx"));
        assert_eq!(document_name("Pictures.lnk"), None);
        assert_eq!(document_name("desktop.ini"), None);
        assert_eq!(document_name("ms-gamingoverlay--.. .lnk"), None);
    }
}
