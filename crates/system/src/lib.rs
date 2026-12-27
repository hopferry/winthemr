//! Changes Windows settings for a theme and puts them back exactly.
//!
//! * [`capture`] reads every setting WinThemr may touch and saves it as a
//!   restore point. The first one ever is kept as `restore\original.json`.
//! * [`apply`] changes what the theme asks for. It never fails as a whole: it
//!   returns plain-language warnings for the parts it could not do. It takes
//!   the original restore point by itself when there is none yet.
//! * [`restore_windows`] undoes everything WinThemr changed ("Restore Windows"
//!   button, uninstaller). [`restore`] goes back to one chosen restore point.
//!
//! Only per-user settings, never admin rights. All calls block for up to a few
//! seconds, so do not call them on a UI or render thread.
pub mod data;
mod point;

use std::path::Path;
use winthemr_theme::Theme;

pub use data::data_dir;
pub use point::{list_restore_points, original, RestorePoint};

const WRONG_SYSTEM: &str = "WinThemr can only change settings on Windows 11.";

/// Reads the current settings and saves them as a restore point.
pub fn capture() -> anyhow::Result<RestorePoint> {
    anyhow::bail!(WRONG_SYSTEM)
}

/// Applies the system part of a theme. `root` is the unpacked theme folder.
/// Returns what could not be done, in plain words.
pub fn apply(theme: &Theme, root: &Path) -> Vec<String> {
    let _ = (theme, root);
    vec![WRONG_SYSTEM.into()]
}

/// Goes back to one restore point. Settings the user changed by hand after
/// WinThemr set them are kept, and the returned notes say so.
pub fn restore(point: &RestorePoint) -> Vec<String> {
    let _ = point;
    vec![WRONG_SYSTEM.into()]
}

/// Undoes everything WinThemr changed. Safe to call twice, after a crash, and
/// when nothing was ever changed.
pub fn restore_windows() -> Vec<String> {
    vec![WRONG_SYSTEM.into()]
}
