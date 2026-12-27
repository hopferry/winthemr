//! The WinThemr theme model. Everything a theme can say lives here, and every
//! other part of WinThemr (engine, system, studio, setup) reads this crate.
pub mod ipc;
pub mod model;
pub use model::*;
