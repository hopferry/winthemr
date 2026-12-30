//! What setup writes to the registry (current user only), with undo.
use super::paths;
use crate::manifest;
use std::path::{Path, PathBuf};
use windows_registry::{Key, Result, Value, CURRENT_USER};

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\WinThemr";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// The engine's check at the next sign-in, see `runtime/whole.rs` there.
const RUN_ONCE: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
/// Task Manager's on/off switch for the entry above.
const STARTUP_APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const EXTENSION: &str = r"Software\Classes\.winthemr";
const FILE_TYPE: &str = r"Software\Classes\WinThemr.Theme";
const TYPE_NAME: &str = "WinThemr.Theme";
const APP: &str = "WinThemr";

/// Setup's entry under Settings > Apps.
pub struct Existing { pub dir: PathBuf, pub version: String }

pub fn existing() -> Option<Existing> {
    let key = CURRENT_USER.open(UNINSTALL).ok()?;
    let dir = PathBuf::from(key.get_string("InstallLocation").ok().filter(|d| !d.is_empty())?);
    Some(Existing { dir, version: key.get_string("DisplayVersion").unwrap_or_default() })
}

pub fn write_uninstall_entry(dir: &Path, version: &str, bytes: u64) -> Result<()> {
    let key = CURRENT_USER.create(UNINSTALL)?;
    let exe = dir.join(manifest::UNINSTALLER);
    let (y, m, d) = crate::log::date(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
    for (name, value) in [
        ("DisplayName", APP.to_string()),
        ("DisplayVersion", version.to_string()),
        ("Publisher", "WinThemr contributors".into()),
        ("DisplayIcon", format!("{},0", dir.join(manifest::STUDIO).display())),
        ("InstallLocation", dir.display().to_string()),
        ("InstallDate", format!("{y:04}{m:02}{d:02}")),
        ("UninstallString", format!("\"{}\" --uninstall", exe.display())),
        ("QuietUninstallString", format!("\"{}\" --uninstall --silent", exe.display())),
        ("URLInfoAbout", "https://github.com/hopferry/winthemr".into()),
        ("HelpLink", "https://github.com/hopferry/winthemr/issues".into()),
    ] { key.set_string(name, value)?; }
    key.set_u32("EstimatedSize", (bytes / 1024) as u32)?;
    key.set_u32("NoModify", 1)?;
    key.set_u32("NoRepair", 1)
}

pub fn write_file_type(dir: &Path) -> Result<()> {
    let studio = dir.join(manifest::STUDIO);
    let kind = CURRENT_USER.create(FILE_TYPE)?;
    kind.set_string("", "WinThemr theme")?;
    kind.create("DefaultIcon")?.set_string("", format!("\"{}\"", dir.join(manifest::THEME_ICON).display()))?;
    kind.create(r"shell\open\command")?.set_string("", format!("\"{}\" \"%1\"", studio.display()))?;
    let extension = CURRENT_USER.create(EXTENSION)?;
    extension.set_string("", TYPE_NAME)?;
    extension.create("OpenWithProgids")?.set_string(TYPE_NAME, "")
}

/// True if WinThemr starts with Windows from `dir`.
pub fn autostart(dir: &Path) -> bool { run_command().is_some_and(|c| starts_from(&c, dir)) }

fn run_command() -> Option<String> { CURRENT_USER.open(RUN).ok()?.get_string(APP).ok() }

fn starts_from(command: &str, dir: &Path) -> bool {
    let exe = command.trim_start().strip_prefix('"').and_then(|c| c.split('"').next()).unwrap_or(command);
    paths::is_inside(Path::new(exe), dir)
}

pub fn set_autostart(dir: &Path) -> Result<()> {
    CURRENT_USER.create(RUN)?.set_string(APP, format!("\"{}\"", dir.join(manifest::ENGINE).display()))
}

/// Takes away everything that still points to `dir`; other programs' values stay.
pub fn remove_all(dir: &Path) {
    if existing().is_none_or(|e| paths::same(&e.dir, dir)) { let _ = CURRENT_USER.remove_tree(UNINSTALL); }
    remove_autostart(dir);
    // A "no" to starting with Windows can be left without anything to start.
    if run_command().is_none() {
        if let Ok(key) = CURRENT_USER.options().read().write().open(STARTUP_APPROVED) { let _ = key.remove_value(APP); }
    }
    if let Ok(key) = CURRENT_USER.options().read().write().open(RUN_ONCE) {
        if key.get_string(APP).is_ok_and(|c| starts_from(&c, dir)) { let _ = key.remove_value(APP); }
    }
    let command = CURRENT_USER.open(format!(r"{FILE_TYPE}\shell\open\command")).and_then(|k| k.get_string("")).unwrap_or_default();
    if !command.is_empty() && !starts_from(&command, dir) { return; }
    let _ = CURRENT_USER.remove_tree(FILE_TYPE);
    if let Ok(key) = CURRENT_USER.options().read().write().open(EXTENSION) {
        if let Ok(progids) = CURRENT_USER.options().read().write().open(format!(r"{EXTENSION}\OpenWithProgids")) {
            let _ = progids.remove_value(TYPE_NAME);
        }
        if key.get_string("").is_ok_and(|v| v == TYPE_NAME) { let _ = key.remove_value(""); }
    }
    remove_if_empty(&format!(r"{EXTENSION}\OpenWithProgids"));
    remove_if_empty(EXTENSION);
}

pub fn remove_autostart(dir: &Path) {
    if !autostart(dir) { return; }
    for path in [RUN, STARTUP_APPROVED] {
        if let Ok(key) = CURRENT_USER.options().read().write().open(path) { let _ = key.remove_value(APP); }
    }
}

fn remove_if_empty(path: &str) {
    let empty = CURRENT_USER.open(path).is_ok_and(|k| k.keys().is_ok_and(|mut i| i.next().is_none()) && k.values().is_ok_and(|mut i| i.next().is_none()));
    if empty { let _ = CURRENT_USER.remove_tree(path); }
}

/// The keys above as they were, so a failed install can put them back.
pub struct Snapshot { trees: Vec<(&'static str, Option<Tree>)>, run: Option<String> }
struct Tree { values: Vec<(String, Value)>, keys: Vec<(String, Tree)> }

impl Snapshot {
    pub fn take() -> Self {
        let trees = [UNINSTALL, EXTENSION, FILE_TYPE].map(|p| (p, CURRENT_USER.open(p).ok().map(|k| read(&k))));
        Self { trees: trees.into(), run: run_command() }
    }
    pub fn put_back(&self) {
        for (path, tree) in &self.trees {
            let _ = CURRENT_USER.remove_tree(path);
            if let Some(tree) = tree { let _ = CURRENT_USER.create(path).and_then(|k| write(&k, tree)); }
        }
        let Ok(run) = CURRENT_USER.create(RUN) else { return };
        let _ = match &self.run { Some(v) => run.set_string(APP, v), None => run.remove_value(APP) };
    }
}

fn read(key: &Key) -> Tree {
    let values = key.values().map(|v| v.collect()).unwrap_or_default();
    let names: Vec<String> = key.keys().map(|k| k.collect()).unwrap_or_default();
    Tree { values, keys: names.into_iter().filter_map(|n| key.open(&n).ok().map(|k| (n, read(&k)))).collect() }
}
fn write(key: &Key, tree: &Tree) -> Result<()> {
    for (name, value) in &tree.values { key.set_value(name, value)?; }
    for (name, child) in &tree.keys { write(&key.create(name)?, child)?; }
    Ok(())
}
