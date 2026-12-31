//! The WinThemr theme model. Everything a theme can say lives here, and every
//! other part of WinThemr (engine, system, studio, setup) reads this crate.
pub mod arrange;
pub mod asset;
pub mod binding;
pub mod builtin;
pub mod color;
pub mod cursor;
pub mod daynight;
pub mod error;
pub mod iconpack;
pub mod audio;
pub mod ipc;
pub mod model;
pub mod moves;
pub mod rules;
pub mod safe;
pub mod scene;
pub mod package;
pub mod shader;
pub mod stage;
pub mod sun;
pub mod validate;
pub mod version;

pub use asset::{resolve_asset, Asset};
pub use color::{resolve_color, try_resolve_color, Rgba};
pub use error::{Error, Result};
pub use model::*;
pub use package::{load_dir, pack, unpack};
pub use validate::{validate, validate_in, Problem};
