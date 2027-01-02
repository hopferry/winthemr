//! Puts Windows back, then removes what setup installed and nothing else.
use crate::{error::Code, log, manifest::{self, Installed}, transaction::{self, retry}, win::{cleanup, paths, process, registry, system}, Fail, OnProgress, Outcome, Progress};
use std::{fs, path::{Path, PathBuf}, time::Duration};

pub struct Options {
    pub dir: PathBuf,
    /// Also delete themes and settings.
    pub remove_data: bool,
}

/// What a person made or decided. The rest of the data folder only matters
/// while WinThemr is installed; a kept `state.json` would even bring the old
/// look back after a new install.
const USER_DATA: [&str; 3] = ["library", "notes.json", "allowed.json"];

/// Undo records, and files that changed settings still point to.
const NEEDED_TO_RESTORE: [&str; 2] = ["restore", "applied"];

/// Where the copy to remove lives: next to this exe, or where Windows says.
pub fn find() -> Option<PathBuf> {
    let own = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    own.filter(|d| d.join(manifest::FILE).is_file()).or_else(|| registry::existing().map(|e| e.dir))
}

pub struct Removed {
    /// What the person should know, in plain words.
    pub notes: Vec<String>,
    /// 0, or a [`Code`] when WinThemr is gone but something was left.
    pub exit_code: i32,
}

/// `Err` means that nothing was removed.
pub fn run(options: &Options, progress: OnProgress) -> Outcome<Removed> {
    let dir = &options.dir;
    let step = |percent, label| { log::line(label); progress(Progress { percent, label }) };
    log::line(format!("uninstalling from {}", dir.display()));
    transaction::recover(dir);
    // A current folder can't be deleted, and it may well be this one.
    let _ = std::env::set_current_dir(std::env::temp_dir());

    step(5, "Closing WinThemr");
    if !process::close_studio(dir) { return Err(Fail::new(Code::StillRunning, "WinThemr is still open. Please close it and try again.")); }

    step(20, "Putting your desktop back");
    // Before anything is deleted: cursors and sounds in use are in the data folder.
    let (mut notes, restored) = restore_windows(dir);

    step(65, "Removing WinThemr");
    for link in [paths::start_menu_shortcut(), paths::desktop_shortcut()].into_iter().flatten() {
        let _ = retry(|| fs::remove_file(&link));
    }
    registry::remove_all(dir);
    process::forget_sign_in();
    let clean = remove_program_files(dir);
    system::refresh_file_types();

    step(88, "Tidying up");
    remove_data(options.remove_data, restored);
    step(100, "Done");
    if !clean {
        notes.push(format!("A few files in {} are still in use. You can delete them after a restart.", dir.display()));
    } else if dir.exists() {
        notes.push(format!("Your own files in {} were kept.", dir.display()));
    }
    Ok(Removed { notes, exit_code: if !restored { Code::NotRestored as i32 } else if !clean { Code::LeftOvers as i32 } else { 0 } })
}

/// Works through every way there is: the user's desktop matters more than a
/// tidy uninstall, and the engine may be the very thing that is broken.
/// Returns notes, and whether everything is back.
fn restore_windows(dir: &Path) -> (Vec<String>, bool) {
    let hook = dir.join(manifest::HOOK);
    if hook.is_file() {
        if let Err(e) = process::run(&hook, &["detach"], Duration::from_secs(15)) { log::line(format!("hook detach: {e}")); }
    }
    process::stop_engine(dir);
    let engine = process::run(&dir.join(manifest::ENGINE), &["restore"], Duration::from_secs(60));
    if engine.is_ok() && !still_changed() { return (vec![], true); }
    log::line(format!("engine restore: {engine:?}; restoring from setup"));
    let mut notes = winthemr_system::restore_windows();
    for note in &notes { log::line(format!("restore: {note}")); }
    let restored = !still_changed();
    if !restored {
        notes.push(format!("Some Windows settings could not be put back. What they were is kept in {}. Installing WinThemr again lets you retry.", winthemr_system::data_dir().join("restore").display()));
    }
    (notes, restored)
}

/// Whether the undo records still list settings that WinThemr changed, or can't
/// be read. They are the only proof: a restore may work for some settings only.
fn still_changed() -> bool {
    let folder = winthemr_system::data_dir().join("restore");
    let read = |name: &str| fs::read(folder.join(name)).ok().map(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes));
    match (read("journal.json"), read("original.json")) {
        (Some(Ok(journal)), _) => journal["entries"].as_array().is_some_and(|e| !e.is_empty()),
        (Some(Err(_)), _) | (None, Some(Err(_))) => true,
        (None, _) => false,
    }
}

/// Deletes the files listed in `install.json`. False if some are stuck.
pub(crate) fn remove_program_files(dir: &Path) -> bool {
    process::end_helpers(dir);
    process::stop_engine(dir);
    let mut clean = true;
    let files = Installed::find(dir).map(|i| i.files).unwrap_or_default();
    for file in &files {
        let path = dir.join(file);
        if !path.exists() { continue; }
        // A running exe or loaded DLL can't be deleted, but it can be moved away.
        if fs::remove_file(&path).is_err() && !cleanup::move_away(&path) && retry(|| fs::remove_file(&path)).is_err() {
            log::line(format!("couldn't remove {}", path.display()));
            clean = false;
        }
        transaction::remove_empty_parents(dir, file);
    }
    for work in transaction::work_folders(dir) {
        if !transaction::remove_dir(&work) { cleanup::move_away(&work); }
    }
    let _ = fs::remove_dir(dir);
    clean
}

fn remove_data(everything: bool, restored: bool) {
    let data = paths::data_dir();
    // Somebody may have pointed `WINTHEMR_DATA` at a folder with other things in it.
    if !paths::same(&data, &paths::local_app_data().join("WinThemr")) { log::line("the data folder was moved, so it stays"); return; }
    for entry in fs::read_dir(&data).into_iter().flatten().flatten() {
        if !restored && NEEDED_TO_RESTORE.iter().any(|name| entry.file_name() == *name) { continue; }
        if !everything && USER_DATA.iter().any(|name| entry.file_name() == *name) { continue; }
        let path = entry.path();
        let gone = if path.is_dir() { transaction::remove_dir(&path) } else { fs::remove_file(&path).is_ok() };
        // The studio's browser needs a few seconds to let go of its files.
        if !gone { cleanup::later(if everything && restored { &data } else { &path }); }
    }
    let _ = fs::remove_dir(&data);
}
