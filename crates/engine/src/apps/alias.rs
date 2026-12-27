//! Programs such as `mspaint.exe` that are really Store apps: Windows keeps a
//! small link file for each, which names the app behind it.
use std::collections::HashMap;
use std::sync::Mutex;
use windows::core::HSTRING;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::Ioctl::FSCTL_GET_REPARSE_POINT;
use windows::Win32::System::IO::DeviceIoControl;

const APP_LINK: u32 = 0x8000_001B;

/// The AppUserModelID behind a plain program name. Remembers the answers.
pub fn app_id(program: &str) -> Option<String> {
    static KNOWN: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);
    if !program.ends_with(".exe") || program.contains(['\\', '/', ':']) { return None; }
    let mut known = KNOWN.lock().unwrap();
    known.get_or_insert_default().entry(program.to_string()).or_insert_with(|| read(program)).clone()
}

fn read(program: &str) -> Option<String> {
    let path = std::path::Path::new(&std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\WindowsApps").join(program);
    let mut data = vec![0u8; 16 * 1024];
    let mut len = 0;
    unsafe {
        let file = CreateFileW(&HSTRING::from(path.as_os_str()), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS, None).ok()?;
        let read = DeviceIoControl(file, FSCTL_GET_REPARSE_POINT, None, 0, Some(data.as_mut_ptr().cast()), data.len() as u32, Some(&mut len), None);
        let _ = CloseHandle(file);
        read.ok()?;
    }
    parse(data.get(..len as usize)?)
}

/// Tag, length and version, then texts: package family, app id, program.
fn parse(data: &[u8]) -> Option<String> {
    if u32::from_le_bytes(data.get(..4)?.try_into().ok()?) != APP_LINK { return None; }
    let text: Vec<u16> = data.get(12..)?.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    let id = String::from_utf16_lossy(text.split(|c| *c == 0).nth(1)?);
    id.contains('!').then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_app_from_a_link_file() {
        let mut data = APP_LINK.to_le_bytes().to_vec();
        data.extend([0; 4]);
        data.extend(3u32.to_le_bytes());
        data.extend("Contoso.Paint_1\0Contoso.Paint_1!App\0C:\\paint.exe\0".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(parse(&data).as_deref(), Some("Contoso.Paint_1!App"));
        data[0] = 0;
        assert_eq!(parse(&data), None);
        assert_eq!(parse(&[1, 2]), None);
    }
}
