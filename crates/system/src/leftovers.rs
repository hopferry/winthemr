//! What an earlier theme left behind, and what Windows would look like
//! without it. A new theme is planned against that, not against the old theme.
use crate::areas::leader;
use crate::commit::Plan;
use crate::journal::{Entry, Journal};
use crate::merge::{is_layout, without_ours};
use crate::point::Store;
use crate::shortcut;
use crate::slot::{Data, Live, Machine, Slot};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The user's own value for everything WinThemr has changed.
pub type Own = BTreeMap<Slot, Option<Data>>;

/// Values the user changed after WinThemr did are already their own, so they
/// are not in the result.
pub fn find(machine: &dyn Machine, store: &Store, journal: &Journal) -> Own {
    let theirs = changed_by_user(machine, journal);
    let mut own = Own::new();
    for entry in journal.entries.iter().filter(|e| !matches!(e.slot, Slot::Key { .. })) {
        let Ok(current) = machine.read(&entry.slot) else { continue };
        let theirs = theirs.contains(&leader(&entry.slot));
        // Files and the icon layout can hold parts of both.
        let merged = if theirs && is_layout(&entry.slot) { None } else { without_ours(entry, &current) };
        if merged.is_some() {
            own.insert(entry.slot.clone(), merged);
        } else if !theirs {
            own.insert(entry.slot.clone(), store.usable(&entry.slot, entry.before.clone()));
        }
    }
    own
}

pub fn changed_by_user(machine: &dyn Machine, journal: &Journal) -> BTreeSet<Slot> {
    let changed = |e: &&Entry| matches!(machine.read(&e.slot), Ok(now) if now != e.before && !e.is_ours(&now) && !e.is_damaged(&now));
    journal.entries.iter().filter(changed).map(|e| e.slot.clone()).collect()
}

/// Files of the user's own: on the desktop and in the Start menu.
pub fn is_own_file(slot: &Slot) -> bool {
    matches!(slot, Slot::Shortcut { .. } | Slot::Folder { .. })
}

/// The user may rename and delete these files while they have WinThemr's icon.
/// Returns whether that changed the journal.
pub fn follow_files(machine: &dyn Machine, journal: &mut Journal) -> bool {
    let is_gone = |e: &Entry| is_own_file(&e.slot) && matches!(machine.read(&e.slot), Ok(None));
    if !journal.entries.iter().any(is_gone) {
        return false;
    }
    for slot in machine.desktop().into_iter().chain(machine.start_menu()) {
        let Ok(now @ Some(_)) = machine.read(&slot) else { continue };
        if journal.get(&slot).is_none() {
            if let Some(renamed) = journal.entries.iter_mut().find(|e| is_gone(e) && e.is_ours(&now)) {
                renamed.slot = slot;
            }
        }
    }
    journal.entries.retain(|e| !is_gone(e));
    true
}

/// Somebody copied a shortcut while it had WinThemr's icon, or Windows did, to
/// pin the app to the taskbar. The copy gets an entry too, or it would be left
/// with an icon that is deleted later. Returns whether there were any.
pub fn adopt_copies(machine: &dyn Machine, journal: &mut Journal, made: &Path) -> bool {
    let made = made.to_string_lossy().to_lowercase();
    let mut copies = vec![];
    for slot in machine.desktop().into_iter().chain(machine.start_menu()).chain(machine.pins()) {
        if !matches!(slot, Slot::Shortcut { .. }) || journal.get(&slot).is_some() { continue; }
        let Ok(now @ Some(_)) = machine.read(&slot) else { continue };
        let Some(file) = now.as_ref().and_then(Data::as_bytes) else { continue };
        if !shortcut::icon(&file).is_some_and(|icon| icon.to_lowercase().starts_with(&made)) { continue; }
        let starts = shortcut::starts(&file);
        let same_app = |e: &&Entry| matches!(e.slot, Slot::Shortcut { .. }) && e.before.as_ref().and_then(Data::as_bytes).is_some_and(|b| shortcut::starts(&b) == starts);
        let before = journal.entries.iter().filter(same_app).find_map(|e| without_ours(e, &now));
        let before = before.or_else(|| shortcut::without_icon(&file).map(|b| Data::bytes(&b)));
        copies.push(Entry { slot, before, wrote: vec![now] });
    }
    let any = !copies.is_empty();
    journal.entries.extend(copies);
    any
}

/// Adds the way back for everything the new theme does not set itself.
pub fn put_back(own: Own, plan: &mut Plan) {
    let planned: BTreeSet<Slot> = plan.changes.iter().map(|(slot, _)| slot.clone()).collect();
    // Old places only fit the old icon size.
    let resized = planned.contains(&Slot::live(Live::DesktopIconSize));
    plan.changes.extend(own.into_iter().filter(|(slot, _)| !planned.contains(slot) && !(resized && is_layout(slot))));
}

/// Forgets settings that are back to the user's own value, and removes
/// registry keys that WinThemr added and no longer needs.
pub fn forget(machine: &mut dyn Machine, journal: &mut Journal) {
    let mut keys: Vec<Slot> = journal.entries.iter().map(|e| e.slot.clone()).filter(|s| matches!(s, Slot::Key { .. })).collect();
    // Longest path first, so children go before their parents.
    keys.sort_by_key(|s| std::cmp::Reverse(if let Slot::Key { key } = s { key.len() } else { 0 }));
    for key in keys {
        let _ = machine.write(&key, None);
    }
    let mut back: BTreeSet<Slot> = journal
        .entries
        .iter()
        .filter(|e| matches!(machine.read(&e.slot), Ok(now) if now == e.before))
        .map(|e| e.slot.clone())
        .collect();
    if back.contains(&Slot::live(Live::DesktopIconSize)) {
        back.insert(Slot::live(Live::DesktopIconLayout));
    }
    // A leader still decides for followers that are not back yet.
    let needed: BTreeSet<Slot> = journal.entries.iter().filter(|e| !back.contains(&e.slot)).map(|e| leader(&e.slot)).collect();
    journal.entries.retain(|e| !back.contains(&e.slot) || needed.contains(&e.slot));
}
