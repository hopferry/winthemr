//! Shared drawing, windows and the frame loop. See README.md in this folder.
mod backdrop;
pub mod curve;
mod geometry;
mod gfx;
mod hlsl;
mod host;
pub mod image;
mod monitor;
mod paint;
mod system_window;
mod text;
mod theme;
mod window;

pub use backdrop::{blur, Backdrops, SHRINK};
pub use geometry::{fit, RectF, RectI};
pub use gfx::Gfx;
pub use hlsl::{compile_cached, FULL_SCREEN};
pub use host::{Command, Component, Controller, Cx, Host, Placement, Poster, Power, Wake, RUNTIME};
#[cfg(test)]
pub use host::test_poster;
pub use monitor::{monitors, Monitor};
pub use paint::{ColorF, Painter, Shape};
pub use text::share_with_gdi;
pub use system_window::{SystemEvent, ARE_YOU_THERE, TRAY_MESSAGE, UNANSWERED};
pub use theme::{mix, with_alpha, ThemeCtx, Turn};
pub use window::{class_name, Button, Cursor, SurfaceWindow, WindowEvent, WindowId, WindowOptions, Z};
