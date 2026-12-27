//! Things that can only be deleted after setup has closed.
use super::process;
use std::{fs, path::{Path, PathBuf}, sync::Mutex};

static FOLDERS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// This run's own temporary folder; it is deleted after setup closes.
pub fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("WinThemr-Setup-{}", std::process::id()));
    later(&dir);
    dir
}

/// Deletes a folder that is still in use as soon as setup has closed.
pub fn later(dir: &Path) {
    let mut folders = FOLDERS.lock().unwrap();
    if !folders.iter().any(|f| f == dir) { folders.push(dir.into()); }
}

/// Moves a file or folder that is in use to the temporary folder, or, if that
/// is on another drive, to a new folder next to the program folder.
pub fn move_away(path: &Path) -> bool {
    let beside = path.parent().and_then(Path::parent).map(|p| p.join(format!(".WinThemr-removed-{}", std::process::id())));
    for folder in [Some(scratch()), beside].into_iter().flatten() {
        if fs::create_dir_all(&folder).is_err() { continue; }
        let number = fs::read_dir(&folder).map_or(0, |d| d.count());
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if fs::rename(path, folder.join(format!("{number}-{name}"))).is_ok() { later(&folder); return true; }
        let _ = fs::remove_dir(&folder);
    }
    false
}

/// Call this last: setup must end soon afterwards.
pub fn after_exit() {
    for folder in FOLDERS.lock().unwrap().drain(..) {
        if folder.exists() && fs::remove_dir_all(&folder).is_err() { process::delete_after_exit(&folder); }
    }
}
