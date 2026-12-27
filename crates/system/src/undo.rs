//! Puts settings back.
use crate::areas::{label, leader};
use crate::commit::{note, refused};
use crate::journal::Entry;
use crate::merge::{is_layout, without_ours};
use crate::point::{RestorePoint, Store};
use crate::slot::{topic, Data, Live, Machine, Slot};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

struct Step {
    slot: Slot,
    target: Option<Data>,
    done: bool,
}

/// Goes back to `point`. Only settings WinThemr wrote and nobody changed since
/// are touched; when the journal is lost, everything in the point is.
pub fn undo(machine: &mut dyn Machine, store: &Store, point: &RestorePoint) -> Vec<String> {
    let mut notes = vec![];
    let known = store.journal();
    let lost = known.is_none();
    let mut journal = known.unwrap_or_default();

    let mut targets: BTreeMap<Slot, Option<Data>> = BTreeMap::new();
    if lost || !point.is_original() {
        targets.extend(point.values.iter().map(|s| (s.slot.clone(), s.value.clone())));
    }
    // Keys missing from an older point existed back then, so they stay.
    for e in journal.entries.iter().filter(|e| point.is_original() || !matches!(e.slot, Slot::Key { .. })) {
        // `before` can be newer than the original: a value the user picked
        // between two themes. That is the one to go back to.
        targets.entry(e.slot.clone()).or_insert_with(|| e.before.clone());
    }

    // Decided up front, as the loop below forgets entries it is done with.
    let theirs: BTreeSet<Slot> = journal.entries.iter().filter(|e| changed_by_user(machine, e)).map(|e| e.slot.clone()).collect();
    let mut steps = vec![];
    for (slot, mut target) in targets {
        if let (Slot::Live { what: Live::LockScreen }, Some(Data::Text(path))) = (&slot, &mut target) {
            // Windows deletes some of its own pictures, so there is a copy.
            let copy = store.copy_of(path);
            if !Path::new(path.as_str()).exists() && copy.exists() {
                *path = copy.to_string_lossy().into_owned();
            }
        }
        let entry = journal.get(&slot);
        // Never touched by WinThemr, now or when the point was taken.
        if entry.is_none() && !lost && !point.get(&slot).is_some_and(|s| s.ours) {
            continue;
        }
        let Ok(current) = machine.read(&slot) else {
            refused(&mut notes, &slot);
            continue;
        };
        if current == target {
            steps.push(Step { slot, target, done: true });
        } else if !lost && theirs.contains(&leader(&slot)) {
            if let Some(merged) = entry.filter(|_| !is_layout(&slot)).and_then(|e| without_ours(e, &current)) {
                note(&mut notes, format!("You edited {} yourself, so WinThemr only took out its own part.", label(&slot)));
                steps.push(Step { slot, target: Some(merged), done: false });
                continue;
            }
            if !matches!(slot, Slot::Key { .. }) {
                note(&mut notes, format!("You changed {} yourself, so WinThemr kept your choice.", label(&slot)));
            }
            journal.remove(&slot);
        } else if let Some(places) = entry.filter(|_| is_layout(&slot)).and_then(|e| without_ours(e, &current)) {
            steps.push(Step { slot, target: Some(places), done: false });
        } else {
            steps.push(Step { slot, target, done: false });
        }
    }

    // As in `commit`: write down the intent first.
    for step in steps.iter().filter(|s| !s.done) {
        if journal.get(&step.slot).is_some() {
            journal.also_wrote(&step.slot, &step.target);
        } else if let Ok(current) = machine.read(&step.slot) {
            journal.record_write(machine, &step.slot, &current, &step.target);
        }
    }
    if !lost {
        if let Err(e) = store.save_journal(&journal) {
            notes.push(format!("WinThemr could not save its notes, so it did not change anything back yet. ({e})"));
            return notes;
        }
    }

    // Windows may answer one change by adjusting another value, so check and
    // write again before giving up on anything.
    for round in 0..3 {
        let mut topics = BTreeSet::new();
        let mut wrote = false;
        for step in steps.iter_mut().filter(|s| !matches!(s.slot, Slot::Key { .. })) {
            step.done = matches!(machine.read(&step.slot), Ok(now) if now == step.target);
            if !step.done && round < 2 && machine.write(&step.slot, step.target.as_ref()).is_ok() {
                topics.extend(topic(&step.slot));
                wrote = true;
            }
        }
        if !wrote {
            break;
        }
        topics.into_iter().for_each(|t| machine.notify(t));
        machine.settle();
    }

    // Longest path first, so children go before their parents. A key that got
    // other content meanwhile stays.
    steps.sort_by_key(|s| match &s.slot {
        Slot::Key { key } => std::cmp::Reverse(key.len()),
        _ => std::cmp::Reverse(usize::MAX),
    });
    for step in steps.iter_mut().filter(|s| matches!(s.slot, Slot::Key { .. }) && !s.done) {
        step.done = machine.write(&step.slot, step.target.as_ref()).is_ok();
    }

    for step in steps {
        // Icons that cannot be put exactly where they were are not worth a word.
        if !step.done && !is_layout(&step.slot) {
            refused(&mut notes, &step.slot);
        } else if point.is_original() || journal.get(&step.slot).is_some_and(|e| e.before == step.target) {
            journal.remove(&step.slot);
        }
    }
    if let Err(e) = store.save_journal(&journal) {
        notes.push(format!("WinThemr could not update its notes. ({e})"));
    }
    notes
}

fn changed_by_user(machine: &dyn Machine, entry: &Entry) -> bool {
    matches!(machine.read(&entry.slot), Ok(now) if now != entry.before && !entry.is_ours(&now))
}
