//! What is pinned to Windows' own taskbar. Explorer keeps a shortcut for each
//! program there; Store apps have none, but their id says enough.
use std::{path::PathBuf, time::Duration};
use windows::core::HSTRING;
use windows::Win32::{
    Foundation::WAIT_OBJECT_0,
    Storage::FileSystem::{FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_FILE_NAME},
    System::Threading::{WaitForSingleObject, INFINITE},
};

pub struct Pin {
    /// As the taskbar shows it.
    pub name: String,
    /// What it starts, under all its names.
    pub starts: Vec<String>,
}

fn folder() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"))
}

pub fn list() -> Vec<Pin> {
    /// Real shortcuts take a few kilobytes.
    const LARGEST: u64 = 64 * 1024;
    let files = folder().and_then(|f| std::fs::read_dir(f).ok()).into_iter().flatten().flatten();
    let pins = files.filter(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) && f.metadata().is_ok_and(|m| m.len() <= LARGEST));
    let mut pins: Vec<Pin> = pins
        .filter_map(|f| Some(Pin { name: f.path().file_stem()?.to_str()?.to_string(), starts: winthemr_system::shortcut::starts(&std::fs::read(f.path()).ok()?) }))
        .collect();
    pins.sort_by(|a, b| a.name.cmp(&b.name));
    pins
}

/// Runs `changed` a moment after something was pinned or unpinned, as long as
/// the engine lives.
pub fn on_change(changed: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        let Some(folder) = folder() else { return };
        let _ = std::fs::create_dir_all(&folder);
        // SAFETY: the handle stays open for as long as this thread uses it.
        unsafe {
            let news = match FindFirstChangeNotificationW(&HSTRING::from(folder.as_path()), false, FILE_NOTIFY_CHANGE_FILE_NAME) {
                Ok(news) => news,
                Err(e) => return crate::log!("cannot watch the taskbar's pins: {e}"),
            };
            while WaitForSingleObject(news, INFINITE) == WAIT_OBJECT_0 {
                // Explorer writes the shortcut in several steps.
                std::thread::sleep(Duration::from_millis(1200));
                if FindNextChangeNotification(news).is_err() { return; }
                changed();
            }
        }
    });
}
