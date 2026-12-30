//! Registration of window layouts, the dock, Start menu, mouse effects, hotkeys and window
//! styling. Owned by the extras part; `main.rs` re-exports the modules, so
//! `crate::dock` and the others resolve.
#[path = "apps/mod.rs"]
pub mod apps;
#[path = "arrange/mod.rs"]
pub mod arrange;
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
pub fn components() -> Vec<Box<dyn Component>> {
    vec![
        Box::new(dwm::WindowStyles::default()),
        Box::new(arrange::Arranger::default()),
        Box::new(hotkeys::Hotkeys::default()),
        Box::new(dock::Dock::default()),
        Box::new(start::Start::default()),
        Box::new(fx::Effects::default()),
    ]
}

/// Programs started with `--guard <pid>` are the dock's safety net: they wait
/// for the engine to end and put back what it could not. Call first in `main`.
pub fn run_as_guard() -> bool {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some(dock::taskbar::GUARD_ARG) { return false; }
    if let Some(pid) = args.next().and_then(|p| p.parse().ok()) {
        dock::taskbar::run_guard(pid, || { dwm::undo_all(); });
    }
    true
}
