//! What can be opened and what is open: installed apps, running windows and
//! recent files. Nothing here polls; `watch` turns shell messages into events.
pub mod icon;
pub mod installed;
pub mod launch;
pub mod message_window;
pub mod recent;
pub mod running;
pub mod search;
pub mod watch;

pub use icon::{IconImage, IconLoader};
pub use installed::App;
pub use running::Window;
pub use watch::{AppEvent, Watcher};
