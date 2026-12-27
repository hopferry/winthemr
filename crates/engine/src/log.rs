//! `log!` writes a line to `logs\engine.log` (kept under 512 KB) and stderr.
use std::{fs, io::Write, path::PathBuf, sync::{Mutex, OnceLock}};

static FILE: OnceLock<Mutex<Option<fs::File>>> = OnceLock::new();

fn open() -> Option<fs::File> {
    let dir: PathBuf = winthemr_system::data_dir().join("logs");
    fs::create_dir_all(&dir).ok()?;
    let path = dir.join("engine.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > 512 << 10) { let _ = fs::rename(&path, dir.join("engine.old.log")); }
    fs::OpenOptions::new().create(true).append(true).open(path).ok()
}

pub fn write(text: std::fmt::Arguments) {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let line = format!("{seconds} {text}\n");
    let _ = std::io::stderr().write_all(line.as_bytes());
    if let Ok(mut file) = FILE.get_or_init(|| Mutex::new(open())).lock() { if let Some(f) = file.as_mut() { let _ = f.write_all(line.as_bytes()); } }
}

#[macro_export]
macro_rules! log { ($($arg:tt)*) => { $crate::log::write(format_args!($($arg)*)) } }
