//! Looks for a newer WinThemr among the releases on GitHub and fetches the
//! setup exe for this PC. Nothing about the person or the PC is sent along.
use crate::{words, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{cmp::Ordering, fs, io::Write, path::{Path, PathBuf}};
use winthemr_theme::version::compare;

const RELEASES: &str = "https://api.github.com/repos/hopferry/winthemr/releases?per_page=20";
const DOWNLOADS: &str = "https://github.com/hopferry/winthemr/releases/download/";
/// Far more than a setup exe has.
const LARGEST: u64 = 1 << 30;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ARCH: &str = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };

/// What the page shows about a new version.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Update { pub version: String, pub bytes: u64, #[serde(skip)] url: String, #[serde(skip)] sha256: String }

#[derive(Deserialize)]
struct Release { tag_name: String, #[serde(default)] draft: bool, #[serde(default)] assets: Vec<Asset> }
#[derive(Deserialize)]
struct Asset { name: String, size: u64, browser_download_url: String, digest: Option<String> }

/// The newest release that is newer than `current` and has a setup exe for
/// this kind of PC with a checksum.
fn newest(list: &[u8], current: &str, arch: &str, from: &str) -> Result<Option<Update>> {
    let releases: Vec<Release> = serde_json::from_slice(list).map_err(|_| "GitHub gave an answer WinThemr does not understand.")?;
    let wanted = format!("WinThemr-Setup-{arch}.exe");
    let usable = |r: Release| {
        let asset = r.assets.into_iter().find(|a| a.name == wanted)?;
        let sha256 = asset.digest?.strip_prefix("sha256:")?.to_lowercase();
        let ok = !r.draft && asset.size > 0 && asset.size <= LARGEST && asset.browser_download_url.starts_with(from) && sha256.len() == 64;
        ok.then(|| Update { version: r.tag_name.trim_start_matches('v').into(), bytes: asset.size, url: asset.browser_download_url, sha256 })
    };
    Ok(releases.into_iter().filter_map(usable).filter(|u| compare(&u.version, current) == Ordering::Greater).max_by(|a, b| compare(&a.version, &b.version)))
}

/// Where new versions come from.
pub enum Source {
    GitHub,
    /// Tests only: a folder with `releases.json` and the files it names.
    Folder(PathBuf),
}

impl Source {
    pub fn check(&self) -> Result<Option<Update>> {
        match self {
            Source::GitHub => {
                let mut list = vec![];
                web::get(RELEASES, &mut |part| { list.extend_from_slice(part); if list.len() > 8 << 20 { Err("GitHub's answer is too long.".into()) } else { Ok(()) } })?;
                newest(&list, VERSION, ARCH, DOWNLOADS)
            }
            Source::Folder(dir) => newest(&fs::read(dir.join("releases.json")).map_err(words)?, VERSION, ARCH, ""),
        }
    }

    /// Saves the setup exe in `folder` and returns it once its checksum is right.
    pub fn fetch(&self, update: &Update, folder: &Path, progress: &mut dyn FnMut(f64)) -> Result<PathBuf> {
        tidy(folder);
        fs::create_dir_all(folder).map_err(words)?;
        let file = folder.join(format!("WinThemr-Setup-{ARCH}.exe"));
        let mut out = fs::File::create(&file).map_err(|e| format!("The update could not be saved. {e}"))?;
        let (mut hash, mut got) = (Sha256::new(), 0u64);
        let mut take = |part: &[u8]| -> Result<()> {
            got += part.len() as u64;
            if got > update.bytes { return Err("The download is larger than it should be, so it was not used.".into()); }
            hash.update(part);
            out.write_all(part).map_err(|e| format!("The update could not be saved. {e}"))?;
            progress(got as f64 / update.bytes as f64);
            Ok(())
        };
        let read = match self {
            Source::GitHub => web::get(&update.url, &mut take),
            Source::Folder(dir) => fs::read(dir.join(&update.url)).map_err(words).and_then(|all| all.chunks(1 << 20).try_for_each(&mut take)),
        };
        drop(out);
        let sum: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        let result = read.and_then(|()| if got == update.bytes && sum == update.sha256 { Ok(()) } else { Err("The download arrived damaged, so it was not used. Please try again.".into()) });
        if let Err(e) = result { tidy(folder); return Err(e); }
        Ok(file)
    }
}

/// Removes what an earlier update left.
pub fn tidy(folder: &Path) { let _ = fs::remove_dir_all(folder); }

/// Runs the setup exe on its own. It closes this program, and opens it again.
#[cfg(windows)]
pub fn install(setup: &Path, log: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x8;
    std::process::Command::new(setup).args(["--silent", "--open-studio", "--log"]).arg(log).creation_flags(DETACHED_PROCESS)
        .spawn().map(drop).map_err(|e| format!("The update could not start. {e}"))
}

#[cfg(windows)]
mod web {
    use super::Result;
    use std::ffi::c_void;
    use windows::{core::{w, HSTRING, PCWSTR}, Win32::Networking::WinHttp::*};

