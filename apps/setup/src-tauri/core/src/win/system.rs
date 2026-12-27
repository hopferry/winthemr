//! Small questions to, and messages from, Windows itself.
use super::wide;
use std::path::Path;
use windows::{core::{w, PCWSTR}, Win32::{
    Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND},
    Storage::FileSystem::{GetDiskFreeSpaceExW, SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN},
    System::{Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED}, Console::{AttachConsole, ATTACH_PARENT_PROCESS}, SystemInformation::{IMAGE_FILE_MACHINE, IMAGE_FILE_MACHINE_ARM64}, Threading::{CreateMutexW, GetCurrentProcess, IsWow64Process2}},
    UI::{Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH, SHChangeNotify, ShellExecuteW, SHCNE_ASSOCCHANGED, SHCNF_IDLIST}, WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_YESNO, SW_SHOWNORMAL}},
}};

pub fn hide(path: &Path) {
    // SAFETY: the string is zero-terminated.
    unsafe { let _ = SetFileAttributesW(PCWSTR(wide(path).as_ptr()), FILE_ATTRIBUTE_HIDDEN); }
}

/// Free bytes for this user on the drive of `path`, which need not exist yet.
pub fn free_space(path: &Path) -> Option<u64> {
    let existing = path.ancestors().find(|p| p.exists())?;
    let mut free = 0;
    // SAFETY: the string is zero-terminated and `free` outlives the call.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(wide(existing).as_ptr()), Some(&mut free), None, None).ok()?; }
    Some(free)
}

/// Tells Explorer that file icons and associations changed.
pub fn refresh_file_types() {
    // SAFETY: this event takes no data.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None); }
}

/// True for the first setup of this user session. Windows drops it at exit.
pub fn claim_single_instance() -> bool {
    // SAFETY: the handle is kept open on purpose until the process ends.
    unsafe {
        let mutex = CreateMutexW(None, false, w!("Local\\WinThemr-Setup"));
        mutex.is_ok() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

pub fn is_arm_pc() -> bool {
    let (mut process, mut native) = (IMAGE_FILE_MACHINE(0), IMAGE_FILE_MACHINE(0));
    // SAFETY: both results outlive the call; the process handle is a constant.
    let known = unsafe { IsWow64Process2(HANDLE(GetCurrentProcess().0), &mut process, Some(&mut native)).is_ok() };
    known && native == IMAGE_FILE_MACHINE_ARM64
}

/// Windows build number, such as 22631 for Windows 11 23H2.
pub fn windows_build() -> u32 {
    windows_registry::LOCAL_MACHINE.open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_string("CurrentBuildNumber")).ok().and_then(|b| b.parse().ok()).unwrap_or(0)
}

/// Lets a windowless exe print to the console it was started from.
pub fn use_parent_console() {
    // SAFETY: plain call; it fails harmlessly without a parent console.
    unsafe { let _ = AttachConsole(ATTACH_PARENT_PROCESS); }
}

/// A plain Windows message, for when the setup window itself can't open.
pub fn message(text: &str) {
    // SAFETY: the string is zero-terminated.
    unsafe { MessageBoxW(None, PCWSTR(wide(text).as_ptr()), w!("WinThemr Setup"), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND); }
}
pub fn ask(text: &str) -> bool {
    // SAFETY: as above.
    unsafe { MessageBoxW(None, PCWSTR(wide(text).as_ptr()), w!("WinThemr Setup"), MB_YESNO | MB_ICONWARNING | MB_SETFOREGROUND) == IDYES }
}

/// Opens a web page in the default browser.
pub fn open_link(url: &str) {
    // SAFETY: as above.
    unsafe { ShellExecuteW(None, w!("open"), PCWSTR(wide(url).as_ptr()), None, None, SW_SHOWNORMAL); }
}

/// Windows' own folder picker. Blocks until the person is done.
pub fn pick_folder(owner: isize) -> Option<std::path::PathBuf> {
    // SAFETY: COM is set up on this thread first; the returned string is copied, then freed.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dialog.SetOptions(dialog.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        dialog.SetTitle(w!("Where should WinThemr live?")).ok()?;
        dialog.Show(Some(HWND(owner as _))).ok()?;
        let text = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = text.to_string().ok().map(Into::into);
        CoTaskMemFree(Some(text.0 as _));
        path
    }
}
