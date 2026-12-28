//! Decides which playlist plays and which track comes next. Pure logic; the
//! caller passes the time and carries out the cues.
use winthemr_theme::{audio::Playlist, rules::Random};

/// What to do with music voices.
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Start { voice: u64, asset: String, volume: f32, fade: f32, /** Report this long before the end. */ lead: f32, repeat: bool },
    Stop { voice: u64, fade: f32 },
    Hold { voice: u64 },
    Release { voice: u64 },
}

struct Playing { list: usize, voice: u64, order: Vec<usize>, at: usize, held: bool, /** The pause between tracks ends then. */ gap: Option<f64>, failures: usize }

pub struct Director {
    lists: Vec<Playlist>,
    /// A rule asked for this one.
    asked: Option<usize>,
    /// Stopped by a rule: silent until its conditions were false once.
    stopped: Vec<bool>,
    playing: Option<Playing>,
    voices: u64,
    random: Random,
}

impl Director {
    pub fn new(seed: u32) -> Self { Self { lists: vec![], asked: None, stopped: vec![], playing: None, voices: 0, random: Random::new(seed) } }

    /// A new theme, or an edited one. What did not change keeps playing.
    pub fn set_lists(&mut self, lists: &[Playlist]) -> Vec<Cue> {
        if self.lists == lists { return vec![]; }
        let cue = self.playing.take().map(|p| Cue::Stop { voice: p.voice, fade: 1.0 });
        self.lists = lists.to_vec();
        self.stopped = vec![false; lists.len()];
        self.asked = None;
        cue.into_iter().collect()
    }
    pub fn lists(&self) -> &[Playlist] { &self.lists }
    pub fn is_empty(&self) -> bool { self.lists.iter().all(|l| l.tracks.is_empty()) }
    /// A list is on, even if it is being held.
    pub fn is_on(&self) -> bool { self.playing.is_some() }

    /// `play | stop | next` from a rule. An empty name means whatever plays.
    pub fn command(&mut self, name: &str, command: &str, now: f64) -> Vec<Cue> {
        let list = if name.is_empty() { self.playing.as_ref().map(|p| p.list).or(Some(0)) } else { self.lists.iter().position(|l| l.id == name) };
        let Some(list) = list.filter(|l| *l < self.lists.len()) else { return vec![] };
        match command {
            "play" => { self.asked = Some(list); self.stopped[list] = false; }
            "stop" => { if self.asked == Some(list) { self.asked = None; } self.stopped[list] = true; }
            "next" => if self.playing.as_ref().is_some_and(|p| p.list == list && !p.held) {
                let fade = self.lists[list].fade.min(1.0);
                return self.advance(now, fade);
            },
            _ => {}
        }
        vec![]
    }

    /// `allowed`: music may be heard now. `fits`: a list's conditions hold.
    pub fn update(&mut self, now: f64, allowed: bool, fits: &dyn Fn(&Playlist) -> bool) -> Vec<Cue> {
        let fitting: Vec<bool> = self.lists.iter().map(fits).collect();
        for (s, f) in self.stopped.iter_mut().zip(&fitting) { *s &= *f; }
        let wanted = self.asked.or_else(|| (0..self.lists.len()).find(|&i| self.lists[i].auto && fitting[i] && !self.stopped[i])).filter(|&i| !self.lists[i].tracks.is_empty());
        let mut cues = vec![];
        if self.playing.as_ref().map(|p| p.list) != wanted {
            if let Some(p) = self.playing.take() { if p.gap.is_none() { cues.push(Cue::Stop { voice: p.voice, fade: self.lists[p.list].fade.max(0.3) }); } }
            // Starts only when it can be heard, from the beginning.
            if let Some(list) = wanted.filter(|_| allowed) {
                let order = self.order(list, None);
                self.playing = Some(Playing { list, voice: 0, order, at: 0, held: false, gap: None, failures: 0 });
                cues.push(self.start_track(self.lists[list].fade));
            }
            return cues;
        }
        let Some(p) = &mut self.playing else { return cues };
        if p.held == allowed {
            p.held = !allowed;
            if p.gap.is_none() { cues.push(if allowed { Cue::Release { voice: p.voice } } else { Cue::Hold { voice: p.voice } }); }
        }
        if allowed && p.gap.is_some_and(|t| t <= now) { p.gap = None; let fade = self.lists[p.list].fade.min(1.0); cues.push(self.start_track(fade)); }
        cues
    }

