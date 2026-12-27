use super::wide;
use std::path::Path;
use windows::{core::{Interface, Result, PCWSTR}, Win32::{System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED}, UI::Shell::{IShellLinkW, ShellLink}}};

pub fn create(link: &Path, target: &Path, about: &str) -> Result<()> {
    if let Some(dir) = link.parent() { let _ = std::fs::create_dir_all(dir); }
    let (link, target_w, about) = (wide(link), wide(target), wide(about));
    let folder = wide(target.parent().unwrap_or(target));
    // SAFETY: all strings are zero-terminated and outlive the calls. A second
    // CoInitializeEx on a thread is harmless.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shell.SetPath(PCWSTR(target_w.as_ptr()))?;
        shell.SetWorkingDirectory(PCWSTR(folder.as_ptr()))?;
        shell.SetIconLocation(PCWSTR(target_w.as_ptr()), 0)?;
        shell.SetDescription(PCWSTR(about.as_ptr()))?;
        shell.cast::<IPersistFile>()?.Save(PCWSTR(link.as_ptr()), true)
    }
}
