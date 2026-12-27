//! Errors in words a user can read.
use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Could not read or write {}: {source}", path.display())]
    Io { path: PathBuf, source: std::io::Error },
    #[error("This is not a WinThemr theme file: {0}")]
    NotATheme(String),
    #[error("theme.json could not be read: {0}")]
    BadJson(#[from] serde_json::Error),
    #[error("This theme needs a newer version of WinThemr.")]
    TooNew,
    #[error("The theme was blocked because it contains an unsafe file name: {0}")]
    UnsafeName(String),
    #[error("The theme was blocked because it contains a file type that is not allowed: {0}")]
    ForbiddenFile(String),
    #[error("The theme was blocked because it contains a link: {0}")]
    Link(String),
    #[error("The theme was blocked because two files share one name: {0}")]
    Duplicate(String),
    #[error("The theme is too big: {0}")]
    TooBig(String),
    #[error("{} already has files in it", .0.display())]
    NotEmpty(PathBuf),
    #[error("Could not find {0}")]
    MissingAsset(String),
    #[error("\"{0}\" is not a colour")]
    BadColor(String),
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Error {
        let path = path.into();
        move |source| Error::Io { path, source }
    }
}
