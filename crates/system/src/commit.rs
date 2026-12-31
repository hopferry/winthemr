//! Writes a planned set of changes, journal first.
use crate::areas;
use crate::journal::{Entry, Journal};
use crate::leftovers;
use crate::merge::is_layout;
use crate::point::{RestorePoint, Saved, Store};
use crate::slot::{missing_keys, write_all, Data, Live, Machine, Slot};
use std::collections::BTreeSet;

/// What a theme wants changed, and what it wants that cannot be done.
#[derive(Default)]
pub struct Plan {
    pub changes: Vec<(Slot, Option<Data>)>,
    pub warnings: Vec<String>,
}

impl Plan {
    pub fn set(&mut self, slot: Slot, value: Data) {
        self.changes.push((slot, Some(value)));
    }
    pub fn reg(&mut self, key: &str, name: &str, value: Data) {
        self.set(Slot::reg(key, name), value);
    }
    pub fn warn(&mut self, text: impl Into<String>) {
        self.warnings.push(text.into());
    }
}

/// Reads everything a restore point holds. Settings that cannot be read are
/// left out: WinThemr will not change those either.
pub fn read_all(machine: &dyn Machine) -> Vec<Saved> {
    let mut values: Vec<Saved> = vec![];
    let mut keys = BTreeSet::new();
    for slot in areas::all(machine) {
        let Ok(value) = machine.read(&slot) else { continue };
        if let (Slot::Reg { key, .. }, None) = (&slot, &value) {
            keys.extend(missing_keys(machine, key));
        }
        values.push(Saved { slot, value, ours: false });
    }
    values.extend(keys.into_iter().map(|slot| Saved { slot, value: None, ours: false }));
    values
}

/// Takes and saves a restore point.
pub fn take_point(machine: &dyn Machine, store: &Store, now: std::time::Duration) -> anyhow::Result<RestorePoint> {
    let mut values = read_all(machine);
    if let Some(journal) = store.journal() {
        for v in &mut values {
            v.ours = journal.get(&v.slot).is_some_and(|e| e.is_ours(&v.value));
        }
    } else if store.original().is_none() {
        // An empty journal says "nothing changed yet"; a missing one, "lost".
        store.save_journal(&Journal::default())?;
    }
    store.save(values, now)
}

pub fn commit(machine: &mut dyn Machine, store: &Store, original: &RestorePoint, plan: Plan) -> Vec<String> {
    let Plan { changes, mut warnings } = plan;
    let seen = read_all(machine);
    let mut journal = store.journal().unwrap_or_else(|| {
        let mut journal = rebuild_journal(original, &seen);
        // A point from an older version knows nothing about the Start menu.
        leftovers::adopt_copies(machine, &mut journal, &store.made);
        journal
    });

    let mut todo = vec![];
    for (slot, value) in changes {
        match machine.read(&slot) {
            Ok(current) if current == value => {}
            Ok(current) => {
                if !is_layout(&slot) {
                    journal.record_write(machine, &slot, &current, &value);
                }
                todo.push((slot, current, value));
            }
            Err(_) => refused(&mut warnings, &slot),
        }
    }
    if todo.iter().any(|(slot, ..)| is_layout(slot) || *slot == Slot::live(Live::DesktopIconSize)) {
        journal.expect_icons_to_move(machine);
    }
    journal.watch_leaders(machine);
    if let Err(e) = store.save_journal(&journal) {
        warnings.push(format!("WinThemr could not save how to undo its changes, so it left Windows settings alone. ({e})"));
        return warnings;
    }

    // A late answer to an earlier change can overwrite a new value with the old
    // one, so what fell back is written a second time.
    let mut open: Vec<&(Slot, Option<Data>, Option<Data>)> = todo.iter().collect();
    for _ in 0..2 {
        let values: Vec<_> = open.iter().map(|(slot, _, value)| (slot, value.as_ref())).collect();
        let mut accepted = write_all(machine, &values).into_iter();
        open.retain(|(slot, ..)| {
            let accepted = accepted.next() == Some(true);
            if !accepted {
                refused(&mut warnings, slot);
            }
            accepted
        });
        open.retain(|(slot, before, value)| match machine.read(slot) {
            // Icons may still have been moving because of their new size.
            Ok(now) if is_layout(slot) => now != *value,
            Ok(now) => now == *before,
            Err(_) => false,
        });
    }
    open.iter().filter(|(slot, ..)| !is_layout(slot)).for_each(|(slot, ..)| refused(&mut warnings, slot));

    // Windows adjusts some values, and derives others from what was written.
    // Those are WinThemr's doing too, so they belong in the journal.
    for (slot, ..) in &todo {
        if let Ok(now) = machine.read(slot) {
            journal.also_wrote(slot, &now);
        }
    }
    for Saved { slot, value, .. } in &seen {
        // Windows does not change files in answer to a setting, others do.
        if todo.iter().any(|(s, ..)| s == slot) || leftovers::is_own_file(slot) {
            continue;
        }
        match machine.read(slot) {
            Ok(now) if now != *value => journal.record(slot, value, &now),
            _ => {}
        }
    }
    let layout = Slot::live(Live::DesktopIconLayout);
    if journal.get(&layout).is_some_and(|e| e.wrote.is_empty()) {
        if let Ok(places) = machine.read(&layout) {
            journal.also_wrote(&layout, &places);
        }
    }
    journal.watch_leaders(machine);
    leftovers::forget(machine, &mut journal);
    if let Err(e) = store.save_journal(&journal) {
        warnings.push(format!("WinThemr could not finish its undo notes. ({e})"));
    }
    warnings
}

/// Without a journal nobody knows who changed what. Taking every difference
/// from the original as WinThemr's own keeps the way back open.
fn rebuild_journal(original: &RestorePoint, now: &[Saved]) -> Journal {
    let entries = now
        .iter()
        .filter_map(|n| {
            let before = &original.get(&n.slot)?.value;
            (*before != n.value).then(|| Entry { slot: n.slot.clone(), before: before.clone(), wrote: vec![n.value.clone()] })
        })
        .collect();
    Journal { entries }
}

pub fn refused(warnings: &mut Vec<String>, slot: &Slot) {
    note(warnings, format!("Windows did not let WinThemr change {}.", areas::label(slot)));
}

/// Adds a message once.
pub fn note(notes: &mut Vec<String>, text: String) {
    if !notes.contains(&text) {
        notes.push(text);
    }
}
