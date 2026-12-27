//! A small append-only log. Logging never makes setup fail.
use std::{fs, io::Write, path::PathBuf, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn open(path: PathBuf) {
    if let Some(dir) = path.parent() { let _ = fs::create_dir_all(dir); }
    // Old runs are rarely interesting; keep the file from growing for ever.
    if fs::metadata(&path).is_ok_and(|m| m.len() > 512 * 1024) { let _ = fs::remove_file(&path); }
    *FILE.lock().unwrap() = Some(path);
}

pub fn close() -> Option<PathBuf> { FILE.lock().unwrap().take() }
pub fn path() -> Option<PathBuf> { FILE.lock().unwrap().clone() }

pub fn line(text: impl AsRef<str>) {
    let Some(path) = path() else { return };
    let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) else { return };
    let _ = writeln!(file, "{} {}", clock(), text.as_ref());
}

/// UTC time as `2026-01-31 12:00:00`.
fn clock() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, m, d) = date(secs);
    let s = secs % 86_400;
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// Year, month and day of a Unix time (Howard Hinnant's civil-from-days formula).
pub fn date(secs: u64) -> (u64, u64, u64) {
    let z = secs / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + u64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn dates_are_right() {
        assert_eq!(super::date(0), (1970, 1, 1));
        assert_eq!(super::date(951_782_400), (2000, 2, 29));
        assert_eq!(super::date(1_798_329_600), (2026, 12, 27));
    }
}