    /// When `update` has something to do by itself.
    pub fn due(&self) -> Option<f64> { self.playing.as_ref().filter(|p| !p.held).and_then(|p| p.gap) }

    /// The track is about to end: the next one starts over it.
    pub fn ending(&mut self, voice: u64, now: f64) -> Vec<Cue> {
        let Some(p) = self.playing.as_mut().filter(|p| p.voice == voice) else { return vec![] };
        p.failures = 0;
        let fade = self.lists[p.list].fade;
        if self.lists[p.list].gap > 0.0 { return vec![]; }
        self.advance(now, fade)
    }

    pub fn ended(&mut self, voice: u64, failed: bool, now: f64) -> Vec<Cue> {
        let Some(p) = self.playing.as_mut().filter(|p| p.voice == voice && p.gap.is_none()) else { return vec![] };
        let list = p.list;
        if failed { p.failures += 1; }
        if p.failures >= p.order.len() {
            // Nothing in this list can be played; do not try forever.
            self.playing = None;
            self.stopped[list] = true;
            if self.asked == Some(list) { self.asked = None; }
            return vec![];
        }
        self.step();
        let gap = f64::from(self.lists[list].gap.max(0.0));
        if gap > 0.0 { if let Some(p) = &mut self.playing { p.gap = Some(now + gap); } return vec![]; }
        vec![self.start_track(0.05)]
    }

    fn advance(&mut self, _now: f64, fade: f32) -> Vec<Cue> {
        let Some(p) = &mut self.playing else { return vec![] };
        let stop = p.gap.take().is_none().then_some(Cue::Stop { voice: p.voice, fade });
        self.step();
        stop.into_iter().chain([self.start_track(fade)]).collect()
    }

    fn step(&mut self) {
        let Some(p) = &self.playing else { return };
        let (list, last, wrap) = (p.list, p.order[p.at], p.at + 1 >= p.order.len());
        let order = wrap.then(|| self.order(list, Some(last)));
        if let Some(p) = &mut self.playing { match order { Some(o) => { p.order = o; p.at = 0; } None => p.at += 1 } }
    }

