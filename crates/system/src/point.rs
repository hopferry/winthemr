//! Restore points and where they are kept.
use crate::data::restore_dir;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Settings as they were at one moment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RestorePoint {
    /// File name without `.json`: `original`, or the time it was taken.
    pub id: String,
    /// Seconds since 1970, UTC.
    pub created: u64,
}

impl RestorePoint {
    pub fn is_original(&self) -> bool {
        self.id == "original"
    }
}

/// Every saved restore point, newest first; the original one comes last.
pub fn list_restore_points() -> Vec<RestorePoint> {
    let mut points: Vec<RestorePoint> = std::fs::read_dir(restore_dir().join("points"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| load(&e.path()))
        .collect();
    points.sort_by(|a, b| (b.created, &b.id).cmp(&(a.created, &a.id)));
    points.extend(original());
    points
}

/// How Windows was before WinThemr changed anything, once that was captured.
pub fn original() -> Option<RestorePoint> {
    load(&restore_dir().join("original.json"))
}

fn load(path: &Path) -> Option<RestorePoint> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}
