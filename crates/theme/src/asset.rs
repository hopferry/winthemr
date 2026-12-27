//! Finds what an `AssetRef` points at: a file inside the theme, or built-in content.
use crate::{builtin, package::check_name, Error, Result};
use std::{borrow::Cow, fs, path::{Path, PathBuf}};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asset {
    /// A real file that is inside the theme folder.
    File(PathBuf),
    /// Compiled into the program. `name` has the real extension, such as
    /// `images/dunes.jpg`.
    Builtin { name: &'static str, bytes: &'static [u8] },
}

impl Asset {
    pub fn bytes(&self) -> Result<Cow<'static, [u8]>> {
        match self {
            Asset::File(path) => fs::read(path).map(Cow::Owned).map_err(Error::io(path)),
            Asset::Builtin { bytes, .. } => Ok(Cow::Borrowed(bytes)),
        }
    }

    /// Lowercase, without the dot.
    pub fn extension(&self) -> String {
        let path = match self { Asset::File(path) => path.as_path(), Asset::Builtin { name, .. } => Path::new(name) };
        path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
    }
}

/// `reference` is `builtin:<kind>/<id>` or a path inside the theme folder.
/// The result can never point outside `root`, even through a link.
pub fn resolve_asset(root: impl AsRef<Path>, reference: &str) -> Result<Asset> {
    if let Some(name) = reference.strip_prefix("builtin:") {
        return builtin::asset(name).ok_or_else(|| Error::MissingAsset(reference.into()));
    }
    check_name(reference)?;
    let missing = |_| Error::MissingAsset(reference.into());
    let root = fs::canonicalize(root.as_ref()).map_err(missing)?;
    let path = fs::canonicalize(root.join(reference)).map_err(missing)?;
    if !path.starts_with(&root) { return Err(Error::UnsafeName(reference.into())); }
    if !path.is_file() { return Err(Error::MissingAsset(reference.into())); }
    Ok(Asset::File(path))
}
