//! WinThemr's own folder and safe file writes.
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// `%LOCALAPPDATA%\WinThemr`, or `WINTHEMR_DATA` when set (tests).
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("WINTHEMR_DATA").filter(|v| !v.is_empty()) {
        return dir.into();
    }
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("WinThemr")
}

pub(crate) fn restore_dir() -> PathBuf {
    data_dir().join("restore")
}

/// Writes next to the target and renames, so a crash leaves either the old or
/// the new file, never half of one.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::other("no parent folder"))?;
    std::fs::create_dir_all(dir)?;
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let tmp = dir.join(name);
    let result = (|| {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Names files after their content (FNV-1a). Not for security.
pub(crate) fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}
