//! Small HTTPS GET through WinHTTP. Used by the weather and by scripts that
//! were given the network permission.
use anyhow::{bail, ensure, Context, Result};
use windows::{core::{w, HSTRING, PCWSTR}, Win32::Networking::WinHttp::*};

const LIMIT: usize = 1 << 20;

struct Handle(*mut core::ffi::c_void);
impl Handle { fn new(h: *mut core::ffi::c_void) -> Result<Self> { if h.is_null() { Err(windows::core::Error::from_thread().into()) } else { Ok(Self(h)) } } }
impl Drop for Handle { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }

/// Text of an `https://` address, at most 1 MB.
/// `anywhere`: also things at home or at work, by number or a short name. Only
/// the person's own scripts may ask those.
pub fn get(url: &str, anywhere: bool) -> Result<String> {
    let rest = url.strip_prefix("https://").context("only https:// addresses are allowed")?;
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let plain = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    ensure!((anywhere && plain || winthemr_theme::safe::web_host(host)) && !path.chars().any(char::is_control), "bad address");
    unsafe {
        let session = Handle::new(WinHttpOpen(w!("WinThemr"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(session.0, 8000, 8000, 8000, 8000)?;
        let connection = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
        let request = Handle::new(WinHttpOpenRequest(connection.0, w!("GET"), &HSTRING::from(if path.is_empty() { "/" } else { path }), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        // Never signs in anywhere as this person, and leaves no trace between two visits.
        WinHttpSetOption(Some(request.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&(WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_COOKIES).to_ne_bytes()))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some((&raw mut status).cast()), &mut size, std::ptr::null_mut())?;
        if status != 200 { bail!("the server answered {status}"); }
        let mut body = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let mut read = 0;
            WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), chunk.len() as u32, &mut read)?;
            if read == 0 { break; }
            body.extend_from_slice(&chunk[..read as usize]);
            ensure!(body.len() <= LIMIT, "the answer is too large");
        }
        Ok(String::from_utf8_lossy(&body).into_owned())
    }
}

/// Everything except letters, digits and `-_.~` becomes `%XX`.
pub fn encode(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}
