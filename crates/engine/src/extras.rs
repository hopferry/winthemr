//! Registration of the dock, Start menu, mouse effects, hotkeys and window
//! styling. Owned by the extras part; `main.rs` re-exports the modules, so
//! `crate::dock` and the others resolve.
use crate::render::Component;

/// Later entries are created later and stopped first.
pub fn components() -> Vec<Box<dyn Component>> { vec![] }
