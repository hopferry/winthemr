//! Shortcuts and folders on the desktop, and shortcuts in the Start menu.
use crate::slot::Data;
use anyhow::Context;
use std::fs::Metadata;
use std::io::{ErrorKind, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use windows::core::{w, GUID, HSTRING, PWSTR};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    SHChangeNotify, SHGetKnownFolderPath, SHGetSetFolderCustomSettings, FCSM_ICONFILE, FOLDERID_Programs, FOLDERID_Startup, FOLDERID_UserPinned, FCS_FORCEWRITE, KF_FLAG_DEFAULT, SHCNE_UPDATEITEM, SHCNF_FLUSH,
    SHCNF_PATHW, SHFOLDERCUSTOMSETTINGS,
};

/// Real shortcuts take a few kilobytes.
const LARGEST: u64 = 64 * 1024;

/// Web addresses (`.url`) are left out: Explorer only looks at their icon again
/// at the next sign-in, so it would come late and stay late.
pub fn shortcuts(folder: &GUID) -> Vec<String> {
    files(known_folder(folder).as_deref(), is_shortcut)
}

fn is_shortcut(path: &Path, m: &Metadata) -> bool {
    m.is_file() && m.len() <= LARGEST && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
}

/// Not hidden, and not a link to somewhere else.
fn is_plain_folder(m: &Metadata) -> bool {
    m.is_dir() && m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_REPARSE_POINT.0) == 0
}

/// The user's own Start menu with its folders, without what starts at sign-in.
pub fn start_menu() -> Vec<String> {
    const DEEPEST: usize = 4;
    fn look(folder: &Path, skip: Option<&Path>, depth: usize, found: &mut Vec<String>) {
        found.extend(files(Some(folder), is_shortcut));
        if depth == DEEPEST { return; }
        for inside in files(Some(folder), |_, m| is_plain_folder(m)) {
            if skip != Some(Path::new(&inside)) { look(Path::new(&inside), skip, depth + 1, found); }
        }
    }
    let mut found = vec![];
    if let Some(programs) = known_folder(&FOLDERID_Programs) { look(&programs, known_folder(&FOLDERID_Startup).as_deref(), 0, &mut found); }
    found
}

/// What Windows made for programs on the taskbar: copies of other shortcuts.
pub fn pins() -> Vec<String> {
    files(known_folder(&FOLDERID_UserPinned).map(|f| f.join("TaskBar")).as_deref(), is_shortcut)
}

pub fn folders(folder: &GUID) -> Vec<String> {
    files(known_folder(folder).as_deref(), |_, m| is_plain_folder(m))
}

fn files(folder: Option<&Path>, wanted: impl Fn(&Path, &Metadata) -> bool) -> Vec<String> {
    let entries = folder.and_then(|f| std::fs::read_dir(f).ok()).into_iter().flatten().flatten();
    let mut paths: Vec<String> = entries
        .filter(|e| e.metadata().is_ok_and(|m| wanted(&e.path(), &m)))
        .filter_map(|e| e.path().to_str().map(String::from))
        .collect();
    paths.sort();
    paths
}

/// Where it really is: people and OneDrive move it.
fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: the string is copied and then freed once.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0 as *const _));
        text.ok().map(PathBuf::from)
    }
}

pub fn read(path: &str) -> anyhow::Result<Option<Data>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(Data::bytes(&bytes))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Writes into the file itself: Explorer would take a new one for another icon
/// and lose its place on the desktop.
pub fn write(path: &str, value: &Data) -> anyhow::Result<()> {
    let bytes = value.as_bytes().context("not a file")?;
    let changed = std::fs::metadata(path)?.modified()?;
    let mut file = std::fs::File::options().write(true).open(path)?;
    // Never empty in between: the PC could go off right then.
    file.write_all(&bytes)?;
    file.set_len(bytes.len() as u64)?;
    file.sync_all()?;
    // The date is the user's, not ours; a desktop can be sorted by it.
    let _ = file.set_modified(changed);
    drop(file);
    refresh(path);
    Ok(())
}

pub fn read_folder(path: &str) -> anyhow::Result<Option<Data>> {
    let folder = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let ini = match std::fs::read(Path::new(path).join("desktop.ini")) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    Ok(Some(Data::folder(ini.as_deref(), folder.file_attributes() & FILE_ATTRIBUTE_READONLY.0 != 0)))
}

pub fn write_folder(path: &str, ini: Option<&[u8]>, read_only: bool) -> anyhow::Result<()> {
    let file = Path::new(path).join("desktop.ini");
    let folder = std::fs::metadata(path)?;
    let changed = folder.modified()?;
    if file.exists() {
        std::fs::remove_file(&file)?;
    }
    if let Some(ini) = ini {
        // Hidden from the start, like the ones Windows makes.
        let mut new = std::fs::File::options();
        new.write(true).create_new(true).attributes((FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM).0);
        new.open(&file)?.write_all(ini)?;
    }
    let flag = FILE_ATTRIBUTE_READONLY.0;
    let attributes = folder.file_attributes() & !flag | if read_only { flag } else { 0 };
    // SAFETY: the path lives through the call.
    unsafe { SetFileAttributesW(&HSTRING::from(path), FILE_FLAGS_AND_ATTRIBUTES(attributes))? };
    // The date of the folder is the user's as well.
    let _ = std::fs::File::options().write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0).open(path).and_then(|f| f.set_modified(changed));
    forget_folder_looks();
    refresh(path);
    Ok(())
}

/// Explorer remembers which folders have no picture of their own, and a notice
/// about one does not change its mind. It forgets all of that when Windows' own
/// function gives any folder a picture, so one of ours gets it for a moment.
/// The function is not used on the user's folders: it writes files its own way,
/// and those could not be put back exactly.
fn forget_folder_looks() {
    let ours = std::env::temp_dir().join(format!("winthemr-look-{}", std::process::id()));
    if std::fs::create_dir_all(&ours).is_err() {
        return;
    }
    let mut look = SHFOLDERCUSTOMSETTINGS {
        dwSize: size_of::<SHFOLDERCUSTOMSETTINGS>() as u32,
        dwMask: FCSM_ICONFILE,
        // Only read, in spite of its type.
        pszIconFile: PWSTR(w!("shell32.dll").0.cast_mut()),
        ..Default::default()
    };
    // SAFETY: `look` and the path live through the call.
    let _ = unsafe { SHGetSetFolderCustomSettings(&mut look, &HSTRING::from(ours.as_path()), FCS_FORCEWRITE) };
    let _ = std::fs::remove_dir_all(&ours);
}

/// Explorer looks at it again. FLUSH waits until it has.
fn refresh(path: &str) {
    let name = HSTRING::from(path);
    // SAFETY: the path lives through the call.
    unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSH, Some(name.as_ptr().cast()), None) };
}
