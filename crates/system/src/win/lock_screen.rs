//! The user's lock screen picture, through the WinRT call for desktop apps.
use super::explorer::on_own_thread;
use windows::core::HSTRING;
use windows::Storage::StorageFile;
use windows::System::UserProfile::LockScreen;
use windows::Win32::System::Com::COINIT_MULTITHREADED;

pub fn picture() -> anyhow::Result<Option<String>> {
    on_own_thread(COINIT_MULTITHREADED, || {
        let uri = LockScreen::OriginalImageFile()?.RawUri()?.to_string_lossy();
        Ok(Some(path_from_uri(&uri)))
    })
}

pub fn set_picture(path: &str) -> anyhow::Result<()> {
    let path = HSTRING::from(path);
    on_own_thread(COINIT_MULTITHREADED, move || {
        let file = StorageFile::GetFileFromPathAsync(&path)?.join()?;
        LockScreen::SetImageFileAsync(&file)?.join()
    })
}

fn path_from_uri(uri: &str) -> String {
    let Some(path) = uri.strip_prefix("file:///") else { return uri.to_string() };
    let mut bytes = Vec::with_capacity(path.len());
    let mut rest = path.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let escaped = (byte == b'%').then(|| tail.get(..2)).flatten();
        let decoded = escaped.and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match decoded {
            Some(b) => {
                bytes.push(b);
                rest = &tail[2..];
            }
            None => {
                bytes.push(if byte == b'/' { b'\\' } else { byte });
                rest = tail;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn uri_to_path() {
        assert_eq!(super::path_from_uri("file:///C:/My%20Pictures/%C3%A9%.jpg"), "C:\\My Pictures\\é%.jpg");
    }
}
