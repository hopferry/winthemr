//! An in-memory Windows for tests.
use crate::slot::{Data, Live, Machine, Slot, Topic};
use std::collections::BTreeMap;

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Fake {
    pub values: BTreeMap<Slot, Data>,
    pub terminals: Vec<String>,
    pub shared: Vec<Vec<u8>>,
    /// Slots Windows refuses to change.
    pub locked: Vec<Slot>,
    /// Changes Windows makes by itself while settling.
    pub side_effects: Vec<(Slot, Data)>,
    /// Stop dead after this many writes, like a crash.
    pub writes_left: Option<usize>,
    /// Every slot written, in order, once a test asks for it.
    pub log: Option<Vec<Slot>>,
}

impl Fake {
    pub fn put(&mut self, slot: Slot, data: Data) {
        if let Slot::Reg { key, .. } = &slot {
            self.add_keys(key);
        }
        self.values.insert(slot, data);
    }
    pub fn get(&self, slot: &Slot) -> Option<&Data> {
        self.values.get(slot)
    }
    /// Like Explorer, which moves icons when their size changes.
    fn line_icons_up(&mut self, size: i64) {
        if let Some(Data::Text(layout)) = self.values.get_mut(&Slot::live(Live::DesktopIconLayout)) {
            let names = crate::merge::icons(layout).into_keys().enumerate();
            *layout = names.map(|(i, name)| format!("0,{} {name}", i as i64 * size * 2)).collect::<Vec<_>>().join("\n");
        }
    }
    fn add_keys(&mut self, key: &str) {
        let ends = key.match_indices('\\').map(|(i, _)| i).chain([key.len()]);
        for end in ends {
            self.values.insert(Slot::Key { key: key[..end].into() }, Data::Exists);
        }
    }
    fn key_is_used(&self, key: &str) -> bool {
        let below = format!("{key}\\");
        self.values.keys().any(|s| match s {
            Slot::Reg { key: k, .. } => k == key || k.starts_with(&below),
            Slot::Key { key: k } => k.starts_with(&below),
            _ => false,
        })
    }
}

impl Machine for Fake {
    fn read(&self, slot: &Slot) -> anyhow::Result<Option<Data>> {
        Ok(self.values.get(slot).cloned())
    }
    fn write(&mut self, slot: &Slot, value: Option<&Data>) -> anyhow::Result<()> {
        if let Some(left) = &mut self.writes_left {
            if *left == 0 {
                std::panic::resume_unwind(Box::new("crash"));
            }
            *left -= 1;
        }
        anyhow::ensure!(!self.locked.contains(slot), "access denied");
        if let Some(log) = &mut self.log {
            log.push(slot.clone());
        }
        match (slot, value) {
            (Slot::Key { key }, None) if self.key_is_used(key) => {}
            (Slot::Key { key }, Some(_)) => self.add_keys(&key.clone()),
            (_, Some(v)) => {
                self.put(slot.clone(), v.clone());
                if let (Slot::Live { what: Live::DesktopIconSize }, Data::Numbers(size)) = (slot, v) {
                    self.line_icons_up(size[0]);
                }
            }
            (_, None) => {
                self.values.remove(slot);
            }
        }
        Ok(())
    }
    fn subkeys(&self, key: &str) -> Vec<String> {
        let below = format!("{key}\\");
        self.values
            .keys()
            .filter_map(|s| match s {
                Slot::Key { key } => key.strip_prefix(&below).filter(|r| !r.contains('\\')).map(String::from),
                _ => None,
            })
            .collect()
    }
    fn terminal_files(&self) -> Vec<String> {
        self.terminals.clone()
    }
    fn desktop(&self) -> Vec<Slot> {
        self.values.keys().filter(|s| crate::leftovers::is_own_file(s) && !in_start(s) && !is_pin(s)).cloned().collect()
    }
    fn start_menu(&self) -> Vec<Slot> {
        self.values.keys().filter(|s| in_start(s)).cloned().collect()
    }
    fn pins(&self) -> Vec<Slot> {
        self.values.keys().filter(|s| is_pin(s)).cloned().collect()
    }
    fn shared_shortcuts(&self) -> Vec<Vec<u8>> {
        self.shared.clone()
    }
    fn notify(&mut self, _: Topic) {}
    fn settle(&mut self) {
        for (slot, data) in std::mem::take(&mut self.side_effects) {
            self.put(slot, data);
        }
    }
}

fn is_pin(slot: &Slot) -> bool {
    matches!(slot, Slot::Shortcut { path } if path.contains(r"\User Pinned\"))
}
fn in_start(slot: &Slot) -> bool { matches!(slot, Slot::Shortcut { path } if path.contains(r"\Start Menu\")) }