    struct Handle(*mut c_void);
    impl Handle {
        fn new(raw: *mut c_void) -> Result<Self> { if raw.is_null() { Err(offline(windows::core::Error::from_thread())) } else { Ok(Self(raw)) } }
    }
    impl Drop for Handle { fn drop(&mut self) { let _ = unsafe { WinHttpCloseHandle(self.0) }; } }
    fn offline(e: windows::core::Error) -> String { format!("WinThemr could not reach GitHub. Are you online? ({})", e.message()) }

    /// Reads an https address piece by piece, through the proxy Windows uses.
    /// WinHTTP checks the certificate and never follows a redirect to plain http.
    pub fn get(url: &str, take: &mut dyn FnMut(&[u8]) -> Result<()>) -> Result<()> {
        let (host, path) = url.strip_prefix("https://").and_then(|u| u.split_once('/')).ok_or("That is not a safe address.")?;
        // SAFETY: every handle is checked and closed in reverse order, and all buffers outlive their calls.
        unsafe {
            let session = Handle::new(WinHttpOpen(w!("WinThemr"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
            WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000).map_err(offline)?;
            let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
            let request = Handle::new(WinHttpOpenRequest(server.0, w!("GET"), &HSTRING::from(format!("/{path}")), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE))?;
            WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(offline)?;
            WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(offline)?;
            let (mut status, mut size) = (0u32, 4u32);
            WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some((&raw mut status).cast()), &mut size, std::ptr::null_mut()).map_err(offline)?;
            if status == 403 || status == 429 { return Err("GitHub is busy right now. Please try again later.".into()); }
            if status != 200 { return Err(format!("GitHub answered with error {status}.")); }
            let mut buffer = vec![0u8; 256 * 1024];
            loop {
                let mut read = 0;
                WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut read).map_err(offline)?;
                if read == 0 { return Ok(()); }
                take(&buffer[..read as usize])?;
            }
        }
    }
}
#[cfg(not(windows))]
mod web {
    pub fn get(_: &str, _: &mut dyn FnMut(&[u8]) -> super::Result<()>) -> super::Result<()> { Err("Only on Windows.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, asset: &str, url: &str, digest: Option<&str>) -> serde_json::Value {
        serde_json::json!({ "tag_name": tag, "assets": [{ "name": asset, "size": 5, "browser_download_url": url, "digest": digest }] })
    }
    const SUM: &str = "sha256:2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"; // "hello"

    #[test]
    fn picks_the_newest_usable_release() {
        let good = |v: &str| release(v, "WinThemr-Setup-x64.exe", &format!("{DOWNLOADS}{v}/WinThemr-Setup-x64.exe"), Some(SUM));
        let list = serde_json::json!([good("v0.2.0"), good("v0.10.0"), good("v0.9.0"),
            release("v9.0.0", "WinThemr-Setup-arm64.exe", &format!("{DOWNLOADS}x"), Some(SUM)),
            release("v9.0.1", "WinThemr-Setup-x64.exe", "https://example.com/WinThemr-Setup-x64.exe", Some(SUM)),
            release("v9.0.2", "WinThemr-Setup-x64.exe", &format!("{DOWNLOADS}x"), None)]).to_string();
        let find = |current: &str| newest(list.as_bytes(), current, "x64", DOWNLOADS).unwrap().map(|u| u.version);
        assert_eq!(find("0.1.0").as_deref(), Some("0.10.0"));
        assert_eq!(find("0.10.0"), None);
        assert!(newest(b"<html>", "0.1.0", "x64", DOWNLOADS).is_err());
    }

    #[test]
    fn a_damaged_download_is_not_kept() {
        let dir = std::env::temp_dir().join(format!("wt-update-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("releases.json"), serde_json::json!([release("v99.0.0", &format!("WinThemr-Setup-{ARCH}.exe"), "new.exe", Some(SUM))]).to_string()).unwrap();
        let (source, to) = (Source::Folder(dir.clone()), dir.join("updates"));
        let update = source.check().unwrap().unwrap();
        for bad in ["hellO", "hell", "hello!"] {
            fs::write(dir.join("new.exe"), bad).unwrap();
            assert!(source.fetch(&update, &to, &mut |_| ()).is_err(), "{bad}");
            assert!(!to.exists());
        }
        fs::write(dir.join("new.exe"), "hello").unwrap();
        let mut last = 0.0;
        assert_eq!(fs::read(source.fetch(&update, &to, &mut |p| last = p).unwrap()).unwrap(), b"hello");
        assert_eq!(last, 1.0);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// The real thing, on the build server only.
    #[cfg(windows)]
    #[test]
    fn github_answers() {
        if std::env::var_os("CI").is_none() { return; }
        let mut list = vec![];
        web::get(RELEASES, &mut |part| { list.extend_from_slice(part); Ok(()) }).unwrap();
        let first = newest(&list, "0.0.1", ARCH, DOWNLOADS).unwrap().expect("a release");
        let dir = std::env::temp_dir().join(format!("wt-real-update-{}", std::process::id()));
        let file = Source::GitHub.fetch(&first, &dir, &mut |_| ()).unwrap();
        assert_eq!(fs::metadata(file).unwrap().len(), first.bytes);
        tidy(&dir);
    }
}
