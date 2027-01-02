//! Changes Windows settings for a theme and puts them back exactly.
//!
//! * [`capture`] reads every setting WinThemr may touch and saves it as a
//!   restore point. The first one ever is kept as `restore\original.json`.
//! * [`apply`] changes what the theme asks for. It never fails as a whole: it
//!   returns plain-language warnings for the parts it could not do. It takes
//!   a restore point first, so calling `capture` before it is not needed.
//! * [`restore_windows`] undoes everything WinThemr changed ("Restore Windows"
//!   button, uninstaller). [`restore`] goes back to one chosen restore point.
//!
//! Only per-user settings, never admin rights. All calls block for up to a few
//! seconds, so do not call them on a UI or render thread.
//!
//! How it stays safe: `look` plans changes as data, `commit` writes them down
//! in the `journal` before touching anything, and `undo` works from those
//! files alone. See `slot` for what a setting is.
mod areas;
mod commit;
mod cursors;
pub mod data;
#[cfg(test)]
mod fake;
mod ico;
mod journal;
mod leftovers;
mod look;
mod merge;
mod point;
pub mod shortcut;
mod slot;
mod terminal;
#[cfg(feature = "testing")]
pub mod testing;
#[cfg(test)]
mod tests;
mod undo;
#[cfg(windows)]
mod win;

use point::Store;
use slot::Machine;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use winthemr_theme::Theme;

pub use data::data_dir;
pub use ico::to_png;
pub use point::{list_restore_points, original, RestorePoint, Saved};
pub use slot::{Data, Live, Slot};

/// Whether Explorer's desktop is up. Some settings only exist inside it.
#[cfg(windows)]
pub fn desktop_answers() -> bool { win::desktop_answers() }

/// Reads the current settings and saves them as a restore point.
pub fn capture() -> anyhow::Result<RestorePoint> {
    let store = Store::open();
    let _lock = store.lock()?;
    commit::take_point(&*machine()?, &store, now())
}

/// Applies the system part of a theme. `root` is the unpacked theme folder.
/// Returns what could not be done, in plain words.
///
/// Themes replace each other: what an earlier theme changed and this one
/// leaves as `None` goes back to the user's own value in the same pass, so
/// nothing of the old theme stays and the stock look never flashes by. Values
/// the user changed after WinThemr did are theirs and are left alone.
pub fn apply(theme: &Theme, root: &Path) -> Vec<String> {
    match machine().and_then(|mut m| apply_on(&mut *m, &Store::open(), theme, root)) {
        Ok(warnings) => warnings,
        Err(e) => vec![e.to_string()],
    }
}

/// Goes back to one restore point. Settings the user changed by hand after
/// WinThemr set them are kept, and the returned notes say so.
pub fn restore(point: &RestorePoint) -> Vec<String> {
    let result = machine().and_then(|mut m| {
        let store = Store::open();
        let _lock = store.lock()?;
        Ok(undo::undo(&mut *m, &store, point))
    });
    result.unwrap_or_else(|e| vec![e.to_string()])
}

/// Undoes everything WinThemr changed. Safe to call twice, after a crash, and
/// when nothing was ever changed.
pub fn restore_windows() -> Vec<String> {
    let store = Store::open();
    match (store.original(), store.journal()) {
        (Some(point), _) => restore(&point),
        // The journal alone also knows what to put back.
        (None, Some(_)) => restore(&RestorePoint { id: "original".into(), ..Default::default() }),
        (None, None) if data::restore_dir().join("original.json").exists() => {
            vec!["The restore point is damaged, so WinThemr could not put Windows back.".into()]
        }
        (None, None) => vec![],
    }
}

fn apply_on(machine: &mut dyn Machine, store: &Store, theme: &Theme, root: &Path) -> anyhow::Result<Vec<String>> {
    let _lock = store.lock()?;
    let point = commit::take_point(machine, store, now())
        .map_err(|e| anyhow::anyhow!("WinThemr could not save a restore point, so it left Windows settings alone. ({e})"))?;
    let original = store.original().unwrap_or(point);
    if let Some(mut journal) = store.journal() {
        let renamed = leftovers::follow_files(machine, &mut journal);
        if leftovers::adopt_copies(machine, &mut journal, &store.made) || renamed {
            store.save_journal(&journal)?;
        }
    }
    // With a damaged journal nobody knows what is the user's own, so then the
    // old theme's leftovers stay until a full restore.
    let own = store.journal().map(|j| leftovers::find(machine, store, &j)).unwrap_or_default();
    let mut plan = look::plan(&look::Context { machine, own: &own, theme, root, made: store.made.clone() });
    leftovers::put_back(own, &mut plan);
    let warnings = commit::commit(machine, store, &original, plan);
    store.tidy();
    Ok(warnings)
}

fn now() -> std::time::Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

#[cfg(windows)]
fn machine() -> anyhow::Result<Box<dyn Machine>> {
    Ok(Box::new(win::Windows))
}

#[cfg(not(windows))]
fn machine() -> anyhow::Result<Box<dyn Machine>> {
    anyhow::bail!("WinThemr can only change settings on Windows 11.")
}
