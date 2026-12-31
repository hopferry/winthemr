//! Checks for `rules` and `audio`, also used for the rules of a scene.
use super::Checker;
use crate::{audio::Playlist, rules::{minutes, EVENTS, UNAVAILABLE}, scene::{Condition, Do, Rule, Trigger}};
use std::collections::{BTreeMap, HashSet};

pub(super) const SOUNDS: &[&str] = &["ogg", "wav", "mp3", "m4a", "flac"];
const COMPARE: &[&str] = &["=", "!=", "<", ">", "<=", ">="];
const DAY: f32 = 86_400.0;

impl Checker<'_> {
    pub(super) fn sound(&mut self) {
        let theme = self.theme;
        self.count("rules", theme.rules.len(), 500);
        for (i, rule) in theme.rules.iter().enumerate() {
            let at = format!("rules[{i}]");
            self.rule(&at, rule);
            if rule.when.iter().any(in_scene) || rule.run.iter().any(|s| moves_actors(&s.what)) { self.report(&at, "Characters and pages belong to a scene. Put this in the scene's own rules."); }
        }
        let audio = &theme.audio;
        for (name, value) in [("volume", audio.volume), ("effects", audio.effects), ("musicVolume", audio.music_volume)] { self.range(&format!("audio.{name}"), value, 0.0, 1.0); }
        self.choice("audio.whenOthersPlay", &audio.when_others_play, &["off", "lower", "pause"]);
        if !(audio.quiet_from.is_empty() && audio.quiet_to.is_empty()) { self.time("audio.quietFrom", &audio.quiet_from); self.time("audio.quietTo", &audio.quiet_to); }
        self.count("audio.music", audio.music.len(), 50);
        let mut ids = HashSet::new();
        for (i, list) in audio.music.iter().enumerate() {
            let at = format!("audio.music[{i}]");
            if list.id.trim().is_empty() { self.report(&at, "Give this playlist an id."); }
            if !ids.insert(list.id.as_str()) { self.report(&at, "Two playlists have the same id."); }
            self.playlist(&at, list);
        }
    }

    fn playlist(&mut self, at: &str, list: &Playlist) {
        self.count(at, list.tracks.len(), 200);
        for t in &list.tracks { self.asset(at, t, SOUNDS); }
        self.range(&format!("{at}.volume"), list.volume, 0.0, 1.0);
        self.range(&format!("{at}.fade"), list.fade, 0.0, 30.0);
        self.range(&format!("{at}.gap"), list.gap, 0.0, 3600.0);
        for c in &list.only_if { self.condition(at, c, 0); }
    }

    /// What every rule must get right, in a scene or not.
    pub(super) fn rule(&mut self, at: &str, rule: &Rule) {
        self.count(at, rule.when.len() + rule.only_if.len() + rule.run.len(), 100);
        self.range(&format!("{at}.chance"), rule.chance, 0.0, 1.0);
        self.range(&format!("{at}.cooldown"), rule.cooldown, 0.0, DAY);
        for t in &rule.when {
            match t {
                Trigger::System { event, .. } if UNAVAILABLE.contains(&event.as_str()) => self.report(at, "Windows does not tell apps when a notification arrives. Choose a sound for notifications under Sounds instead."),
                Trigger::System { event, .. } if !EVENTS.iter().any(|(name, _)| name == event) => self.report(at, format!("WinThemr knows no event called \"{event}\".")),
                Trigger::Every { seconds, vary } => { self.range(at, *seconds, 0.1, DAY); self.range(at, *vary, 0.0, DAY); }
                Trigger::At { time } => self.time(at, time),
                Trigger::Becomes { value, is, .. } => { self.source(at, value); self.choice(at, is, COMPARE); }
                Trigger::Signal { name } if name.is_empty() => self.report(at, "Say which signal starts this."),
                _ => {}
            }
        }
        for c in &rule.only_if { self.condition(at, c, 0); }
        for s in &rule.run {
            self.range(&format!("{at}.after"), s.after, 0.0, 3600.0);
            match &s.what {
                Do::Sound { sounds, volume, vary } => {
                    if sounds.is_empty() { self.report(at, "Choose a sound."); }
                    self.count(at, sounds.len(), 50);
                    for a in sounds { self.asset(at, a, SOUNDS); }
                    self.range(at, *volume, 0.0, 1.0); self.range(at, *vary, 0.0, 1.0);
                }
                Do::Music { playlist, command } => {
                    self.choice(at, command, &["play", "stop", "next"]);
                    if !(playlist.is_empty() && command != "play") && !self.theme.audio.music.iter().any(|p| p.id == *playlist) { self.report(at, format!("There is no playlist called \"{playlist}\".")); }
                }
                Do::Act { action } => self.action(at, action),
                Do::Set { name, .. } | Do::Add { name, .. } | Do::Signal { name } if name.is_empty() => self.report(at, "Give this a name."),
                _ => {}
            }
        }
    }

    fn condition(&mut self, at: &str, c: &Condition, depth: u32) {
        if depth > 8 { return self.report(at, "These conditions are nested too deeply."); }
        match c {
            Condition::Between { from, to } => { self.time(at, from); self.time(at, to); }
            Condition::Days { days } => for d in days { self.choice(at, d, &["mon", "tue", "wed", "thu", "fri", "sat", "sun"]); },
            Condition::Season { is } => self.choice(at, is, &["spring", "summer", "autumn", "winter"]),
            Condition::Value { value, is, .. } => { self.source(at, value); self.choice(at, is, COMPARE); }
            Condition::AppRunning { app } if app.trim().is_empty() => self.report(at, "Choose an app."),
            Condition::Not { not } => self.condition(at, not, depth + 1),
            Condition::Any { any } => { self.count(at, any.len(), 50); for c in any { self.condition(at, c, depth + 1); } }
            _ => {}
        }
    }

    pub(super) fn time(&mut self, at: &str, time: &str) { if minutes(time).is_none() { self.report(at, "Write the time like 21:30."); } }

    /// `cpu.percent`, or a whole `{text}`.
    fn source(&mut self, at: &str, value: &str) {
        let text = if value.contains('{') { value.to_string() } else { format!("{{{value}}}") };
        self.binding(at, &text, &BTreeMap::new());
    }
}

fn in_scene(t: &Trigger) -> bool {
    matches!(t, Trigger::Click { .. } | Trigger::DoubleClick { .. } | Trigger::HoverStart { .. } | Trigger::HoverEnd { .. } | Trigger::Grabbed { .. } | Trigger::Dropped { .. }
        | Trigger::Landed { .. } | Trigger::Meets { .. } | Trigger::Enters { .. } | Trigger::PageOpened { .. })
}

fn moves_actors(what: &Do) -> bool {
    matches!(what, Do::Animate { .. } | Do::MoveTo { .. } | Do::Tween { .. } | Do::Show { .. } | Do::Hide { .. } | Do::Spawn { .. } | Do::Remove { .. } | Do::Say { .. } | Do::Burst { .. } | Do::Page { .. })
}
