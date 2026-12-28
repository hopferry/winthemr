//! What a scene keeps on this PC: values it remembers and where things were
//! left. Never part of the theme file.
use std::{path::PathBuf, time::{Duration, Instant}};
use winthemr_theme::stage::Memory;

/// A counter that changes every second must not write every second.
const PAUSE: Duration = Duration::from_secs(5);
const LARGEST: usize = 256 << 10;

pub struct Notebook { file: PathBuf, waiting: Option<Memory>, wrote: Option<Instant> }

impl Notebook {
    /// `name` is the theme's id, and the monitor when each has its own scene.
    pub fn new(name: &str) -> Self {
        let name: String = name.chars().take(80).map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
        Self { file: winthemr_system::data_dir().join("scenes").join(format!("{name}.json")), waiting: None, wrote: None }
    }
    pub fn read(&self) -> Memory {
        std::fs::read(&self.file).ok().filter(|b| b.len() <= LARGEST).and_then(|b| serde_json::from_slice(&b).inspect_err(|e| crate::log!("scene memory: {e}")).ok()).unwrap_or_default()
    }
    pub fn note(&mut self, memory: Memory) { self.waiting = Some(memory); }
    /// Writes when it is time. Returns when to come back.
    pub fn write(&mut self, now: Instant) -> Option<Instant> {
        self.waiting.as_ref()?;
        if let Some(next) = self.wrote.map(|w| w + PAUSE).filter(|n| *n > now) { return Some(next); }
        self.wrote = Some(now);
        self.flush();
        None
    }
    pub fn flush(&mut self) {
        let Some(memory) = self.waiting.take() else { return };
        let write = || -> anyhow::Result<()> {
            let json = serde_json::to_vec(&memory)?;
            anyhow::ensure!(json.len() <= LARGEST, "this scene wants to remember too much");
            if let Some(dir) = self.file.parent() { std::fs::create_dir_all(dir)?; }
            let aside = self.file.with_extension("tmp");
            std::fs::write(&aside, json)?;
            Ok(std::fs::rename(&aside, &self.file)?)
        };
        if let Err(e) = write() { crate::log!("scene memory: {e:#}"); }
    }
}
impl Drop for Notebook { fn drop(&mut self) { self.flush(); } }
