//! The built-in sounds, music and ready-made rules.
use std::collections::BTreeSet;
use winthemr_theme::{builtin, resolve_asset, scene::Do, validate, Theme};

#[test]
fn ready_made_rules_work_in_any_theme() {
    let sets = builtin::rule_sets();
    assert!(sets.len() >= 12, "{}", sets.len());
    let (mut ids, mut names, mut lists) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut all = Theme::default();
    for s in sets {
        assert!(ids.insert(&s.id) && !s.name.is_empty() && !s.description.is_empty(), "{}", s.id);
        assert!(["clicks", "nature", "time", "windows", "music", "fun"].contains(&s.category.as_str()), "{}", s.id);
        assert!(!s.rules.is_empty() || !s.music.is_empty(), "{} does nothing", s.id);
        // Rules are found again by name when a set is switched off.
        for r in &s.rules { assert!(r.name.starts_with(&s.name) && names.insert(&r.name), "{}: \"{}\"", s.id, r.name); }
        for m in &s.music { assert!(lists.insert(&m.id) && !m.tracks.is_empty(), "{}: {}", s.id, m.id); }
        all.rules.extend(s.rules.iter().cloned());
        all.audio.music.extend(s.music.iter().cloned());
    }
    let problems: Vec<_> = validate(&all).into_iter().filter(|p| p.path.starts_with("rules") || p.path.starts_with("audio")).collect();
    assert_eq!(problems, []);
    // Quiet enough to live with: nothing plays at full volume.
    assert!(all.rules.iter().flat_map(|r| &r.run).all(|s| !matches!(&s.what, Do::Sound { volume, .. } if *volume >= 1.0)) || all.rules.is_empty());
}

#[test]
fn the_library_is_complete_and_credited() {
    let (sounds, music) = (builtin::asset_ids("sound"), builtin::asset_ids("music"));
    assert!(sounds.len() > 120 && music.len() >= 10, "{} sounds, {} pieces of music", sounds.len(), music.len());
    for set in ["wood", "paper", "glass", "felt", "brass", "water", "8-bit", "typewriter", "toy", "thumb-piano"] {
        for part in ["click-1", "click-2", "click-3", "hover", "open", "close", "notify", "error"] { assert!(sounds.contains(&format!("{set}/{part}").as_str()), "{set} has no {part}"); }
    }
    let credits = include_str!("../../../content/sounds/CREDITS.md");
    let mut size = 0;
    for id in sounds.iter().map(|s| format!("sound/{s}")).chain(music.iter().map(|m| format!("music/{m}"))) {
        let bytes = resolve_asset(".", &format!("builtin:{id}")).unwrap().bytes().unwrap();
        assert!(bytes.starts_with(b"OggS") || bytes.starts_with(b"RIFF"), "{id}");
        assert!(credits.contains(&format!("`{id}`")), "{id} is not in CREDITS.md");
        size += bytes.len();
    }
    assert!(size < 25 << 20, "{} MB of sound", size >> 20);
}
