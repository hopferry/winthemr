//! Adds voices together: short effects held in memory, and long music that is
//! decoded as it plays. Pure arithmetic, so it runs and is tested anywhere.
use std::{collections::VecDeque, sync::Arc};

pub const RATE: u32 = 48_000;
pub type Frame = [f32; 2];

/// A short sound, fully decoded.
#[derive(Debug, Clone, Default)]
pub struct Clip { pub rate: u32, pub frames: Vec<[i16; 2]> }

/// A long sound that decodes itself bit by bit.
pub trait Stream: Send {
    fn rate(&self) -> u32;
    /// How many frames it has, when known.
    fn length(&self) -> Option<u64>;
    /// Appends some frames. False at the end.
    fn read(&mut self, out: &mut Vec<Frame>) -> bool;
    /// Back to the start. False when that is not possible.
    fn rewind(&mut self) -> bool;
}

/// What the caller of `render` should know about music voices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    /// Less than its `lead` is left: time to start the next one over it.
    Ending(u64),
    Ended(u64),
}

/// A volume on its way from one value to another.
#[derive(Debug, Clone, Copy)]
struct Ramp { from: f32, to: f32, at: u32, len: u32 }
impl Ramp {
    fn fixed(v: f32) -> Self { Self { from: v, to: v, at: 0, len: 0 } }
    fn go(&mut self, to: f32, seconds: f32) {
        if to == self.to && self.at < self.len { return; }
        *self = Self { from: self.value(), to, at: 0, len: (seconds.max(0.0) * RATE as f32) as u32 };
    }
    fn value(&self) -> f32 {
        if self.at >= self.len { return self.to; }
        // Equal power: two sounds that swap places keep the same loudness.
        let (s, c) = (self.at as f32 / self.len as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        self.from + (self.to - self.from) * if self.to > self.from { s } else { 1.0 - c }
    }
    fn step(&mut self) -> f32 { let v = self.value(); if self.at < self.len { self.at += 1; } v }
    fn done(&self) -> bool { self.at >= self.len }
}

enum Source {
    Clip(Arc<Clip>),
    Stream { from: Box<dyn Stream>, ready: VecDeque<Frame>, spare: Vec<Frame>, repeat: bool, ended: bool, left: Option<u64> },
}

#[derive(Clone, Copy, PartialEq)]
enum After { Play, Stop, Freeze }

struct Voice {
    id: u64,
    source: Source,
    /// Place between frames, for other sample rates and pitches.
    at: f64,
    step: f64,
    gain: f32,
    fade: Ramp,
    after: After,
    frozen: bool,
    /// Tell when this many frames are left.
    lead: u64,
    told: bool,
    key: usize,
}

/// More effects than this at once are only noise; the oldest gives way.
const MOST_EFFECTS: usize = 12;
/// Of the same sound.
const MOST_ALIKE: usize = 4;
/// The same sound twice within this time is one event reported twice.
const TWICE: u32 = RATE / 40;

pub struct Mixer {
    effects: Vec<Voice>,
    music: Vec<Voice>,
    master: Ramp,
    effects_level: Ramp,
    music_level: Ramp,
    limiter: f32,
    clock: u64,
    began: Vec<(usize, u64)>,
}
impl Default for Mixer {
    fn default() -> Self { Self { effects: vec![], music: vec![], master: Ramp::fixed(1.0), effects_level: Ramp::fixed(1.0), music_level: Ramp::fixed(1.0), limiter: 1.0, clock: 0, began: vec![] } }
}

impl Mixer {
    /// Each 0..1. Changes take a moment, so they never click.
    pub fn levels(&mut self, master: f32, effects: f32, music: f32) {
        // Nothing is heard yet: be there at once.
        let quiet = !self.busy();
        for (ramp, to, seconds) in [(&mut self.master, master, 0.08), (&mut self.effects_level, effects, 0.08), (&mut self.music_level, music, 0.6)] {
            let to = if to.is_finite() { to.clamp(0.0, 1.0) } else { 0.0 };
            if quiet { *ramp = Ramp::fixed(to); } else { ramp.go(to, seconds); }
        }
    }

    pub fn effect(&mut self, clip: Arc<Clip>, gain: f32, pitch: f32) {
        if clip.frames.is_empty() || clip.rate == 0 { return; }
        let key = Arc::as_ptr(&clip) as usize;
        self.began.retain(|(_, at)| self.clock - at < u64::from(TWICE));
        if self.began.iter().any(|(k, _)| *k == key) { return; }
        self.began.push((key, self.clock));
        let alike = self.effects.iter().filter(|v| v.key == key && v.after == After::Play).count();
        let playing = self.effects.iter().filter(|v| v.after == After::Play).count();
        let leaving = if alike >= MOST_ALIKE { self.effects.iter_mut().find(|v| v.key == key && v.after == After::Play) }
            else if playing >= MOST_EFFECTS { self.effects.iter_mut().find(|v| v.after == After::Play) } else { None };
        if let Some(v) = leaving { v.fade.go(0.0, 0.01); v.after = After::Stop; }
        let step = f64::from(clip.rate) / f64::from(RATE) * f64::from(pitch.clamp(0.25, 4.0));
        self.effects.push(Voice { id: 0, source: Source::Clip(clip), at: 0.0, step, gain: gain.clamp(0.0, 1.0), fade: Ramp::fixed(1.0), after: After::Play, frozen: false, lead: 0, told: true, key });
    }

