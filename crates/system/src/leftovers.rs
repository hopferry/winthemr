//! What an earlier theme left behind, and what Windows would look like
//! without it. A new theme is planned against that, not against the old theme.
use crate::areas::leader;
use crate::commit::Plan;
use crate::journal::{Entry, Journal};
use crate::merge::{is_layout, without_ours};
use crate::point::Store;
use crate::slot::{Data, Live, Machine, Slot};
use std::collections::{BTreeMap, BTreeSet};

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
    let changed = |e: &&Entry| matches!(machine.read(&e.slot), Ok(now) if now != e.before && !e.is_ours(&now));
    journal.entries.iter().filter(changed).map(|e| e.slot.clone()).collect()
}

pub fn is_on_desktop(slot: &Slot) -> bool {
    matches!(slot, Slot::Shortcut { .. } | Slot::Folder { .. })
}

/// The user may rename and delete things on the desktop while they have WinThemr's icon.
/// Returns whether that changed the journal.
pub fn follow_desktop(machine: &dyn Machine, journal: &mut Journal) -> bool {
    let is_gone = |e: &Entry| is_on_desktop(&e.slot) && matches!(machine.read(&e.slot), Ok(None));
    if !journal.entries.iter().any(is_gone) {
        return false;
    }
    for slot in machine.desktop() {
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
