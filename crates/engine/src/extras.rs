//! Registration of the dock, Start menu, mouse effects, hotkeys and window
//! styling. Owned by the extras part; `main.rs` re-exports the modules, so
//! `crate::dock` and the others resolve.
#[path = "apps/mod.rs"]
pub mod apps;
#[path = "dock/mod.rs"]
pub mod dock;
#[path = "dwm/mod.rs"]
pub mod dwm;
#[path = "fx/mod.rs"]
pub mod fx;
#[path = "hotkeys/mod.rs"]
pub mod hotkeys;
#[path = "start/mod.rs"]
pub mod start;

use crate::render::Component;

/// Later entries are created later and stopped first.
pub fn components() -> Vec<Box<dyn Component>> { vec![Box::new(dock::Dock::default())] }
