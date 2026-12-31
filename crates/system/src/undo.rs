//! Puts settings back.
use crate::areas::{label, leader};
use crate::commit::{note, refused};
use crate::leftovers::{adopt_copies, changed_by_user, follow_files, is_own_file};
use crate::merge::{is_layout, without_ours};
use crate::point::{RestorePoint, Store};
use crate::slot::{write_all, Data, Live, Machine, Slot};
use std::collections::BTreeMap;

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

    follow_files(machine, &mut journal);
    adopt_copies(machine, &mut journal, &store.made);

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
    let theirs = changed_by_user(machine, &journal);
    let mut steps = vec![];
    for (slot, target) in targets {
        let target = store.usable(&slot, target);
        let entry = journal.get(&slot);
        // Never touched by WinThemr, now or when the point was taken.
        if entry.is_none() && !lost && !point.get(&slot).is_some_and(|s| s.ours) {
            continue;
        }
        let Ok(current) = machine.read(&slot) else {
            refused(&mut notes, &slot);
            continue;
        };
        if current.is_none() && is_own_file(&slot) {
            // The user deleted it, and it stays deleted.
            continue;
        }
        if current == target {
            steps.push(Step { slot, target, done: true });
        } else if !lost && theirs.contains(&leader(&slot)) {
            if let Some(merged) = entry.filter(|_| !is_layout(&slot)).and_then(|e| without_ours(e, &current)) {
                // Windows itself keeps notes in shortcuts.
                if !is_own_file(&slot) {
                    note(&mut notes, format!("You edited {} yourself, so WinThemr only took out its own part.", label(&slot)));
                }
                steps.push(Step { slot, target: Some(merged), done: false });
                continue;
            }
            // Files change for many reasons, an update of the app for example.
            if !matches!(slot, Slot::Key { .. }) && !is_own_file(&slot) {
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
    if steps.iter().any(|s| !s.done && (is_layout(&s.slot) || s.slot == Slot::live(Live::DesktopIconSize))) {
        journal.expect_icons_to_move(machine);
    }
    for step in steps.iter().filter(|s| !s.done && !is_layout(&s.slot)) {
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
        for step in steps.iter_mut().filter(|s| !matches!(s.slot, Slot::Key { .. })) {
            step.done = matches!(machine.read(&step.slot), Ok(now) if now == step.target);
        }
        let open: Vec<_> = steps.iter().filter(|s| !s.done && !matches!(s.slot, Slot::Key { .. })).map(|s| (&s.slot, s.target.as_ref())).collect();
        if round == 2 || !write_all(machine, &open).contains(&true) {
            break;
        }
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
    let layout = Slot::live(Live::DesktopIconLayout);
    if let (Some(_), Ok(places)) = (journal.get(&layout), machine.read(&layout)) {
        journal.also_wrote(&layout, &places);
    }
    if let Err(e) = store.save_journal(&journal) {
        notes.push(format!("WinThemr could not update its notes. ({e})"));
    }
    notes
}
