//! The journal: what WinThemr wrote, and what was there before.
//!
//! It is saved before any setting is touched. After a crash at any moment each
//! setting therefore still holds either `before` or something in `wrote`, and
//! can be put back. A value that is neither was changed by the user.
use crate::areas::leader;
use crate::merge::without_ours;
use crate::shortcut;
use crate::slot::{missing_keys, nearly, Data, Live, Machine, Slot};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub slot: Slot,
    pub before: Option<Data>,
    pub wrote: Vec<Option<Data>>,
}

impl Entry {
    pub fn is_ours(&self, current: &Option<Data>) -> bool {
        // A crash may also leave the value written just before an accent.
        let close = current.as_ref().and_then(|now| nearly(&self.slot, now));
        self.wrote.contains(current) || (close.is_some() && self.wrote.contains(&close))
    }

    /// Only a write that was cut short leaves a shortcut that is none any more.
    /// That is not a choice of the user, and `before` is the last good copy.
    pub fn is_damaged(&self, current: &Option<Data>) -> bool {
        let whole = |d: &Option<Data>| d.as_ref().and_then(Data::as_bytes).map(|b| shortcut::is_whole(&b));
        matches!(self.slot, Slot::Shortcut { .. }) && whole(current) == Some(false) && whole(&self.before) == Some(true)
    }
}

impl Journal {
    pub fn get(&self, slot: &Slot) -> Option<&Entry> {
        self.entries.iter().find(|e| e.slot == *slot)
    }

    /// Notes that `slot` goes from `current` to `new`.
    pub fn record(&mut self, slot: &Slot, current: &Option<Data>, new: &Option<Data>) {
        match self.entries.iter_mut().find(|e| e.slot == *slot) {
            // Still ours: only the value being replaced and the new one can
            // be found later, so older ones are dropped.
            Some(e) if e.is_ours(current) || e.is_damaged(current) => e.wrote = vec![current.clone(), new.clone()],
            // The user changed it since: that is what to go back to now.
            Some(e) => {
                e.before = without_ours(e, current).or_else(|| current.clone());
                e.wrote = vec![new.clone()];
            }
            None => self.entries.push(Entry { slot: slot.clone(), before: current.clone(), wrote: vec![new.clone()] }),
        }
    }

    /// Like `record`, and also notes the registry keys this write will add.
    pub fn record_write(&mut self, machine: &dyn Machine, slot: &Slot, current: &Option<Data>, new: &Option<Data>) {
        if let Slot::Reg { key, .. } = slot {
            for missing in missing_keys(machine, key) {
                self.record(&missing, &None, &Some(Data::Exists));
            }
        }
        self.record(slot, current, new);
    }

    /// Leaders decide whether their followers are still ours, so they are
    /// watched even when WinThemr did not have to change them.
    pub fn watch_leaders(&mut self, machine: &dyn Machine) {
        let leaders: Vec<Slot> = self.entries.iter().map(|e| leader(&e.slot)).collect();
        for slot in leaders {
            if self.get(&slot).is_none() {
                if let Ok(now) = machine.read(&slot) {
                    self.entries.push(Entry { slot, before: now.clone(), wrote: vec![now] });
                }
            }
        }
    }

    /// Notes that the icons are about to move because of a new size, nobody can
    /// tell where to. While `wrote` is empty, any place counts as WinThemr's.
    pub fn expect_icons_to_move(&mut self, machine: &dyn Machine) {
        let slot = Slot::live(Live::DesktopIconLayout);
        let Ok(now) = machine.read(&slot) else { return };
        match self.entries.iter_mut().find(|e| e.slot == slot) {
            Some(e) => {
                e.before = without_ours(e, &now).or(now);
                e.wrote.clear();
            }
            None => self.entries.push(Entry { slot, before: now, wrote: vec![] }),
        }
    }

    /// Notes that Windows turned what was written into `found`.
    pub fn also_wrote(&mut self, slot: &Slot, found: &Option<Data>) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.slot == *slot) {
            if !e.is_ours(found) {
                e.wrote.push(found.clone());
            }
        }
    }

    pub fn remove(&mut self, slot: &Slot) {
        self.entries.retain(|e| e.slot != *slot);
    }
}
