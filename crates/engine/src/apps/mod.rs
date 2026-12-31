//! What can be opened and what is open: installed apps, running windows and
//! recent files. Nothing here polls; `watch` turns shell messages into events.
mod alias;
pub mod announce;
pub mod catalog;
pub mod comfort;
pub mod icon;
pub mod icons;
pub mod installed;
pub mod launch;
pub mod menu;
pub mod message_window;
pub mod pins;
pub mod recent;
pub mod running;
pub mod search;
pub mod taskbar_pins;
pub mod watch;

pub use icons::{Icon, IconLoaded, Icons};
pub use installed::App;
pub use running::Window;
pub use watch::{AppEvent, Watcher};
