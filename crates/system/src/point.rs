//! Restore points and where they are kept.
use crate::data::{data_dir, restore_dir, write_atomic};
use crate::journal::Journal;
use crate::slot::{Data, Live, Slot};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const KEEP_POINTS: usize = 20;

/// Settings as they were at one moment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RestorePoint {
    /// File name without `.json`: `original`, or the time it was taken.
    pub id: String,
    /// Seconds since 1970, UTC.
    pub created: u64,
    pub values: Vec<Saved>,
}

/// `value: null` records that the setting did not exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub slot: Slot,
    pub value: Option<Data>,
    /// WinThemr had set this value when the point was taken.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ours: bool,
}

impl RestorePoint {
    pub fn is_original(&self) -> bool {
        self.id == "original"
    }
    pub(crate) fn get(&self, slot: &Slot) -> Option<&Saved> {
        self.values.iter().find(|s| s.slot == *slot)
    }
}

/// Every saved restore point, newest first; the original one comes last.
pub fn list_restore_points() -> Vec<RestorePoint> {
    Store::open().list()
}

/// How Windows was before WinThemr changed anything, once that was captured.
pub fn original() -> Option<RestorePoint> {
    Store::open().original()
}

/// The `restore` folder.
pub(crate) struct Store {
    dir: PathBuf,
    /// Where themes' files for Windows are kept, such as icons.
    pub made: PathBuf,
}

impl Store {
    pub fn open() -> Self {
        Self::at(restore_dir(), data_dir().join("applied"))
    }
    pub fn at(dir: PathBuf, made: PathBuf) -> Self {
        Self { dir, made }
    }

    pub fn original(&self) -> Option<RestorePoint> {
        load(&self.dir.join("original.json"))
    }

    pub fn list(&self) -> Vec<RestorePoint> {
        let mut points: Vec<RestorePoint> = self.point_files().iter().filter_map(|p| load(p)).collect();
        points.reverse();
        points.extend(self.original());
        points
    }

    /// Saves a restore point; the first one ever becomes the original. Nothing
    /// new is written when the newest point already says the same.
    pub fn save(&self, values: Vec<Saved>, now: std::time::Duration) -> anyhow::Result<RestorePoint> {
        self.keep_files(&values);
        let mut point = RestorePoint { id: "original".into(), created: now.as_secs(), values };
        let original = self.dir.join("original.json");
        if !original.exists() {
            write_atomic(&original, &serde_json::to_vec_pretty(&point)?)?;
            return Ok(point);
        }
        if let Some(newest) = self.list().into_iter().next().filter(|p| p.values == point.values) {
            return Ok(newest);
        }
        point.id = format!("{:013}", now.as_millis());
        write_atomic(&self.dir.join("points").join(format!("{}.json", point.id)), &serde_json::to_vec_pretty(&point)?)?;
        let files = self.point_files();
        for old in &files[..files.len().saturating_sub(KEEP_POINTS)] {
            let _ = std::fs::remove_file(old);
        }
        Ok(point)
    }

    /// Oldest first: ids are times, so names sort by age.
    fn point_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.dir.join("points"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        files
    }

    /// Plain copies of other programs' files, for people who want to look, and
    /// of the lock screen picture, which Windows may delete.
    fn keep_files(&self, values: &[Saved]) {
        for saved in values {
            match (&saved.slot, &saved.value) {
                (Slot::File { path }, Some(Data::Text(text))) => {
                    let copy = self.copy_of(path);
                    if !copy.exists() {
                        let _ = write_atomic(&copy, text.as_bytes());
                    }
                }
                (Slot::Live { what: Live::LockScreen }, Some(Data::Text(path))) => {
                    let copy = self.copy_of(path);
                    if !copy.exists() {
                        if let Ok(bytes) = std::fs::read(path) {
                            let _ = write_atomic(&copy, &bytes);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Windows deletes some of its own lock screen pictures, so there is a copy.
    pub fn usable(&self, slot: &Slot, value: Option<Data>) -> Option<Data> {
        if let (Slot::Live { what: Live::LockScreen }, Some(Data::Text(path))) = (slot, &value) {
            let copy = self.copy_of(path);
            if !Path::new(path).exists() && copy.exists() {
                return Some(Data::Text(copy.to_string_lossy().into_owned()));
            }
        }
        value
    }

    fn copy_of(&self, path: &str) -> PathBuf {
        let name = path.rsplit(['\\', '/']).next().unwrap_or("file");
        self.dir.join("files").join(format!("{:016x}-{name}", crate::data::fingerprint(path.as_bytes())))
    }

    /// `None` when it is missing or damaged.
    pub fn journal(&self) -> Option<Journal> {
        load(&self.dir.join("journal.json"))
    }
    pub fn save_journal(&self, journal: &Journal) -> anyhow::Result<()> {
        Ok(write_atomic(&self.dir.join("journal.json"), &serde_json::to_vec(journal)?)?)
    }

    /// Only one process changes settings at a time. Held until dropped.
    pub fn lock(&self) -> anyhow::Result<std::fs::File> {
        std::fs::create_dir_all(&self.dir)?;
        let file = std::fs::File::options().create(true).truncate(false).write(true).open(self.dir.join("lock"))?;
        file.lock()?;
        Ok(file)
    }

    /// Deletes files WinThemr made for a theme that nothing refers to any more.
    /// Their names start with a fingerprint, so a plain text search is enough.
    pub fn tidy(&self) {
        let mut notes = self.point_files();
        notes.extend([self.dir.join("original.json"), self.dir.join("journal.json")]);
        let notes: Vec<String> = notes.iter().filter_map(|f| std::fs::read_to_string(f).ok()).collect();
        for entry in std::fs::read_dir(&self.made).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let [wide, narrow] = crate::slot::as_hex(&name);
            if !notes.iter().any(|n| [&name, &wide, &narrow].iter().any(|name| n.contains(*name))) {
                let path = entry.path();
                let _ = if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
            }
        }
    }
}

fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}
