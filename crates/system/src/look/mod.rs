//! Works out which settings a theme changes. Nothing here writes a setting;
//! files a setting will point at go into WinThemr's own data folder.
mod accent;
mod colors;
mod icons;
mod lock;
mod mouse;
mod sounds;
mod taskbar;

use crate::commit::Plan;
use crate::data::{fingerprint, write_atomic};
use crate::leftovers::Own;
use crate::slot::{Data, Machine, Slot};
use crate::terminal;
use std::path::{Path, PathBuf};
use winthemr_theme::Theme;

/// What every planner needs.
pub struct Context<'a> {
    pub machine: &'a dyn Machine,
    /// The user's own values behind an earlier theme.
    pub own: &'a Own,
    pub theme: &'a Theme,
    /// The unpacked theme.
    pub root: &'a Path,
    /// Where files made for this theme go.
    pub made: PathBuf,
}

pub fn plan(cx: &Context) -> Plan {
    let mut plan = Plan::default();
    colors::plan(cx, &mut plan);
    taskbar::plan(cx, &mut plan);
    mouse::plan(cx, &mut plan);
    icons::plan(cx, &mut plan);
    sounds::plan(cx, &mut plan);
    lock::plan(cx, &mut plan);
    terminal::plan(cx, &mut plan);
    plan
}

impl Context<'_> {
    /// The setting as it is without any theme.
    pub fn read(&self, slot: &Slot) -> Option<Data> {
        match self.own.get(slot) {
            Some(value) => value.clone(),
            None => self.machine.read(slot).ok()?,
        }
    }
    pub fn text(&self, key: &str, name: &str) -> Option<String> {
        self.read(&Slot::reg(key, name))?.as_string()
    }
    pub fn dword(&self, key: &str, name: &str) -> Option<u32> {
        self.read(&Slot::reg(key, name))?.as_dword()
    }

    /// Copies an asset to a place that outlives the theme's own folder, after
    /// checking that it really is what its name says.
    pub fn keep_asset(&self, asset: &str, allowed: &[&str]) -> anyhow::Result<PathBuf> {
        let asset = winthemr_theme::resolve_asset(self.root, asset)?;
        let extension = asset.extension();
        anyhow::ensure!(allowed.contains(&extension.as_str()), "it has to be a {} file", allowed.join(" or "));
        self.keep_bytes(&extension, &asset.bytes()?)
    }

    pub fn keep_bytes(&self, extension: &str, bytes: &[u8]) -> anyhow::Result<PathBuf> {
        anyhow::ensure!(looks_like(extension, bytes), "the file is damaged");
        let path = self.made.join(format!("{:016x}.{extension}", fingerprint(bytes)));
        if !path.exists() {
            write_atomic(&path, bytes)?;
        }
        Ok(path)
    }
}

fn looks_like(extension: &str, bytes: &[u8]) -> bool {
    let riff = |kind: &[u8]| bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(kind);
    match extension {
        "cur" => bytes.starts_with(&[0, 0, 2, 0]),
        "ico" => bytes.starts_with(&[0, 0, 1, 0]),
        "ani" => riff(b"ACON"),
        "wav" => riff(b"WAVE"),
        "png" => bytes.starts_with(b"\x89PNG"),
        "jpg" | "jpeg" => bytes.starts_with(&[0xff, 0xd8]),
        "bmp" => bytes.starts_with(b"BM"),
        _ => false,
    }
}
