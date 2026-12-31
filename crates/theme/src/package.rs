//! Reading and writing `.winthemr` files. Files come from strangers, so nothing
//! in the archive is believed: sizes are counted while unpacking, names are
//! checked against everything Windows treats specially, and a failed unpack
//! leaves nothing behind.
use crate::{safe, Error, Result, Theme, FORMAT_VERSION};
use std::{collections::HashSet, fs, io::{self, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

pub const MAX_FILES: usize = 2_000;
pub const MAX_BYTES: u64 = 512 * 1024 * 1024;
/// theme.json is read whole into memory, so it gets its own limit.
pub const MAX_THEME_JSON: u64 = 8 * 1024 * 1024;
pub const ASSET_EXTENSIONS: [&str; 22] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "mp4", "webm", "mkv",
    "hlsl", "ttf", "otf", "wav", "cur", "ani", "ico", "svg", "ogg", "mp3", "m4a", "flac", "woff2"];

/// Checks a `/`-separated relative path. Rejects everything that could leave
/// the theme folder or mean something special to Windows.
pub(crate) fn check_name(name: &str) -> Result<()> {
    let bad = || Error::UnsafeName(name.chars().take(120).collect());
    if name.is_empty() || name.len() > 200 { return Err(bad()); }
    for part in name.split('/') {
        let forbidden = |c: char| c.is_control() || matches!(c, '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*');
        // Windows drops trailing dots and spaces, so "x." and "x" are one file.
        if part.is_empty() || part.starts_with(' ') || part.ends_with(['.', ' ']) || part.chars().any(forbidden) { return Err(bad()); }
        let stem = part.split('.').next().unwrap_or("").trim_end().to_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$");
        let port = stem.strip_prefix("COM").or(stem.strip_prefix("LPT"))
            .is_some_and(|n| matches!(n, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"));
        if device || port { return Err(bad()); }
    }
    Ok(())
}

/// Only `theme.json`, `preview.png` and known media under `assets/`.
fn check_allowed(name: &str) -> Result<()> {
    check_name(name)?;
    if name == "theme.json" || name == "preview.png" { return Ok(()); }
    let extension = Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let known = ASSET_EXTENSIONS.contains(&extension.as_str());
    if name.starts_with("assets/") && known { Ok(()) } else { Err(Error::ForbiddenFile(name.into())) }
}

/// A picture that is really a program is refused, whatever its extension says.
fn check_content(name: &str, start: &[u8]) -> Result<()> {
    let program = start.starts_with(b"MZ") || start.starts_with(b"\x7fELF") || start.starts_with(b"#!");
    let extension = name.rsplit('.').next().unwrap_or("").to_lowercase();
    let at = |offset: usize, magic: &[u8]| start.get(offset..).is_some_and(|rest| rest.starts_with(magic));
    let matches_type = match extension.as_str() {
        "png" => at(0, b"\x89PNG"),
        "jpg" | "jpeg" => at(0, b"\xff\xd8\xff"),
        "gif" => at(0, b"GIF8"),
        "bmp" => at(0, b"BM"),
        "webp" => at(0, b"RIFF") && at(8, b"WEBP"),
        "wav" => at(0, b"RIFF") && at(8, b"WAVE"),
        "ani" => at(0, b"RIFF") && at(8, b"ACON"),
        "cur" => at(0, &[0, 0, 2, 0]),
        "ico" => at(0, &[0, 0, 1, 0]),
        "mp4" => at(4, b"ftyp"),
        "webm" | "mkv" => at(0, b"\x1a\x45\xdf\xa3"),
        "ttf" => at(0, &[0, 1, 0, 0]) || at(0, b"true"),
        "otf" => at(0, b"OTTO"),
        "woff2" => at(0, b"wOF2"),
        "ogg" => at(0, b"OggS"),
        "flac" => at(0, b"fLaC"),
        "m4a" => at(4, b"ftyp"),
        "mp3" => at(0, b"ID3") || (start.first() == Some(&0xFF) && start.get(1).is_some_and(|b| b & 0xE0 == 0xE0)),
        _ => !start.contains(&0),
    };
    if program || !matches_type { Err(Error::ForbiddenFile(format!("{name} (its content does not match its name)"))) } else { Ok(()) }
}

/// Collects names and refuses any two that Windows would store as one file.
#[derive(Default)]
struct Names { files: HashSet<String>, folders: HashSet<String> }
impl Names {
    fn add(&mut self, name: &str) -> Result<()> {
        let key = name.to_lowercase();
        let clash = self.folders.contains(&key) || !self.files.insert(key.clone());
        let mut parent = key.as_str();
        while let Some((folder, _)) = parent.rsplit_once('/') {
            if self.files.contains(folder) { return Err(Error::Duplicate(name.into())); }
            self.folders.insert(folder.into());
            parent = folder;
        }
        if clash { Err(Error::Duplicate(name.into())) } else { Ok(()) }
    }
}

fn parse_theme(json: &[u8]) -> Result<Theme> {
    // Look at the version first: a newer file may not fit today's model.
    #[derive(serde::Deserialize)]
    struct Version { #[serde(default)] format: Option<u32> }
    let version: Version = serde_json::from_slice(json)?;
    if version.format.is_some_and(|v| v > FORMAT_VERSION) { return Err(Error::TooNew); }
    Ok(serde_json::from_slice(json)?)
}

/// Reads `theme.json` from an unpacked theme folder.
pub fn load_dir(dir: impl AsRef<Path>) -> Result<Theme> {
    let path = dir.as_ref().join("theme.json");
    let mut json = Vec::new();
    let file = fs::File::open(&path).map_err(Error::io(&path))?;
    file.take(MAX_THEME_JSON + 1).read_to_end(&mut json).map_err(Error::io(&path))?;
    if json.len() as u64 > MAX_THEME_JSON { return Err(Error::TooBig("theme.json is over 8 MB".into())); }
    parse_theme(&json)
}

/// The zip reader keeps only the last of several entries with one name, which
/// would hide a duplicate. The true count is at the very end of the file.
fn count_entries(file: &mut fs::File, path: &Path) -> Result<usize> {
    let odd = |why: &str| Error::NotATheme(why.into());
    let mut end = [0u8; 22];
    let size = file.seek(SeekFrom::End(0)).map_err(Error::io(path))?;
    if size > MAX_BYTES { return Err(Error::TooBig("the file is over 512 MB".into())); }
    if size < 22 { return Err(odd("it is not a zip archive")); }
    file.seek(SeekFrom::End(-22)).map_err(Error::io(path))?;
    file.read_exact(&mut end).map_err(Error::io(path))?;
    file.rewind().map_err(Error::io(path))?;
    if !end.starts_with(b"PK\x05\x06") || end[20..] != [0, 0] { return Err(odd("it is not a plain zip archive")); }
    let count = usize::from(u16::from_le_bytes([end[10], end[11]]));
    // 0xFFFF marks zip64, which nothing within our limits needs.
    if count > MAX_FILES { return Err(Error::TooBig(format!("more than {MAX_FILES} files"))); }
    Ok(count)
}

/// Unpacks into `dest`, which must not exist yet or be empty.
pub fn unpack(file: impl AsRef<Path>, dest: impl AsRef<Path>) -> Result<Theme> {
    unpack_limited(file.as_ref(), dest.as_ref(), MAX_BYTES)
}

fn unpack_limited(file: &Path, dest: &Path, max_bytes: u64) -> Result<Theme> {
    if fs::read_dir(dest).is_ok_and(|mut entries| entries.next().is_some()) { return Err(Error::NotEmpty(dest.into())); }
    let mut source = fs::File::open(file).map_err(Error::io(file))?;
    let count = count_entries(&mut source, file)?;
    let mut archive = ZipArchive::new(io::BufReader::new(source)).map_err(|e| Error::NotATheme(e.to_string()))?;
    if archive.len() != count { return Err(Error::Duplicate("two entries have exactly the same name".into())); }

    // Unpack next to the target, then rename, so a refused theme leaves nothing.
    let staging = Staging::new(dest)?;
    let theme = extract(&mut archive, &staging.0, max_bytes)?;
    if dest.exists() { fs::remove_dir(dest).map_err(Error::io(dest))?; }
    fs::rename(&staging.0, dest).map_err(Error::io(dest))?;
    Ok(theme)
}

fn extract<R: Read + Seek>(archive: &mut ZipArchive<R>, dir: &Path, max_bytes: u64) -> Result<Theme> {
    let mut names = Names::default();
    let mut left = max_bytes;
    let too_big = || Error::TooBig(format!("it unpacks to more than {} MB", max_bytes / 1024 / 1024));
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| Error::NotATheme(e.to_string()))?;
        let name = std::str::from_utf8(entry.name_raw()).map_err(|_| Error::UnsafeName(entry.name().into()))?.to_string();
        // Unix type bits: only regular files and folders are fine.
        match entry.unix_mode().unwrap_or(0) & 0o170000 { 0 | 0o100000 | 0o040000 => {} _ => return Err(Error::Link(name)) }
        if let Some(folder) = name.strip_suffix('/') {
            check_name(folder)?;
            if folder != "assets" && !folder.starts_with("assets/") { return Err(Error::ForbiddenFile(name)); }
            continue;
        }
        check_allowed(&name)?;
        names.add(&name)?;

        let limit = if name == "theme.json" { left.min(MAX_THEME_JSON) } else { left };
        let broken = |_| Error::NotATheme(format!("{name} is damaged"));
        let mut start = Vec::with_capacity(512);
        entry.by_ref().take(limit.min(512)).read_to_end(&mut start).map_err(broken)?;
        if name != "theme.json" { check_content(&name, &start)?; }
        let path = dir.join(&name);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(Error::io(parent))?; }
        let mut out = fs::File::options().write(true).create_new(true).open(&path).map_err(Error::io(&path))?;
        out.write_all(&start).map_err(Error::io(&path))?;
        // The sizes written in the archive can lie, so count real bytes.
        let mut written = start.len() as u64;
        let mut buffer = [0u8; 32 * 1024];
        loop {
            let read = entry.read(&mut buffer).map_err(broken)?;
            if read == 0 { break; }
            written += read as u64;
            if written > limit { return Err(too_big()); }
            out.write_all(&buffer[..read]).map_err(Error::io(&path))?;
        }
        left -= written;
        drop(out);
        // Windows' own readers get these, so the whole file has to make sense.
        let extension = name.rsplit('.').next().unwrap_or("").to_lowercase();
        if matches!(extension.as_str(), "cur" | "ani" | "ico") {
            let small = written <= safe::MOST_POINTER_BYTES;
            if !small || !safe::sound_picture(&extension, &fs::read(&path).map_err(Error::io(&path))?) { return Err(Error::ForbiddenFile(format!("{name} (it is damaged)"))); }
        }
    }
    if !names.files.contains("theme.json") { return Err(Error::NotATheme("theme.json is missing".into())); }
    load_dir(dir)
}

/// A temporary sibling folder that disappears unless it was renamed away.
struct Staging(PathBuf);
impl Staging {
    fn new(dest: &Path) -> Result<Self> {
        let dest = std::path::absolute(dest).map_err(Error::io(dest))?;
        let parent = dest.parent().ok_or_else(|| Error::UnsafeName(dest.display().to_string()))?;
        fs::create_dir_all(parent).map_err(Error::io(parent))?;
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let path = parent.join(format!(".unpack-{}-{nanos:x}", std::process::id()));
        fs::create_dir(&path).map_err(Error::io(&path))?;
        Ok(Self(path))
    }
}
impl Drop for Staging { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

/// Writes a theme folder to a `.winthemr` file. The same rules apply as when
/// unpacking, so a file that packs will also open on someone else's PC.
pub fn pack(dir: impl AsRef<Path>, out: impl AsRef<Path>) -> Result<()> {
    let (dir, out) = (dir.as_ref(), out.as_ref());
    load_dir(dir)?;
    let mut files = vec!["theme.json".to_string()];
    if dir.join("preview.png").is_file() { files.push("preview.png".into()); }
    list_files(dir, "assets", &mut files)?;
    if files.len() > MAX_FILES { return Err(Error::TooBig(format!("more than {MAX_FILES} files"))); }
    files.sort();

    let partial = out.with_extension("winthemr.part");
    let result = write_archive(dir, &files, &partial).and_then(|()| fs::rename(&partial, out).map_err(Error::io(out)));
    if result.is_err() { let _ = fs::remove_file(&partial); }
    result
}

fn list_files(dir: &Path, folder: &str, out: &mut Vec<String>) -> Result<()> {
    let path = dir.join(folder);
    let Ok(entries) = fs::read_dir(&path) else { return Ok(()) };
    for entry in entries {
        let entry = entry.map_err(Error::io(&path))?;
        let file = entry.file_name();
        let name = format!("{folder}/{}", file.to_str().ok_or_else(|| Error::UnsafeName(file.to_string_lossy().into()))?);
        let kind = entry.file_type().map_err(Error::io(entry.path()))?;
        if kind.is_symlink() { return Err(Error::Link(name)); }
        if kind.is_dir() { list_files(dir, &name, out)?; } else { out.push(name); }
    }
    Ok(())
}

fn write_archive(dir: &Path, files: &[String], out: &Path) -> Result<()> {
    let zip_error = |e: zip::result::ZipError| Error::Io { path: out.into(), source: e.into() };
    let mut zip = ZipWriter::new(io::BufWriter::new(fs::File::create(out).map_err(Error::io(out))?));
    let mut names = Names::default();
    let mut left = MAX_BYTES;
    for name in files {
        check_allowed(name)?;
        names.add(name)?;
        let path = dir.join(name);
        let mut file = fs::File::open(&path).map_err(Error::io(&path))?;
        let mut start = Vec::with_capacity(512);
        Read::by_ref(&mut file).take(512).read_to_end(&mut start).map_err(Error::io(&path))?;
        if name != "theme.json" { check_content(name, &start)?; }
        // Media is compressed already; squeezing it again only costs time.
        let packs_well = [".json", ".hlsl", ".svg", ".bmp", ".wav", ".ttf", ".otf"].iter().any(|e| name.to_lowercase().ends_with(e));
        let method = if packs_well { CompressionMethod::Deflated } else { CompressionMethod::Stored };
        zip.start_file(name, SimpleFileOptions::default().compression_method(method)).map_err(zip_error)?;
        let copied = io::copy(&mut start.as_slice().chain(file).take(left + 1), &mut zip).map_err(Error::io(&path))?;
        left = left.checked_sub(copied).ok_or_else(|| Error::TooBig("over 512 MB".into()))?;
    }
    zip.finish().map_err(zip_error)?.flush().map_err(Error::io(out))
}

#[cfg(test)]
#[path = "package_tests.rs"]
mod tests;
