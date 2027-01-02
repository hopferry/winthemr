//! The real Windows behind [`Machine`].
mod desktop;
mod explorer;
mod live;
mod lock_screen;
mod registry;

use crate::areas::CURSORS;
use crate::data::write_atomic;
use crate::slot::{Data, Machine, Slot, Topic};
use anyhow::bail;
use std::ffi::c_void;
use std::path::PathBuf;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_PublicDesktop, SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_FLUSH, SHCNF_IDLIST};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Loads pointers at another base size. Missing from the documentation, but it
/// is what the size slider in Windows Settings uses.
const SPI_SETCURSORSIZE: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0x2029);
const DEFAULT_CURSOR_SIZE: u32 = 32;

pub struct Windows;

pub fn desktop_answers() -> bool { explorer::icon_size().is_ok() }

impl Machine for Windows {
    fn read(&self, slot: &Slot) -> anyhow::Result<Option<Data>> {
        match slot {
            Slot::Reg { key, name } => registry::read(key, name),
            Slot::Key { key } => Ok(registry::exists(key)?.then_some(Data::Exists)),
            Slot::Live { what } => live::read(*what),
            Slot::File { path } => match std::fs::read(path) {
                Ok(bytes) => Ok(Some(Data::Text(String::from_utf8(bytes)?))),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.into()),
            },
            Slot::Shortcut { path } => desktop::read(path),
            Slot::Folder { path } => desktop::read_folder(path),
        }
    }

    fn write(&mut self, slot: &Slot, value: Option<&Data>) -> anyhow::Result<()> {
        match (slot, value) {
            (Slot::Reg { key, name }, value) => registry::write(key, name, value),
            (Slot::Key { key }, None) => registry::delete_if_empty(key),
            (Slot::Key { key }, Some(_)) => registry::create(key),
            (Slot::Live { what }, Some(value)) => live::write(*what, value),
            (Slot::File { path }, Some(Data::Text(text))) => {
                // Through links, for people who keep their settings elsewhere.
                let path = std::fs::canonicalize(path)?;
                Ok(write_atomic(&path, text.as_bytes())?)
            }
            (Slot::Shortcut { path }, Some(value)) => desktop::write(path, value),
            (Slot::Folder { path }, Some(Data::Folder { read_only, .. })) => {
                desktop::write_folder(path, value.and_then(Data::as_bytes).as_deref(), *read_only)
            }
            _ => bail!("this can only be changed, not removed"),
        }
    }

    fn subkeys(&self, key: &str) -> Vec<String> {
        registry::subkeys(key)
    }

    fn terminal_files(&self) -> Vec<String> {
        let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else { return vec![] };
        let packages = ["WindowsTerminal", "WindowsTerminalPreview", "WindowsTerminalCanary"];
        let packaged = packages.map(|p| local.join(format!(r"Packages\Microsoft.{p}_8wekyb3d8bbwe\LocalState\settings.json")));
        let unpackaged = local.join(r"Microsoft\Windows Terminal\settings.json");
        packaged.into_iter().chain([unpackaged]).filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()).collect()
    }

    fn desktop(&self) -> Vec<Slot> {
        let shortcuts = desktop::shortcuts(&FOLDERID_Desktop).into_iter().map(|path| Slot::Shortcut { path });
        shortcuts.chain(desktop::folders(&FOLDERID_Desktop).into_iter().map(|path| Slot::Folder { path })).collect()
    }
    fn start_menu(&self) -> Vec<Slot> {
        desktop::start_menu().into_iter().map(|path| Slot::Shortcut { path }).collect()
    }
    fn pins(&self) -> Vec<Slot> {
        desktop::pins().into_iter().map(|path| Slot::Shortcut { path }).collect()
    }
    fn shared_shortcuts(&self) -> Vec<Vec<u8>> {
        desktop::shortcuts(&FOLDERID_PublicDesktop).iter().filter_map(|path| std::fs::read(path).ok()).collect()
    }

    fn notify(&mut self, topic: Topic) {
        match topic {
            Topic::Colors => broadcast(w!("ImmersiveColorSet")),
            Topic::Taskbar => broadcast(w!("TraySettings")),
            Topic::Cursors => {
                let size = registry::read(CURSORS, "CursorBaseSize").ok().flatten().and_then(|d| d.as_dword());
                let size = size.unwrap_or(DEFAULT_CURSOR_SIZE) as usize as *mut c_void;
                let _ = live::set(SPI_SETCURSORSIZE, 0, size);
                let _ = live::set(SPI_SETCURSORS, 0, std::ptr::null_mut());
            }
            // SAFETY: this event takes no items.
            Topic::Icons => unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH, None, None) },
        }
    }

    fn settle(&mut self) {
        std::thread::sleep(Duration::from_millis(600));
    }
}

/// Tells every window which settings changed, without waiting for stuck ones.
fn broadcast(area: PCWSTR) {
    // SAFETY: the string is static.
    unsafe {
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(area.0 as isize), SMTO_ABORTIFHUNG, 200, None);
    }
}