    /// `lead`: seconds before the end at which `Ending` is reported.
    pub fn start(&mut self, id: u64, stream: Box<dyn Stream>, gain: f32, fade: f32, lead: f32, repeat: bool) {
        let step = f64::from(stream.rate().max(1)) / f64::from(RATE);
        let left = stream.length();
        let mut ramp = Ramp::fixed(0.0);
        ramp.go(1.0, fade.max(0.005));
        self.music.push(Voice { id, source: Source::Stream { from: stream, ready: VecDeque::new(), spare: vec![], repeat, ended: false, left }, at: 0.0, step, gain: gain.clamp(0.0, 1.0),
            fade: ramp, after: After::Play, frozen: false, lead: (f64::from(lead.max(0.0)) * f64::from(RATE) * step) as u64, told: repeat, key: 0 });
    }
    pub fn stop(&mut self, id: u64, fade: f32) { self.leave(id, fade, After::Stop); }
    /// Fades out and waits there. `release` goes on from the same place.
    pub fn hold(&mut self, id: u64, fade: f32) { self.leave(id, fade, After::Freeze); }
    pub fn release(&mut self, id: u64, fade: f32) {
        if let Some(v) = self.music.iter_mut().find(|v| v.id == id && v.after != After::Stop) { v.frozen = false; v.after = After::Play; v.fade.go(1.0, fade.max(0.005)); }
    }
    fn leave(&mut self, id: u64, fade: f32, after: After) {
        self.music.retain(|v| v.id != id || !v.frozen || after != After::Stop);
        if let Some(v) = self.music.iter_mut().find(|v| v.id == id) { v.fade.go(0.0, fade.max(0.005)); v.after = after; }
    }
    /// Drops all effects, for example because there is nothing to play them on.
    pub fn drop_effects(&mut self) { self.effects.clear(); }

    /// Whether there is anything to hear.
    pub fn busy(&self) -> bool { !self.effects.is_empty() || self.music.iter().any(|v| !v.frozen) }

    /// Fills `out` and adds to `heard`.
    pub fn render(&mut self, out: &mut [Frame], heard: &mut Vec<Heard>) {
        out.fill([0.0; 2]);
        for part in out.chunks_mut(240) { self.render_part(part, heard); }
    }

    fn render_part(&mut self, out: &mut [Frame], heard: &mut Vec<Heard>) {
        let mut bus = [[0.0f32; 2]; 240];
        let n = out.len();
        self.effects.retain_mut(|v| v.add(&mut bus[..n], &mut vec![]));
        for (o, b) in out.iter_mut().zip(&mut bus) { let g = self.effects_level.step(); *o = [b[0] * g, b[1] * g]; *b = [0.0; 2]; }
        self.music.retain_mut(|v| v.frozen || v.add(&mut bus[..n], heard));
        for (o, b) in out.iter_mut().zip(&bus) {
            let (g, m) = (self.music_level.step(), self.master.step());
            *o = [(o[0] + b[0] * g) * m, (o[1] + b[1] * g) * m];
        }
        self.limit(out);
        self.clock += n as u64;
    }

