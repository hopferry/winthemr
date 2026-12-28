//! Everything WinThemr plays itself: effects and music.
//!
//! `Sound` lives on the UI thread and decides what may be heard. The mixer runs
//! on its own thread, which starts with the first sound. A theme without sounds
//! therefore costs nothing.
pub mod decode;
pub mod director;
pub mod mixer;
#[cfg(windows)]
pub mod others;
#[cfg(windows)]
pub mod output;
#[cfg(windows)]
mod system_decoder;

#[cfg(windows)]
pub use service::{Mood, Person, Sound};

#[cfg(windows)]
mod service {
    use super::{director::Director, output::{MusicNews, Order, Output}};
    use crate::render::Poster;
    use serde::{Deserialize, Serialize};
    use std::path::{Path, PathBuf};
    use winthemr_theme::{audio::{Audio, Playlist}, rules::{between, minutes, next_clock_change, Needs}, scene::Condition};

    /// The choice of the person at this PC. A theme can only be quieter.
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    #[serde(default, rename_all = "camelCase")]
    pub struct Person { pub volume: f32, pub muted: bool }
    impl Default for Person { fn default() -> Self { Self { volume: 0.8, muted: false } } }
    impl Person {
        fn file() -> PathBuf { winthemr_system::data_dir().join("sound.json") }
        fn load() -> Self { std::fs::read(Self::file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
        fn save(&self) {
            let write = || -> std::io::Result<()> { std::fs::create_dir_all(winthemr_system::data_dir())?; std::fs::write(Self::file(), serde_json::to_vec_pretty(self)?) };
            if let Err(e) = write() { crate::log!("sound.json: {e}"); }
        }
    }

    /// What is going on around us, for deciding who may be heard.
    #[derive(Debug, Clone, Copy, Default)]
    pub struct Mood { pub others_play: bool, pub full_screen: bool, /** Locked, or the screen is off. */ pub away: bool }

    pub struct Sound {
        poster: Poster,
        output: Option<Output>,
        person: Person,
        audio: Audio,
        root: PathBuf,
        director: Director,
        levels: Option<(f32, f32, f32)>,
        trace: bool,
    }

    impl Sound {
        pub fn new(poster: Poster, seed: u32) -> Self {
            Self { poster, output: None, person: Person::load(), audio: Audio::default(), root: PathBuf::new(), director: Director::new(seed), levels: None, trace: std::env::var_os("WINTHEMR_TRACE_RULES").is_some() }
        }
        pub fn person(&self) -> Person { self.person }
        pub fn set_person(&mut self, person: Person) {
            let volume = if person.volume.is_finite() { person.volume.clamp(0.0, 1.0) } else { self.person.volume };
            self.person = Person { volume, ..person };
            self.person.save();
            self.send_levels(false);
        }

        pub fn set_theme(&mut self, audio: &Audio, root: &Path) {
            let moved = self.root != root;
            if moved { if let Some(o) = &self.output { o.send(Order::Forget); } }
            let cues = if moved { let mut c = self.director.set_lists(&[]); c.extend(self.director.set_lists(&audio.music)); c } else { self.director.set_lists(&audio.music) };
            self.carry_out(cues);
            self.audio = audio.clone();
            self.root = root.to_path_buf();
            self.send_levels(false);
        }

        /// What deciding about music depends on.
        pub fn needs(&self) -> Needs {
            let mut needs = Needs::default();
            if self.director.is_empty() { return needs; }
            for l in self.director.lists() { needs.add_conditions(&l.only_if); }
            needs.music_playing |= self.audio.when_others_play != "off";
            needs.full_screen |= self.audio.mute_in_full_screen;
            needs
        }
        /// Effects ask only when they play; music has to notice.
        pub fn quiet_in_full_screen(&self) -> bool { self.audio.mute_in_full_screen }

        fn quiet_hours(&self) -> bool {
            let a = &self.audio;
            minutes(&a.quiet_from) != minutes(&a.quiet_to) && between(&a.quiet_from, &a.quiet_to, &crate::sources::local_now())
        }

        /// Plays a short sound now, or not at all.
        pub fn effect(&mut self, asset: &str, volume: f32, pitch: f32, full_screen: bool) -> bool {
            if self.person.muted || self.person.volume <= 0.0 || self.quiet_hours() || (full_screen && self.audio.mute_in_full_screen) { return false; }
            self.play(self.root.clone(), asset, volume, pitch);
            true
        }
        /// The studio lets people hear a sound before they choose it.
        pub fn try_out(&mut self, root: PathBuf, asset: &str, volume: f32) { self.play(root, asset, volume, 1.0); }
        fn play(&mut self, root: PathBuf, asset: &str, volume: f32, pitch: f32) {
            self.open();
            if let Some(o) = &self.output { o.send(Order::Effect { root, asset: asset.into(), volume, pitch }); }
        }

        pub fn music(&mut self, playlist: &str, command: &str, now: f64) {
            let cues = self.director.command(playlist, command, now);
            self.carry_out(cues);
        }
        pub fn news(&mut self, news: MusicNews, now: f64) {
            let cues = match news { MusicNews::Ending(v) => self.director.ending(v, now), MusicNews::Ended(v) => self.director.ended(v, false, now), MusicNews::Failed(v) => self.director.ended(v, true, now) };
            self.carry_out(cues);
        }

        /// Starts, holds and changes music. Returns when to look again.
        pub fn update(&mut self, now: f64, mood: Mood, fits: &dyn Fn(&Playlist) -> bool) -> Option<f64> {
            if self.director.is_empty() && !self.director.is_on() { return None; }
            let lower = mood.others_play && self.audio.when_others_play == "lower";
            let allowed = !(self.person.muted || self.person.volume <= 0.0 || mood.away || self.quiet_hours() || (mood.full_screen && self.audio.mute_in_full_screen)
                || (mood.others_play && !lower && self.audio.when_others_play != "off"));
            let cues = self.director.update(now, allowed, fits);
            self.carry_out(cues);
            self.send_levels(lower);
            let quiet = [Condition::Between { from: self.audio.quiet_from.clone(), to: self.audio.quiet_to.clone() }];
            let clock = next_clock_change(self.director.lists().iter().flat_map(|l| &l.only_if).chain(&quiet), &crate::sources::local_now());
            self.director.due().into_iter().chain(clock.map(|c| now + c)).min_by(f64::total_cmp)
        }

        fn carry_out(&mut self, cues: Vec<super::director::Cue>) {
            if cues.is_empty() { return; }
            self.open();
            for cue in cues { if self.trace { crate::log!("music: {cue:?}"); } if let Some(o) = &self.output { o.send(Order::Music { root: self.root.clone(), cue }); } }
        }

        fn open(&mut self) {
            if self.output.is_some() { return; }
            self.output = Some(Output::new(self.poster.clone()));
            self.levels = None;
            self.send_levels(false);
        }

        fn send_levels(&mut self, lower: bool) {
            let one = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
            let (a, p) = (&self.audio, &self.person);
            let levels = (if p.muted { 0.0 } else { p.volume }, one(a.volume) * one(a.effects), one(a.volume) * one(a.music_volume) * if lower { 0.25 } else { 1.0 });
            if self.levels == Some(levels) { return; }
            if let Some(o) = &self.output { o.send(Order::Levels { master: levels.0, effects: levels.1, music: levels.2 }); self.levels = Some(levels); }
        }
    }
}
