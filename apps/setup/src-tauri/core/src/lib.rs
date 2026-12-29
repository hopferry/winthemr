//! Everything WinThemr Setup does to a PC, without any window. The setup app
//! and its silent mode are thin layers over [`install`] and [`uninstall`].
pub mod cli;
pub mod error;
pub mod log;
pub mod manifest;
pub mod payload;
pub mod transaction;
pub use winthemr_theme::version;

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub mod install;
#[cfg(windows)]
pub mod looks;
#[cfg(windows)]
pub mod uninstall;
#[cfg(windows)]
pub use win::{cleanup, paths, process, resource, system};

pub use error::{Fail, Outcome};

/// A step the person can see. `percent` covers the whole job.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Progress {
    pub percent: u32,
    pub label: &'static str,
}
pub type OnProgress<'a> = &'a dyn Fn(Progress);
