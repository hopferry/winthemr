//! First install, upgrade, repair and move, all through the same steps.
use crate::{error::{Code, Explain}, log, looks, manifest::{self, Installed}, payload::Payload, transaction::{self, Transaction}, version, win::{paths, process, registry, resource, shortcut, system}, Fail, OnProgress, Outcome, Progress};
use std::{cmp::Ordering, fs, path::{Path, PathBuf}, time::Duration};

#[derive(Debug, Clone)]
pub struct Options {
    pub dir: PathBuf,
    /// Look to apply afterwards; `None` leaves the desktop as it is.
    pub theme: Option<String>,
    pub autostart: bool,
    pub desktop_shortcut: bool,
    pub allow_downgrade: bool,
    /// Tests only, see [`crate::cli::Args::fail_at`].
    pub fail_at: Option<String>,
}

pub struct Current {
    pub dir: PathBuf,
    pub version: String,
    pub autostart: bool,
    pub desktop_shortcut: bool,
}

/// The installed copy, if there is a working entry for one.
pub fn current() -> Option<Current> {
    let found = registry::existing().filter(|e| Installed::find(&e.dir).is_some())?;
    Some(Current {
        autostart: registry::autostart(&found.dir),
        desktop_shortcut: paths::desktop_shortcut().is_some_and(|p| p.exists()),
        dir: found.dir, version: found.version,
    })
}

pub fn set_autostart(dir: &Path, on: bool) -> bool {
    if on { registry::set_autostart(dir).is_ok() } else { registry::remove_autostart(dir); true }
}

/// Why `dir` can't be used, or `None` if it can.
pub fn problem_with(dir: &Path, needed: u64) -> Option<Fail> {
    let bad = |text: &str| Some(Fail::new(Code::BadArguments, text));
    if !dir.is_absolute() || dir.parent().is_none() { return bad("Please choose a normal folder, such as C:\\Apps\\WinThemr."); }
    if dir.is_file() { return bad("That is a file. Please choose a folder."); }
    let has_files = fs::read_dir(dir).is_ok_and(|mut d| d.next().is_some());
    if has_files && Installed::find(dir).is_none() && transaction::work_folders(dir).is_empty() {
        return bad("That folder already has other files in it. Please choose an empty one.");
    }
    if system::free_space(dir).is_some_and(|free| free < needed + 64 * 1024 * 1024) {
        return Some(Fail::new(Code::DiskFull, "There isn't enough free space on that drive."));
    }
    None
}

/// Installs and returns warnings in plain words. On `Err` nothing has changed.
pub fn run(options: &Options, payload: &Payload, progress: OnProgress) -> Outcome<Vec<String>> {
    let (dir, new_version) = (&options.dir, &payload.header.version);
    let logged = std::cell::Cell::new("");
    let step = |percent, label| {
        if logged.replace(label) != label { log::line(label); }
        progress(Progress { percent, label })
    };
    log::line(format!("installing {new_version} ({}) to {}", payload.header.arch, dir.display()));
    transaction::recover(dir);
    let before = registry::existing().filter(|e| Installed::find(&e.dir).is_some());
    if let Some(old) = &before {
        log::line(format!("found {} in {}", old.version, old.dir.display()));
        if version::compare(new_version, &old.version) == Ordering::Less && !options.allow_downgrade {
            return Err(Fail::new(Code::NewerInstalled, format!("A newer version of WinThemr ({}) is already installed.", old.version)));
        }
    }
    if let Some(problem) = problem_with(dir, payload.header.total_size()) { return Err(problem); }

    let transaction = Transaction::begin(dir).explain("Setup can't write to that folder.")?;
    let old_dir = before.as_ref().map_or(dir, |e| &e.dir);
    let mut undo = Undo { transaction: Some(transaction), snapshot: None, shortcuts: vec![], restart: None };
    let result = change_everything(options, payload, old_dir, &mut undo, &step);
    let bytes = match result {
        Ok(bytes) => bytes,
        Err(fail) => { log::line(format!("failed, undoing: {fail}")); undo.run(); return Err(fail); }
    };
    log::line(format!("{bytes} bytes installed"));

    let mut warnings = Vec::new();
    if !undo.transaction.take().unwrap().commit().unwrap_or(false) {
        log::line("an old file is still in use; the next setup removes it");
    }
    if !paths::same(old_dir, dir) { crate::uninstall::remove_program_files(old_dir); }
    system::refresh_file_types();

    if undo.restart.is_some() || options.theme.is_some() {
        step(88, if options.theme.is_some() { "Painting your desktop" } else { "Starting WinThemr again" });
        if let Err(e) = process::start(&dir.join(manifest::ENGINE), &[]) {
            log::line(format!("engine didn't start: {e}"));
            warnings.push("WinThemr is installed, but its background part didn't start.".into());
        } else if let Some(id) = &options.theme { warnings.extend(looks::apply(id)); }
    }
    for warning in &warnings { log::line(format!("warning: {warning}")); }
    step(100, "Done");
    Ok(warnings)
}

