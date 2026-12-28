//! Shortcut files on the desktop.
use crate::slot::Data;
use anyhow::Context;
use std::io::ErrorKind;
use std::path::PathBuf;
use windows::core::{GUID, HSTRING};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{SHChangeNotify, SHGetKnownFolderPath, KF_FLAG_DEFAULT, SHCNE_UPDATEITEM, SHCNF_FLUSH, SHCNF_PATHW};

/// Real shortcuts take a few kilobytes.
const LARGEST: u64 = 64 * 1024;

pub fn shortcuts(folder: &GUID) -> Vec<String> {
    let files = known_folder(folder).and_then(|f| std::fs::read_dir(f).ok()).into_iter().flatten().flatten();
    let is_shortcut = |p: &PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url"));
    let mut paths: Vec<String> = files
        .filter(|f| f.metadata().is_ok_and(|m| m.is_file() && m.len() <= LARGEST))
        .filter_map(|f| Some(f.path()).filter(is_shortcut)?.to_str().map(String::from))
        .collect();
    paths.sort();
    paths
}

/// Where it really is: people and OneDrive move it.
fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: the string is copied and then freed once.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0 as *const _));
        text.ok().map(PathBuf::from)
    }
}

pub fn read(path: &str) -> anyhow::Result<Option<Data>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(Data::bytes(&bytes))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Writes into the file itself: Explorer would take a new one for another icon
/// and lose its place on the desktop.
pub fn write(path: &str, value: &Data) -> anyhow::Result<()> {
    let bytes = value.as_bytes().context("not a file")?;
    let changed = std::fs::metadata(path)?.modified()?;
    std::fs::write(path, bytes)?;
    // The date is the user's, not ours; a desktop can be sorted by it.
    let _ = std::fs::File::options().write(true).open(path).and_then(|f| f.set_modified(changed));
    let name = HSTRING::from(path);
    // SAFETY: the path lives through the call, which waits because of FLUSH.
    unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSH, Some(name.as_ptr().cast()), None) };
    Ok(())
}
