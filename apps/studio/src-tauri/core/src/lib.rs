//! Everything the studio does outside its window. Knows nothing about Tauri,
//! so it can be tested on its own.
#[cfg(windows)]
pub mod autostart;
pub mod content;
#[cfg(windows)]
pub mod engine;
pub mod fonts;
pub mod store;
pub mod update;

/// Errors end up in front of the user, so they are plain sentences.
pub type Result<T> = std::result::Result<T, String>;

pub(crate) fn words(e: impl std::fmt::Display) -> String { e.to_string() }

#[cfg(test)]
mod tests {
    /// The page fills in missing fields from its own copy of the defaults.
    #[test]
    fn the_pages_defaults_are_the_models_defaults() {
        let real = include!("../../defaults.rs.inc");
        let page: std::collections::BTreeMap<String, serde_json::Value> = serde_json::from_str(include_str!("../../../src/lib/model/defaults.json")).unwrap();
        // WRITE_DEFAULTS=1 cargo test ... brings the page's copy up to date.
        if std::env::var_os("WRITE_DEFAULTS").is_some() {
            let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/lib/model/defaults.json");
            return std::fs::write(file, serde_json::to_string_pretty(&real).unwrap() + "\n").unwrap();
        }
        for (name, value) in real { assert_eq!(page.get(name), Some(&value), "{name}: update src/lib/model/defaults.json"); }
    }
}
