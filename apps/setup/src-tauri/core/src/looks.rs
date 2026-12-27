//! The built-in themes offered as a first look.
use crate::{log, win::process};
use std::time::Duration;
use winthemr_theme::{builtin, ipc::{Request, Response}, Theme};

/// Very different from each other on purpose. `samples.ts` lists them too.
const FAVOURITES: [&str; 5] = ["northern-lights", "paper-hills", "night-drive", "bubblegum", "late-shift"];

pub fn choices() -> Vec<&'static Theme> { FAVOURITES.iter().filter_map(|id| find(id)).collect() }

pub fn find(id: &str) -> Option<&'static Theme> { builtin::themes().iter().find(|t| t.meta.id == id) }

/// Asks the running engine to show a theme. Returns warnings in plain words.
pub fn apply(id: &str) -> Vec<String> {
    const LATER: &str = "WinThemr is installed, but the look couldn't be applied yet. You can pick it in WinThemr.";
    let Some(theme) = find(id) else { return vec![format!("There is no built-in look called \"{id}\".")] };
    if !process::wait_for_engine(Duration::from_secs(12)) { log::line("engine doesn't answer"); return vec![LATER.into()]; }
    // Built-in themes have no folder of their own.
    let request = Request::Apply { theme: Box::new(theme.clone()), root: String::new() };
    match process::ask_engine(&request, Duration::from_secs(45)) {
        Ok(Response::Applied { warnings }) => warnings,
        Ok(Response::Ok) => vec![],
        other => { log::line(format!("apply: {other:?}")); vec![LATER.into()] }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_favourite_exists() { assert_eq!(super::choices().len(), super::FAVOURITES.len()); }
}
