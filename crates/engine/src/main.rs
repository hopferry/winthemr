//! The WinThemr background engine.
#![cfg_attr(not(windows), allow(unused))]

#[cfg(windows)]
#[macro_use]
mod log;
#[cfg(windows)]
mod extras;
#[cfg(windows)]
mod render;
#[cfg(windows)]
mod sources;
#[cfg(windows)]
mod wallpaper;
#[cfg(windows)]
#[allow(unused_imports)]
use extras::*;

fn main() {}
