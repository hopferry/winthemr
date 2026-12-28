//! Hears what the PC is playing (WASAPI loopback) and turns it into a spectrum.
//! The thread exists only while somebody holds an `Ear`, and Windows does not
//! wake it while nothing is playing.
use super::worker::{Signals, Worker};
use crate::render::Poster;
use std::{sync::{atomic::{AtomicBool, Ordering}, Mutex, OnceLock, Weak, Arc}, time::{Duration, Instant}};
use windows::Win32::{Media::Audio::*, System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL}};

pub const BANDS: usize = 64;
const WINDOW: usize = 1024;

#[derive(Clone, Copy)]
struct Heard { bands: [f32; BANDS], loudness: f32, at: Option<Instant> }
static HEARD: Mutex<Heard> = Mutex::new(Heard { bands: [0.0; BANDS], loudness: 0.0, at: None });
static SHARED: Mutex<Weak<Worker>> = Mutex::new(Weak::new());
static POSTER: OnceLock<Mutex<Poster>> = OnceLock::new();

/// Sent to the widgets when silence ends.
pub struct SoundStarted;
/// Sent to the rules on a beat, while `tell_beats` is on.
pub struct Beat;
static BEATS: AtomicBool = AtomicBool::new(false);
pub fn tell_beats(on: bool) { BEATS.store(on, Ordering::Relaxed); }

pub fn init(poster: Poster) { let _ = POSTER.set(Mutex::new(poster)); }

/// Keeps listening for as long as it exists.
pub struct Ear(#[allow(dead_code)] Arc<Worker>);

impl Ear {
    pub fn new() -> Self {
        let mut shared = SHARED.lock().unwrap();
        let worker = shared.upgrade().unwrap_or_else(|| {
            let w = Arc::new(Worker::spawn("audio", listen));
            *shared = Arc::downgrade(&w);
            w
        });
        Self(worker)
    }
    /// 0..1, falling softly after the sound stops.
    pub fn loudness(&self) -> f32 { let h = *HEARD.lock().unwrap(); h.loudness * fade(&h) }
    /// The spectrum from low to high notes, 0..1 each.
    pub fn bands(&self) -> [f32; BANDS] { let h = *HEARD.lock().unwrap(); let k = fade(&h); h.bands.map(|b| b * k) }
    pub fn is_silent(&self) -> bool { self.loudness() < 0.004 }
}
fn fade(h: &Heard) -> f32 { h.at.map_or(0.0, |at| 1.0 - ((at.elapsed().as_secs_f32() - 0.12) / 0.5).clamp(0.0, 1.0)) }

fn listen(signals: Signals) {
    let mut told = false;
    loop {
        if let Err(e) = capture(&signals) {
            // No sound device, or it was unplugged. Look again now and then.
            if !std::mem::replace(&mut told, true) { crate::log!("audio: {}", e.message()); }
            if !signals.wait(Some(Duration::from_secs(10))) { return; }
        } else { return; }
    }
}

/// Returns `Ok` when the thread should end, an error to start over.
fn capture(signals: &Signals) -> windows::core::Result<()> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let id = device.GetId()?;
        let id_text = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0.cast()));
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let (channels, rate, bits) = ((*format).nChannels as usize, (*format).nSamplesPerSec as f32, (*format).wBitsPerSample);
        let started = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK, 1_000_000, 0, format, None);
        CoTaskMemFree(Some(format.cast()));
        started?;
        client.SetEventHandle(signals.wake.0)?;
        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        let mut spectrum = Spectrum::new(rate);
        let mut drum = Drum::default();
        let (mut last_sound, mut checked) = (None::<Instant>, Instant::now());
        loop {
            // The time limit is only there to notice a new default device.
            if !signals.wait(Some(Duration::from_secs(8))) { let _ = client.Stop(); return Ok(()); }
            while capture.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                if bits == 32 && !silent && !data.is_null() {
                    let samples = std::slice::from_raw_parts(data.cast::<f32>(), frames as usize * channels);
                    for frame in samples.chunks_exact(channels) { spectrum.push(frame.iter().sum::<f32>() / channels as f32); }
                }
                capture.ReleaseBuffer(frames)?;
            }
            if let Some((bands, loudness)) = spectrum.take() {
                let now = Instant::now();
                if BEATS.load(Ordering::Relaxed) && drum.hit(&bands, now) { if let Some(p) = POSTER.get() { p.lock().unwrap().to("rules", Beat); } }
                if loudness > 0.004 {
                    *HEARD.lock().unwrap() = Heard { bands, loudness, at: Some(now) };
                    if last_sound.is_none_or(|t| now - t > Duration::from_millis(500)) {
                        if let Some(p) = POSTER.get() { p.lock().unwrap().to("widgets", SoundStarted); }
                    }
                    last_sound = Some(now);
                }
            }
            if checked.elapsed() > Duration::from_secs(8) {
                checked = Instant::now();
                let now = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?.GetId()?;
                let same = now.to_string().unwrap_or_default() == id_text;
                CoTaskMemFree(Some(now.0.cast()));
                if !same { return Err(windows::core::Error::new(AUDCLNT_E_DEVICE_INVALIDATED, "the sound device changed")); }
            }
        }
    }
}

