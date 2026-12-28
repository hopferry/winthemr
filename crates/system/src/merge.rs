//! Values with many independent parts, where the user may change one part
//! after WinThemr changed another: a settings file, a shortcut, or the desktop
//! layout.
use crate::journal::Entry;
use crate::slot::{Data, Live, Slot};
use crate::{shortcut, terminal};
use std::collections::BTreeMap;

/// What `now` looks like without WinThemr's part. `None` when the setting has
/// no parts, or they cannot be told apart.
pub fn without_ours(entry: &Entry, now: &Option<Data>) -> Option<Data> {
    if let Slot::Shortcut { path } = &entry.slot {
        let ours = entry.wrote.iter().rev().flatten().find_map(Data::as_bytes)?;
        let (now, before) = (now.as_ref()?.as_bytes()?, entry.before.as_ref()?.as_bytes()?);
        return shortcut::without_ours(path, &now, &ours, &before).map(|b| Data::bytes(&b));
    }
    let (Some(Data::Text(now)), Some(Data::Text(before))) = (now, &entry.before) else { return None };
    let ours = entry.wrote.iter().rev().find_map(|w| match w {
        Some(Data::Text(text)) => Some(text.as_str()),
        _ => None,
    });
    match &entry.slot {
        Slot::File { .. } => terminal::remove_ours(now, ours?, before).map(Data::Text),
        slot if is_layout(slot) => Some(Data::Text(layout_without_ours(now, ours.unwrap_or(now), before))),
        _ => None,
    }
}

pub fn is_layout(slot: &Slot) -> bool {
    *slot == Slot::live(Live::DesktopIconLayout)
}

/// One icon per line, sorted by name: `x,y name`.
pub fn icons(layout: &str) -> BTreeMap<&str, &str> {
    layout.lines().filter_map(|l| l.split_once(' ')).map(|(place, name)| (name, place)).collect()
}

/// Icons go back to their old place unless the user moved them. New ones stay.
fn layout_without_ours(now: &str, ours: &str, before: &str) -> String {
    let (ours, before) = (icons(ours), icons(before));
    let lines: Vec<String> = icons(now)
        .into_iter()
        .map(|(name, place)| {
            let moved = ours.get(name).is_some_and(|p| *p != place);
            let old = before.get(name).filter(|_| !moved);
            format!("{} {name}", old.unwrap_or(&place))
        })
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_and_new_icons_stay() {
        let before = "0,0 bin\n0,200 gone\n0,100 my file.txt";
        let ours = "0,0 bin\n0,150 my file.txt\n0,300 gone";
        let now = "500,0 bin\n0,150 my file.txt\n9,9 new";
        assert_eq!(layout_without_ours(now, ours, before), "500,0 bin\n0,100 my file.txt\n9,9 new");
        assert_eq!(layout_without_ours(ours, ours, before), before);
    }
}
