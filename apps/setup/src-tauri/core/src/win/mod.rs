pub mod cleanup;
pub mod paths;
pub mod process;
pub mod registry;
pub mod resource;
pub mod shortcut;
pub mod system;

use std::os::windows::ffi::OsStrExt;

/// A zero-terminated UTF-16 copy for Windows calls.
pub(crate) fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}
