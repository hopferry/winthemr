//! What the user pinned, kept apart from the theme so themes stay shareable.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use winthemr_theme::LaunchItem;

/// A user's own list for one theme, and the theme's list it was made from.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    theme: Vec<LaunchItem>,
    mine: Vec<LaunchItem>,
}

fn file(place: &str) -> PathBuf {
    winthemr_system::data_dir().join(format!("pins-{place}.json"))
}

fn read(place: &str) -> BTreeMap<String, Saved> {
    std::fs::read(file(place)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// The user's list for this theme, unless the theme's own list was edited
/// since: then the edit wins. `None` means nothing was changed by hand.
pub fn load(place: &str, theme_id: &str, theme_items: &[LaunchItem]) -> Option<Vec<LaunchItem>> {
    read(place).remove(theme_id).filter(|s| s.theme == theme_items).map(|s| s.mine)
}

pub fn save(place: &str, theme_id: &str, theme_items: &[LaunchItem], mine: &[LaunchItem]) {
    let mut all = read(place);
    all.insert(theme_id.into(), Saved { theme: theme_items.to_vec(), mine: mine.to_vec() });
    let write = || -> std::io::Result<()> {
        let path = file(place);
        std::fs::create_dir_all(path.parent().unwrap())?;
        // Written beside and then swapped, so a crash cannot lose the list.
        let new = path.with_extension("new");
        std::fs::write(&new, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(new, path)
    };
    if let Err(e) = write() {
        crate::log!("could not save pins: {e}");
    }
}
