//! The WinThemr background engine: wallpapers, widgets, dock, Start and mouse
//! effects. See `render/README.md` for how the parts fit together.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[macro_use]
mod log;
#[cfg(windows)]
mod cli;
#[cfg(windows)]
mod extras;
#[cfg(windows)]
mod ipc;
#[cfg(windows)]
mod render;
#[cfg(windows)]
mod rules;
#[cfg(windows)]
mod runtime;
// Mixing and decoding are tested everywhere.
#[cfg(any(windows, test))]
#[cfg_attr(not(windows), allow(dead_code))]
mod sound;
#[cfg(windows)]
mod scene;
#[cfg(windows)]
mod sources;
#[cfg(windows)]
mod thumb;
#[cfg(windows)]
mod trust;
#[cfg(windows)]
mod wallpaper;
#[cfg(windows)]
mod widgets;
#[cfg(windows)]
#[allow(unused_imports)]
use extras::*;

/// Bottom to top: later parts start later and stop first.
#[cfg(windows)]
fn components() -> Vec<Box<dyn render::Component>> {
    let mut all: Vec<Box<dyn render::Component>> = vec![Box::new(rules::RulesPart::default()), Box::new(wallpaper::WallpaperPart::default()), Box::new(widgets::WidgetsPart::default())];
    all.extend(extras::components());
    all
}

#[cfg(windows)]
fn main() { std::process::exit(cli::main()) }

#[cfg(not(windows))]
fn main() { eprintln!("The WinThemr engine runs on Windows only."); }
