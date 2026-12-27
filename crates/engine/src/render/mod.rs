//! Shared drawing, windows and the frame loop. See README.md in this folder.
mod backdrop;
pub mod curve;
mod geometry;
mod gfx;
mod host;
pub mod image;
mod monitor;
mod paint;
mod system_window;
mod text;
mod theme;
mod window;

pub use backdrop::{blur, shrink, Backdrops, SHRINK};
pub use geometry::{fit, RectF, RectI};
pub use gfx::{Gfx, PIXEL_FORMAT};
pub use host::{Command, Component, Controller, Cx, Host, Poster, Power, Wake};
pub use monitor::{monitors, Monitor};
pub use paint::{ColorF, Painter, Shape};
pub use system_window::{SystemEvent, TRAY_MESSAGE, WINDOW_CLASS};
pub use theme::{mix, to_d2d, with_alpha, ThemeCtx};
pub use window::{class_name, Button, Cursor, SurfaceWindow, WindowEvent, WindowId, WindowOptions, Z};