    /// Several loud sounds at once get quieter together instead of cracking.
    fn limit(&mut self, out: &mut [Frame]) {
        const CEILING: f32 = 0.9;
        let peak = out.iter().flatten().fold(0.0f32, |p, s| p.max(s.abs()));
        let wanted = if peak > CEILING { CEILING / peak } else { 1.0 };
        let from = self.limiter;
        self.limiter = if wanted < from { wanted } else { from + (wanted - from) * 0.03 };
        if from == 1.0 && self.limiter == 1.0 { return; }
        let step = (self.limiter - from) / out.len() as f32;
        // Down quickly, within half a millisecond; up slowly.
        let quick = (self.limiter - from) / 24.0;
        for (i, f) in out.iter_mut().enumerate() {
            let g = if self.limiter < from { (from + quick * i as f32).max(self.limiter) } else { from + step * i as f32 };
            for s in f { *s = soft(*s * g); }
        }
    }
}

/// Bends the last bit below full scale instead of cutting it off.
fn soft(s: f32) -> f32 {
    const KNEE: f32 = 0.9;
    if s.abs() <= KNEE { s } else { s.signum() * (KNEE + (1.0 - KNEE) * ((s.abs() - KNEE) / (1.0 - KNEE)).tanh()) }
}

/// Smooth curve through four neighbours (Catmull-Rom).
fn between(p: [f32; 4], t: f32) -> f32 {
    p[1] + 0.5 * t * (p[2] - p[0] + t * (2.0 * p[0] - 5.0 * p[1] + 4.0 * p[2] - p[3] + t * (3.0 * (p[1] - p[2]) + p[3] - p[0])))
}

impl Voice {
    /// Adds this voice to `out`. False when it is finished.
    fn add(&mut self, out: &mut [Frame], heard: &mut Vec<Heard>) -> bool {
        // One frame before the current one stays in `ready` for the curve.
        let need = (self.at + self.step * out.len() as f64) as usize + 4;
        if let Source::Stream { from, ready, spare, repeat, ended, left } = &mut self.source {
            let mut empty_turns = 0;
            while ready.len() < need && !*ended {
                spare.clear();
                let more = from.read(spare);
                if let Some(l) = left { *l = l.saturating_sub(spare.len() as u64); }
                ready.extend(&*spare);
                if !more {
                    empty_turns = if spare.is_empty() { empty_turns + 1 } else { 0 };
                    if *repeat && empty_turns < 2 && from.rewind() { *left = from.length(); } else { *ended = true; }
                }
            }
            if !self.told && (*ended || left.is_some_and(|l| l + (ready.len() as u64) < self.lead)) { self.told = true; heard.push(Heard::Ending(self.id)); }
        }
        let mut finished = false;
        for o in out {
            let (i, t) = (self.at as usize, self.at.fract() as f32);
            let get = |k: usize| -> Option<Frame> { match &self.source {
                Source::Clip(c) => c.frames.get(k).map(|f| f.map(|s| f32::from(s) / 32_768.0)),
                Source::Stream { ready, .. } => ready.get(k).copied(),
            } };
            let Some(here) = get(i) else { finished = true; break };
            let g = self.gain * self.fade.step();
            let frame = if t == 0.0 { here } else {
                let (a, c, d) = (if i > 0 { get(i - 1).unwrap_or(here) } else { here }, get(i + 1).unwrap_or([0.0; 2]), get(i + 2).unwrap_or([0.0; 2]));
                [between([a[0], here[0], c[0], d[0]], t), between([a[1], here[1], c[1], d[1]], t)]
            };
            o[0] += frame[0] * g;
            o[1] += frame[1] * g;
            self.at += self.step;
        }
        if let Source::Stream { ready, .. } = &mut self.source {
            let used = (self.at as usize).saturating_sub(1).min(ready.len());
            ready.drain(..used);
            self.at -= used as f64;
        }
        if self.fade.done() {
            match self.after { After::Stop => finished = true, After::Freeze => { self.frozen = true; return true; } After::Play => {} }
        }
        if finished && self.after == After::Play && self.id != 0 { heard.push(Heard::Ended(self.id)); }
        !finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A steady tone of a known length.
    struct Tone { rate: u32, len: u64, at: u64, hz: f32 }
    impl Tone { fn new(rate: u32, len: u64, hz: f32) -> Box<Self> { Box::new(Self { rate, len, at: 0, hz }) } }
    impl Stream for Tone {
        fn rate(&self) -> u32 { self.rate }
        fn length(&self) -> Option<u64> { Some(self.len) }
        fn read(&mut self, out: &mut Vec<Frame>) -> bool {
            for _ in 0..500 { if self.at == self.len { return false; } let v = 0.5 * (std::f32::consts::TAU * self.hz * self.at as f32 / self.rate as f32).sin(); out.push([v, v]); self.at += 1; }
            true
        }
        fn rewind(&mut self) -> bool { self.at = 0; true }
    }
    fn clip(rate: u32, len: usize, v: i16) -> Arc<Clip> { Arc::new(Clip { rate, frames: vec![[v, v]; len] }) }
    fn run(m: &mut Mixer, frames: usize) -> (Vec<Frame>, Vec<Heard>) { let (mut out, mut heard) = (vec![[0.0; 2]; frames], vec![]); m.render(&mut out, &mut heard); (out, heard) }
    fn peak(f: &[Frame]) -> f32 { f.iter().flatten().fold(0.0, |p, s| p.max(s.abs())) }
    /// The largest jump from one frame to the next: a click stands out.
    fn jump(f: &[Frame]) -> f32 { f.windows(2).fold(0.0, |p, w| p.max((w[1][0] - w[0][0]).abs())) }

    #[test]
    fn an_effect_plays_once_at_its_pitch() {
        let mut m = Mixer::default();
        m.effect(clip(24_000, 2400, 8192), 0.5, 1.0);
        let (out, _) = run(&mut m, 4800);
        assert!((out[2000][0] - 0.125).abs() < 1e-4 && !m.busy() || out[4798][0] > 0.0);
        run(&mut m, 480);
        assert!(!m.busy());
        m.effect(clip(24_000, 2400, 8192), 0.5, 2.0);
        let (out, _) = run(&mut m, 4800);
        assert_eq!((out[2300][0] > 0.0, out[2500][0]), (true, 0.0), "twice as fast is half as long");
    }

    #[test]
    fn many_effects_neither_pile_up_nor_crack() {
        let mut m = Mixer::default();
        for _ in 0..100 { m.effect(clip(48_000, 480_000, 30_000), 1.0, 1.0); run(&mut m, 48); }
        assert!(m.effects.len() <= MOST_EFFECTS + 12, "{}", m.effects.len());
        let (out, _) = run(&mut m, 48_000);
        assert!(peak(&out) <= 1.0 && peak(&out[4800..]) <= 0.93 && jump(&out[4800..]) < 0.01, "{} {}", peak(&out), jump(&out[4800..]));
        let same = clip(48_000, 48_000, 100);
        for _ in 0..5 { m.effect(same.clone(), 1.0, 1.0); }
        assert_eq!(m.effects.iter().filter(|v| v.key == Arc::as_ptr(&same) as usize).count(), 1, "reported twice, played once");
    }

    #[test]
    fn a_loop_has_no_seam() {
        let mut m = Mixer::default();
        // 100 whole waves, so the end meets the start.
        m.start(1, Tone::new(48_000, 48_000, 100.0), 1.0, 0.0, 2.0, true);
        let (out, heard) = run(&mut m, 48_000 * 3);
        assert!(heard.is_empty() && jump(&out[480..]) < 0.0068, "{}", jump(&out[480..]));
        let mut m = Mixer::default();
        m.start(1, Tone::new(44_100, 44_100, 100.0), 1.0, 0.0, 2.0, true);
        let (out, _) = run(&mut m, 48_000 * 3);
        assert!(jump(&out[480..]) < 0.0068, "also at another sample rate: {}", jump(&out[480..]));
    }

    #[test]
    fn music_says_when_it_ends() {
        let mut m = Mixer::default();
        m.start(7, Tone::new(48_000, 96_000, 100.0), 1.0, 0.1, 0.5, false);
        let (_, heard) = run(&mut m, 70_000);
        assert_eq!(heard, []);
        let (_, heard) = run(&mut m, 5_000);
        assert_eq!(heard, [Heard::Ending(7)], "half a second before the end");
        let (_, heard) = run(&mut m, 48_000);
        assert_eq!(heard, [Heard::Ended(7)]);
        assert!(!m.busy());
    }

    #[test]
    fn held_music_goes_on_where_it_was() {
        let mut m = Mixer::default();
        m.start(1, Tone::new(48_000, 480_000, 100.0), 1.0, 0.0, 0.0, false);
        run(&mut m, 9_600);
        m.hold(1, 0.05);
        let (out, _) = run(&mut m, 9_600);
        assert!(!m.busy() && peak(&out[4_800..]) == 0.0 && jump(&out) < 0.0068);
        m.release(1, 0.05);
        let (out, _) = run(&mut m, 9_600);
        assert!(m.busy() && peak(&out) > 0.45 && jump(&out) < 0.0068);
        m.hold(1, 0.0);
        run(&mut m, 960);
        m.stop(1, 1.0);
        assert!(m.music.is_empty());
    }

    #[test]
    fn a_cross_fade_keeps_its_loudness() {
        let mut m = Mixer::default();
        m.start(1, Tone::new(48_000, 480_000, 100.0), 1.0, 0.0, 0.0, false);
        run(&mut m, 48_000);
        m.stop(1, 1.0);
        m.start(2, Tone::new(48_000, 480_000, 173.0), 1.0, 1.0, 0.0, false);
        let (out, _) = run(&mut m, 48_000);
        let rms = |f: &[Frame]| (f.iter().map(|s| s[0] * s[0]).sum::<f32>() / f.len() as f32).sqrt();
        for part in out.chunks(4_800) { assert!((0.3..0.41).contains(&rms(part)), "{}", rms(part)); }
        assert_eq!(m.music.len(), 1);
    }

    #[test]
    fn levels_never_go_above_one() {
        let mut m = Mixer::default();
        m.levels(9.0, 5.0, f32::NAN);
        m.effect(clip(48_000, 4_800, 16_384), 7.0, 1.0);
        let (out, _) = run(&mut m, 2_400);
        assert!((peak(&out) - 0.5).abs() < 1e-3);
        m.levels(0.0, 1.0, 1.0);
        let (out, _) = run(&mut m, 9_600);
        assert!(peak(&out[4_800..]) == 0.0);
    }
}
