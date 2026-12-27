//! Swaps program files so that either all of them change or none do.
//!
//! New files are first written to a work folder inside the program folder, so
//! every later step is a rename on the same drive. Files are renamed one by
//! one because Windows allows that even while a DLL is still loaded. If setup
//! is killed half way, the next run finds the work folder and undoes it.
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, thread, time::Duration};

const PREFIX: &str = ".setup-";
/// Every new file that was moved into place, one path per line.
const JOURNAL: &str = "added.txt";
/// Exists once the new files are final.
const COMMITTED: &str = "committed";

pub struct Transaction {
    dir: PathBuf,
    work: PathBuf,
    /// Folders that did not exist before, outermost first.
    created: Vec<PathBuf>,
}

impl Transaction {
    pub fn begin(dir: &Path) -> io::Result<Self> {
        recover(dir);
        let created = create_dirs(dir)?;
        let work = dir.join(format!("{PREFIX}{:08x}", std::process::id() ^ clock()));
        let this = Self { dir: dir.into(), work, created };
        for part in ["new", "old"] {
            if let Err(e) = fs::create_dir_all(this.work.join(part)) { this.rollback(); return Err(e); }
        }
        hide(&this.work);
        Ok(this)
    }

    /// Where the new files have to be written before [`swap`](Self::swap).
    pub fn staging(&self) -> PathBuf { self.work.join("new") }

    /// Moves `new` in, and `stale` files of the previous version out.
    pub fn swap(&self, new: &[String], stale: &[String]) -> io::Result<()> {
        let mut journal = fs::File::create(self.work.join(JOURNAL))?;
        for path in stale.iter().chain(new) {
            let current = self.dir.join(path);
            if current.symlink_metadata().is_ok() { rename(&current, &self.work.join("old").join(path))?; }
        }
        for path in new {
            writeln!(journal, "{path}")?;
            journal.sync_data()?;
            rename(&self.staging().join(path), &self.dir.join(path))?;
        }
        Ok(())
    }

    /// Makes the new files final. Returns false if old files are still in use
    /// and stay in the hidden work folder until the next run.
    pub fn commit(self) -> io::Result<bool> {
        fs::write(self.work.join(COMMITTED), "")?;
        Ok(remove_dir(&self.work))
    }

    pub fn rollback(self) {
        undo(&self.dir, &self.work);
        for dir in self.created.iter().rev() { let _ = fs::remove_dir(dir); }
    }
}

/// Finishes or undoes what an interrupted run left behind.
pub fn recover(dir: &Path) {
    for work in work_folders(dir) {
        if work.join(COMMITTED).exists() { remove_dir(&work); } else { undo(dir, &work); }
    }
}

pub fn work_folders(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(PREFIX) && e.path().is_dir())
        .map(|e| e.path()).collect()
}

fn undo(dir: &Path, work: &Path) {
    for path in fs::read_to_string(work.join(JOURNAL)).unwrap_or_default().lines() {
        // Still in staging means the move never happened.
        if !work.join("new").join(path).exists() {
            let _ = retry(|| fs::remove_file(dir.join(path)));
            remove_empty_parents(dir, path);
        }
    }
    restore_tree(&work.join("old"), dir);
    remove_dir(work);
}

fn restore_tree(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).into_iter().flatten().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() { restore_tree(&entry.path(), &target) } else { let _ = rename(&entry.path(), &target); }
    }
}

/// Removes the folders of `path` that are now empty, but never `dir` itself.
pub fn remove_empty_parents(dir: &Path, path: &str) {
    let mut parent = Path::new(path).parent();
    while let Some(p) = parent.filter(|p| !p.as_os_str().is_empty()) {
        if fs::remove_dir(dir.join(p)).is_err() { break; }
        parent = p.parent();
    }
}

fn rename(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(parent) = to.parent() { fs::create_dir_all(parent)?; }
    retry(|| fs::rename(from, to))
}

/// Virus scanners often hold a new file open for a moment.
pub fn retry<T>(action: impl Fn() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..12 {
        match action() {
            Err(e) if e.kind() != io::ErrorKind::NotFound => thread::sleep(Duration::from_millis(120)),
            result => return result,
        }
    }
    action()
}

pub fn remove_dir(dir: &Path) -> bool {
    let _ = retry(|| fs::remove_dir_all(dir));
    !dir.exists()
}

fn create_dirs(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut missing: Vec<PathBuf> = dir.ancestors().take_while(|p| !p.exists()).map(Path::to_path_buf).collect();
    missing.reverse();
    fs::create_dir_all(dir)?;
    Ok(missing)
}

fn clock() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros() as u32)
}

#[cfg(windows)]
fn hide(path: &Path) { crate::win::system::hide(path) }
#[cfg(not(windows))]
fn hide(_: &Path) {}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("winthemr-{name}-{}-{}", std::process::id(), clock()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn read(p: PathBuf) -> String { fs::read_to_string(p).unwrap() }
    fn list(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

    fn prepared() -> (PathBuf, Transaction) {
        let dir = temp("txn");
        for (f, text) in [("a", "old a"), ("gone", "old gone"), ("mine.txt", "user")] { fs::write(dir.join(f), text).unwrap(); }
        let t = Transaction::begin(&dir).unwrap();
        fs::create_dir_all(t.staging().join("sub")).unwrap();
        fs::write(t.staging().join("a"), "new a").unwrap();
        fs::write(t.staging().join("sub/b"), "new b").unwrap();
        (dir, t)
    }
    fn assert_untouched(dir: &Path) {
        assert_eq!(read(dir.join("a")), "old a");
        assert_eq!(read(dir.join("gone")), "old gone");
        assert_eq!(read(dir.join("mine.txt")), "user");
        assert_eq!(fs::read_dir(dir).unwrap().count(), 3);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn commit_replaces_only_named_files() {
        let (dir, t) = prepared();
        t.swap(&list(&["a", "sub/b"]), &list(&["gone"])).unwrap();
        assert!(t.commit().unwrap());
        assert_eq!((read(dir.join("a")), read(dir.join("sub/b"))), ("new a".into(), "new b".into()));
        assert!(!dir.join("gone").exists() && dir.join("mine.txt").exists() && work_folders(&dir).is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn rollback_restores_everything() {
        let (dir, t) = prepared();
        t.swap(&list(&["a", "sub/b"]), &list(&["gone"])).unwrap();
        t.rollback();
        assert_untouched(&dir);
    }
    #[test]
    fn an_interrupted_run_is_undone_later() {
        let (dir, t) = prepared();
        // "missing" was never staged, so the swap stops in the middle.
        assert!(t.swap(&list(&["a", "missing", "sub/b"]), &list(&["gone"])).is_err());
        drop(t);
        recover(&dir);
        assert_untouched(&dir);
    }
    #[test]
    fn a_failed_first_install_leaves_no_folder() {
        let root = temp("fresh");
        let t = Transaction::begin(&root.join("x/y")).unwrap();
        fs::write(t.staging().join("a"), "1").unwrap();
        t.swap(&list(&["a"]), &[]).unwrap();
        t.rollback();
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        fs::remove_dir_all(root).unwrap();
    }
}