/// Notices when the low notes jump up: drums and basses.
#[derive(Default)]
struct Drum { level: f32, usual: f32, last: Option<Instant> }
impl Drum {
    fn hit(&mut self, bands: &[f32; BANDS], now: Instant) -> bool {
        let level = bands[..12].iter().sum::<f32>() / 12.0;
        let rise = level - std::mem::replace(&mut self.level, level);
        self.usual += (rise.max(0.0) - self.usual) * 0.05;
        // Faster than 240 a minute is not a beat but a roll.
        let hit = rise > 0.05 && rise > self.usual * 2.5 && self.last.is_none_or(|t| now - t > Duration::from_millis(250));
        if hit { self.last = Some(now); }
        hit
    }
}

struct Spectrum { samples: Vec<f32>, smooth: [f32; BANDS], loud: f32, rate: f32 }

impl Spectrum {
    fn new(rate: f32) -> Self { Self { samples: Vec::with_capacity(WINDOW * 2), smooth: [0.0; BANDS], loud: 0.0, rate } }
    fn push(&mut self, sample: f32) { if self.samples.len() < WINDOW * 4 { self.samples.push(sample); } }

    /// Works through what was heard since the last call, newest part only.
    fn take(&mut self) -> Option<([f32; BANDS], f32)> {
        if self.samples.len() < WINDOW { return None; }
        let start = self.samples.len() - WINDOW;
        let mut re: Vec<f32> = self.samples[start..].iter().enumerate()
            .map(|(i, s)| s * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / WINDOW as f32).cos())).collect();
        let rms = (self.samples[start..].iter().map(|s| s * s).sum::<f32>() / WINDOW as f32).sqrt();
        // Half a window stays, so windows overlap and nothing is missed.
        self.samples.drain(..self.samples.len() - WINDOW / 2);
        let mut im = vec![0.0; WINDOW];
        fft(&mut re, &mut im);
        // 40 Hz to 14 kHz, evenly spaced to the ear.
        let bin = |k: f32| (40.0 * 350f32.powf(k) / self.rate * WINDOW as f32).max(1.0);
        for i in 0..BANDS {
            let (a, b) = (bin(i as f32 / BANDS as f32), bin((i + 1) as f32 / BANDS as f32));
            let (a, b) = (a as usize, (b.ceil() as usize).clamp(a as usize + 1, WINDOW / 2));
            let peak = (a..b).map(|n| re[n].hypot(im[n])).fold(0.0, f32::max) / (WINDOW as f32 / 4.0);
            // Decibels to 0..1; high notes are quieter in most music.
            let level = ((20.0 * peak.max(1e-6).log10() + 62.0 + i as f32 / BANDS as f32 * 12.0) / 58.0).clamp(0.0, 1.0);
            self.smooth[i] += (level - self.smooth[i]) * if level > self.smooth[i] { 0.6 } else { 0.18 };
        }
        let loud = (rms * 2.6).min(1.0).sqrt();
        self.loud += (loud - self.loud) * if loud > self.loud { 0.6 } else { 0.12 };
        Some((self.smooth, self.loud))
    }
}

/// In-place radix-2 FFT. The length must be a power of two.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut size = 2;
    while size <= n {
        let (step_im, step_re) = (-std::f32::consts::TAU / size as f32).sin_cos();
        for start in (0..n).step_by(size) {
            let (mut wr, mut wi) = (1.0, 0.0);
            for k in start..start + size / 2 {
                let m = k + size / 2;
                let (tr, ti) = (re[m] * wr - im[m] * wi, re[m] * wi + im[m] * wr);
                re[m] = re[k] - tr; im[m] = im[k] - ti;
                re[k] += tr; im[k] += ti;
                (wr, wi) = (wr * step_re - wi * step_im, wr * step_im + wi * step_re);
            }
        }
        size *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tone_lands_in_the_right_band() {
        let mut s = Spectrum::new(48_000.0);
        let tone = |hz: f32, i: usize| (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin() * 0.5;
        for i in 0..WINDOW { s.push(tone(1000.0, i)); }
        let (bands, loudness) = s.take().unwrap();
        let loudest = (0..BANDS).max_by(|a, b| bands[*a].total_cmp(&bands[*b])).unwrap();
        // 1 kHz sits at ln(1000/40)/ln(350) = 55 % of the range.
        assert!((loudest as f32 / BANDS as f32 - 0.55).abs() < 0.05, "band {loudest}");
        assert!(loudness > 0.3);
    }
    #[test]
    fn a_drum_is_a_beat_and_a_steady_tone_is_not() {
        let start = Instant::now();
        let mut hits = |level: &dyn Fn(usize) -> f32| { let mut d = Drum::default(); (0..200).filter(|i| d.hit(&[level(*i); BANDS], start + Duration::from_millis(*i as u64 * 20))).count() };
        // Every half second for four seconds, falling in between.
        assert_eq!(hits(&|i| 0.8 - (i % 25) as f32 * 0.03), 8);
        assert!(hits(&|_| 0.7) <= 1);
    }
    #[test]
    fn silence_stays_silent() {
        let mut s = Spectrum::new(48_000.0);
        for _ in 0..WINDOW { s.push(0.0); }
        let (bands, loudness) = s.take().unwrap();
        assert!(loudness < 0.001 && bands.iter().all(|b| *b < 0.01));
    }
}
