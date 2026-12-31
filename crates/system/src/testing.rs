//! Helpers for `examples/settings.rs`; only built with the `testing` feature.
use crate::slot::{Data, Machine, Slot, Topic};
use std::path::Path;
use winthemr_theme::Theme;

pub use crate::cursors::{render, Picture};

/// Applies a theme on a PC that "loses power" after `writes` settings.
pub fn apply_and_die(theme: &Theme, root: &Path, writes: usize) -> anyhow::Result<()> {
    let mut machine = Dying { machine: crate::machine()?, writes };
    crate::apply_on(&mut machine, &crate::point::Store::open(), theme, root)?;
    anyhow::bail!("the theme was done before {writes} writes")
}

struct Dying {
    machine: Box<dyn Machine>,
    writes: usize,
}

impl Machine for Dying {
    fn write(&mut self, slot: &Slot, value: Option<&Data>) -> anyhow::Result<()> {
        if self.writes == 0 {
            std::process::abort();
        }
        self.writes -= 1;
        self.machine.write(slot, value)
    }
    fn read(&self, slot: &Slot) -> anyhow::Result<Option<Data>> {
        self.machine.read(slot)
    }
    fn subkeys(&self, key: &str) -> Vec<String> {
        self.machine.subkeys(key)
    }
    fn terminal_files(&self) -> Vec<String> {
        self.machine.terminal_files()
    }
    fn desktop(&self) -> Vec<Slot> {
        self.machine.desktop()
    }
    fn start_menu(&self) -> Vec<Slot> {
        self.machine.start_menu()
    }
    fn pins(&self) -> Vec<Slot> {
        self.machine.pins()
    }
    fn shared_shortcuts(&self) -> Vec<Vec<u8>> {
        self.machine.shared_shortcuts()
    }
    fn notify(&mut self, topic: Topic) {
        self.machine.notify(topic);
    }
    fn settle(&mut self) {
        self.machine.settle();
    }
}