    fn order(&mut self, list: usize, last: Option<usize>) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.lists[list].tracks.len()).collect();
        if self.lists[list].shuffle {
            for i in (1..order.len()).rev() { let j = self.random.below(i + 1); order.swap(i, j); }
            // Not the same track twice in a row.
            if order.len() > 1 && Some(order[0]) == last { let end = order.len() - 1; order.swap(0, end); }
        }
        order
    }

    fn start_track(&mut self, fade: f32) -> Cue {
        self.voices += 1;
        let p = self.playing.as_mut().expect("only called while a list is on");
        p.voice = self.voices;
        let l = &self.lists[p.list];
        let repeat = l.tracks.len() == 1 && l.gap <= 0.0;
        Cue::Start { voice: p.voice, asset: l.tracks[p.order[p.at]].clone(), volume: l.volume, fade: fade.clamp(0.0, 30.0), lead: if l.gap > 0.0 { 0.0 } else { l.fade.clamp(0.0, 30.0) }, repeat }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn list(id: &str, tracks: &[&str]) -> Playlist { Playlist { id: id.into(), tracks: tracks.iter().map(|t| t.to_string()).collect(), ..Default::default() } }
    fn started(cues: &[Cue]) -> (u64, &str) { cues.iter().find_map(|c| match c { Cue::Start { voice, asset, .. } => Some((*voice, asset.as_str())), _ => None }).unwrap_or((0, "")) }
    const YES: &dyn Fn(&Playlist) -> bool = &|_| true;

    #[test]
    fn tracks_follow_each_other_with_a_cross_fade() {
        let mut d = Director::new(1);
        d.set_lists(&[list("a", &["1", "2"])]);
        assert_eq!(d.update(0.0, true, YES), [Cue::Start { voice: 1, asset: "1".into(), volume: 1.0, fade: 2.0, lead: 2.0, repeat: false }]);
        assert_eq!(d.update(1.0, true, YES), []);
        assert_eq!(d.ending(1, 60.0), [Cue::Stop { voice: 1, fade: 2.0 }, Cue::Start { voice: 2, asset: "2".into(), volume: 1.0, fade: 2.0, lead: 2.0, repeat: false }]);
        assert_eq!(d.ended(1, false, 62.0), [], "the old one is no longer ours");
        assert_eq!(started(&d.ending(2, 99.0)), (3, "1"));
    }

    #[test]
    fn a_gap_is_silent_and_one_track_repeats() {
        let mut d = Director::new(1);
        d.set_lists(&[Playlist { gap: 30.0, ..list("a", &["1"]) }]);
        assert!(matches!(d.update(0.0, true, YES)[..], [Cue::Start { repeat: false, lead: 0.0, .. }]));
        assert_eq!((d.ending(1, 50.0), d.ended(1, false, 50.0)), (vec![], vec![]));
        assert_eq!((d.due(), d.update(79.0, true, YES)), (Some(80.0), vec![]));
        assert_eq!(started(&d.update(80.0, true, YES)), (2, "1"));
        d.set_lists(&[list("a", &["1"])]);
        assert!(matches!(d.update(81.0, true, YES)[..], [Cue::Start { repeat: true, .. }]));
    }

    #[test]
    fn the_first_fitting_list_wins_and_holds_when_others_play() {
        let mut d = Director::new(1);
        d.set_lists(&[list("night", &["n"]), list("day", &["d"])]);
        assert_eq!(started(&d.update(0.0, true, &|l| l.id == "day")), (1, "d"));
        assert_eq!(d.update(1.0, false, &|l| l.id == "day"), [Cue::Hold { voice: 1 }]);
        assert_eq!(d.update(2.0, true, &|l| l.id == "day"), [Cue::Release { voice: 1 }]);
        let cues = d.update(3.0, true, YES);
        assert!(cues[0] == Cue::Stop { voice: 1, fade: 2.0 } && started(&cues) == (2, "n"));
        assert_eq!(d.update(4.0, true, &|_| false), [Cue::Stop { voice: 2, fade: 2.0 }]);
        assert_eq!(d.update(5.0, false, YES), [], "nothing starts while it must be quiet");
    }

    #[test]
    fn rules_play_skip_and_stop() {
        let mut d = Director::new(1);
        d.set_lists(&[Playlist { auto: false, ..list("song", &["1", "2", "3"]) }, list("day", &["d"])]);
        assert_eq!(started(&d.update(0.0, true, YES)).1, "d");
        d.command("song", "play", 1.0);
        assert_eq!(started(&d.update(1.0, true, YES)).1, "1");
        assert_eq!(started(&d.command("song", "next", 2.0)).1, "2");
        d.command("song", "stop", 3.0);
        assert_eq!(started(&d.update(3.0, true, YES)).1, "d");
        d.command("day", "stop", 4.0);
        assert!(matches!(d.update(4.0, true, YES)[..], [Cue::Stop { .. }]));
        assert_eq!(d.update(5.0, true, YES), [], "stays off");
        d.update(6.0, true, &|_| false);
        assert_eq!(started(&d.update(7.0, true, YES)).1, "d", "until its time comes again");
        assert_eq!(d.command("unknown", "play", 8.0), []);
    }

    #[test]
    fn broken_tracks_do_not_spin() {
        let mut d = Director::new(1);
        d.set_lists(&[list("a", &["1", "2"])]);
        d.update(0.0, true, YES);
        assert_eq!(started(&d.ended(1, true, 0.1)), (2, "2"));
        assert_eq!(d.ended(2, true, 0.2), []);
        assert_eq!(d.update(1.0, true, YES), []);
    }

    #[test]
    fn shuffle_plays_everything_and_repeats_nothing() {
        let mut d = Director::new(5);
        d.set_lists(&[Playlist { shuffle: true, ..list("a", &["1", "2", "3", "4"]) }]);
        let mut last = started(&d.update(0.0, true, YES)).0;
        let mut heard = vec![d.lists[0].tracks[d.playing.as_ref().unwrap().order[0]].clone()];
        for _ in 0..39 { let cues = d.ending(last, 0.0); let (v, a) = started(&cues); last = v; heard.push(a.into()); }
        assert!(heard.windows(2).all(|w| w[0] != w[1]));
        for round in heard.chunks(4) { let mut r = round.to_vec(); r.sort(); assert_eq!(r, ["1", "2", "3", "4"]); }
    }
}
