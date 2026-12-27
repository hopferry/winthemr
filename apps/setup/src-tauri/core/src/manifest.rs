//! `install.json` in the program folder: exactly which files setup put there,
//! so an upgrade or uninstall never touches anything else.
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

pub const FILE: &str = "install.json";
pub const UNINSTALLER: &str = "uninstall.exe";
pub const STUDIO: &str = "WinThemr.exe";
pub const ENGINE: &str = "winthemr-engine.exe";
pub const HOOK: &str = "winthemr-hook.exe";
pub const HOOK_DLL: &str = "winthemr_shell.dll";
pub const THEME_ICON: &str = "theme-file.ico";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub version: String,
    /// Paths inside the program folder, with `/`.
    pub files: Vec<String>,
}

impl Installed {
    pub fn load(dir: &Path) -> Option<Self> {
        let mut found: Self = serde_json::from_slice(&std::fs::read(dir.join(FILE)).ok()?).ok()?;
        found.files.retain(|f| is_safe(f));
        Some(found)
    }

    /// For a folder whose `install.json` is lost: the names every version has.
    pub fn guess(dir: &Path) -> Option<Self> {
        let known = [STUDIO, ENGINE, HOOK, HOOK_DLL, "WebView2Loader.dll", THEME_ICON, UNINSTALLER, FILE];
        let files: Vec<_> = known.into_iter().filter(|f| dir.join(f).is_file()).map(String::from).collect();
        [STUDIO, ENGINE, UNINSTALLER].iter().any(|f| dir.join(f).is_file()).then(|| Self { version: String::new(), files })
    }

    pub fn find(dir: &Path) -> Option<Self> { Self::load(dir).or_else(|| Self::guess(dir)) }
}

/// Only plain relative paths: no `..`, drive letters or roots.
pub fn is_safe(path: &str) -> bool {
    !path.is_empty() && !path.contains([':', '\\']) && Path::new(path).components().all(|c| matches!(c, Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use super::is_safe;
    #[test]
    fn rejects_paths_that_escape() {
        assert!(is_safe("WinThemr.exe") && is_safe("a/b.dll"));
        for bad in ["", "../x", "a/../../x", "/x", "C:/x", "a\\b"] { assert!(!is_safe(bad), "{bad}"); }
    }
}