fn change_everything(options: &Options, payload: &Payload, old_dir: &Path, undo: &mut Undo, step: &dyn Fn(u32, &'static str)) -> Outcome<u64> {
    let dir = &options.dir;
    let transaction = undo.transaction.as_ref().unwrap();
    let staging = transaction.staging();
    step(2, "Unpacking");
    let unpacking = std::cell::Cell::new(2);
    payload.extract(&staging, &|done| {
        let percent = 2 + (done * 53.0) as u32;
        if percent > unpacking.replace(percent) { step(percent, "Unpacking"); }
    })?;
    add_uninstaller(&staging.join(manifest::UNINSTALLER))?;
    let mut files: Vec<String> = payload.header.files.iter().map(|f| f.path.clone()).collect();
    files.extend([manifest::UNINSTALLER.into(), manifest::FILE.into()]);
    let installed = Installed { version: payload.header.version.clone(), files: files.clone() };
    fs::write(staging.join(manifest::FILE), serde_json::to_vec_pretty(&installed).unwrap()).explain("Setup couldn't write its files.")?;
    let bytes = files.iter().filter_map(|f| fs::metadata(staging.join(f)).ok()).map(|m| m.len()).sum();

    step(58, "Closing the old version");
    for home in homes(dir, old_dir) {
        if !process::close_studio(home) { return Err(Fail::new(Code::StillRunning, "WinThemr is still open. Please close it and try again.")); }
        let hook = home.join(manifest::HOOK);
        if hook.is_file() {
            if let Err(e) = process::run(&hook, &["detach"], Duration::from_secs(15)) { log::line(format!("hook detach: {e}")); }
        }
        if process::stop_engine(home) { undo.restart = Some(home.join(manifest::ENGINE)); }
        process::end_helpers(home);
    }

    step(68, "Moving in");
    let stale: Vec<String> = Installed::find(dir).map(|old| old.files).unwrap_or_default().into_iter().filter(|f| !files.contains(f)).collect();
    transaction.swap(&files, &stale).explain("Setup couldn't replace the program files.")?;
    if options.fail_at.as_deref() == Some("crash") { std::process::abort(); }
    fail_here(options, "files")?;

    step(80, "Telling Windows");
    const REGISTER: &str = "Setup couldn't register WinThemr with Windows.";
    undo.snapshot = Some(registry::Snapshot::take());
    registry::write_uninstall_entry(dir, &payload.header.version, bytes).explain(REGISTER)?;
    registry::write_file_type(dir).explain(REGISTER)?;
    if options.autostart { registry::set_autostart(dir).explain(REGISTER)?; } else { homes(dir, old_dir).for_each(registry::remove_autostart); }
    let studio = dir.join(manifest::STUDIO);
    for (link, wanted) in [(paths::start_menu_shortcut(), true), (paths::desktop_shortcut(), options.desktop_shortcut)] {
        let Some(link) = link else { continue };
        undo.shortcuts.push((link.clone(), fs::read(&link).ok()));
        if wanted { shortcut::create(&link, &studio, "Make Windows yours").explain("Setup couldn't create the shortcut.")?; }
        else if link.exists() { let _ = fs::remove_file(&link); }
    }
    fail_here(options, "registry")?;
    Ok(bytes)
}

/// The new folder, and the previous one if WinThemr is moving.
fn homes<'a>(dir: &'a Path, old_dir: &'a Path) -> impl Iterator<Item = &'a Path> {
    [Some(dir), (!paths::same(dir, old_dir)).then_some(old_dir)].into_iter().flatten()
}

fn fail_here(options: &Options, point: &str) -> Outcome<()> {
    if options.fail_at.as_deref() == Some(point) { return Err(Fail::because("Setup was asked to fail.", point)); }
    Ok(())
}

/// The uninstaller is this exe without the payload.
fn add_uninstaller(to: &Path) -> Outcome<()> {
    const MESSAGE: &str = "Setup couldn't create the uninstaller.";
    let own = std::env::current_exe().explain(MESSAGE)?;
    fs::copy(own, to).explain(MESSAGE)?;
    if resource::embedded().is_some() {
        // Only wastes disk space if it fails, but a half-written exe would not start.
        if let Err(e) = resource::write(to, None) {
            log::line(format!("uninstaller keeps the payload: {e}"));
            fs::copy(std::env::current_exe().explain(MESSAGE)?, to).explain(MESSAGE)?;
        }
    }
    Ok(())
}

/// Everything needed to go back to the moment before setup started.
struct Undo {
    transaction: Option<Transaction>,
    snapshot: Option<registry::Snapshot>,
    shortcuts: Vec<(PathBuf, Option<Vec<u8>>)>,
    /// The engine that was running before.
    restart: Option<PathBuf>,
}

impl Undo {
    fn run(self) {
        for (link, before) in self.shortcuts {
            let _ = match before { Some(bytes) => fs::write(link, bytes), None => fs::remove_file(link) };
        }
        if let Some(snapshot) = self.snapshot { snapshot.put_back(); }
        if let Some(transaction) = self.transaction { transaction.rollback(); }
        if let Some(engine) = self.restart { let _ = process::start(&engine, &[]); }
        system::refresh_file_types();
    }
}
