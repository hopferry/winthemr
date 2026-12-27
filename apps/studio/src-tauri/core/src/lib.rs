//! Everything the studio does outside its window. Knows nothing about Tauri,
//! so it can be tested on its own.
#[cfg(windows)]
pub mod autostart;
pub mod content;
#[cfg(windows)]
pub mod engine;
pub mod store;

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
        for (name, value) in real { assert_eq!(page.get(name), Some(&value), "{name}: update src/lib/model/defaults.json"); }
    }
}
