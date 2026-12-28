//! Shortcut files on the desktop, as bytes: which app they start, and a copy
//! with another icon. Going through Windows' own link objects would rewrite
//! the whole file, and then it could not be put back exactly.
pub(crate) mod lnk;
mod web;

/// The names of whatever it starts, for `winthemr_theme::iconpack`. Empty when
/// its own icon says more than any other could.
pub fn starts(path: &str, file: &[u8]) -> Vec<String> {
    if is_web(path) { web::starts(file) } else { lnk::starts(file) }
}

/// The same shortcut with the picture in `icon`, an `.ico` file.
pub fn with_icon(path: &str, file: &[u8], icon: &str) -> Option<Vec<u8>> {
    if is_web(path) { web::with_icon(file, icon) } else { lnk::with_icon(file, icon) }
}

/// `now` with the icon of `before`, if it still has the one of `ours`.
pub fn without_ours(path: &str, now: &[u8], ours: &[u8], before: &[u8]) -> Option<Vec<u8>> {
    if is_web(path) { web::without_ours(now, ours, before) } else { lnk::without_ours(now, ours, before) }
}

fn is_web(path: &str) -> bool {
    path.to_lowercase().ends_with(".url")
}
