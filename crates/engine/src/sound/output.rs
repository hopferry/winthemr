//! The thread that owns the sound device. It opens the device for the first
//! sound, closes it again after a few seconds of silence, moves along when the
//! default device changes, and otherwise sleeps without waking up.
use super::{decode, director::Cue, mixer::{Clip, Frame, Heard, Mixer, RATE}};
use crate::{render::Poster, sources::worker::Event};
use anyhow::Result;
use std::{collections::{HashMap, HashSet}, io::Write, path::PathBuf, sync::{mpsc, Arc}, time::{Duration, Instant}};
use windows::{
    core::{implement, w, PCWSTR},
    Win32::{
        Foundation::{PROPERTYKEY, WAIT_OBJECT_0},
        Media::{Audio::*, KernelStreaming::{WAVE_FORMAT_EXTENSIBLE}},
        System::{Com::*, Threading::*},
    },
};
use winthemr_theme::{resolve_asset, Asset};

/// Open this long after the last sound, because sounds come in bursts.
const LINGER: Duration = Duration::from_secs(5);
/// Longer effects are cut off; music is for that.
const LONGEST_EFFECT: u32 = 30;
/// Decoded effects that are kept, in bytes.
const KEEP: usize = 8 << 20;
/// 100-nanosecond units. Short enough that a click sounds with the click.
const BUFFER: i64 = 200_000;

pub enum Order {
    Effect { root: PathBuf, asset: String, volume: f32, pitch: f32 },
    Music { root: PathBuf, cue: Cue },
    Levels { master: f32, effects: f32, music: f32 },
    /// The theme changed: decoded sounds are no longer needed.
    Forget,
}
enum Note { Do(Order), Clip { key: String, clip: Result<Arc<Clip>>, volume: f32, pitch: f32 }, Track { voice: u64, stream: Result<Box<dyn super::mixer::Stream>>, volume: f32, fade: f32, lead: f32, repeat: bool }, DeviceChanged }

/// Sent to the rules part about music it started.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MusicNews { Ending(u64), Ended(u64), Failed(u64) }

#[derive(Clone)]
struct Line { send: mpsc::Sender<Note>, wake: Arc<Event> }
impl Line { fn say(&self, note: Note) { if self.send.send(note).is_ok() { self.wake.set(); } } }

/// The thread ends when this is dropped.
pub struct Output { line: Option<Line> }
impl Output {
    pub fn new(poster: Poster) -> Self {
        let (send, notes) = mpsc::channel();
        let line = Line { send, wake: Event::new() };
        let back = Line { send: line.send.clone(), wake: line.wake.clone() };
        let _ = std::thread::Builder::new().name("sound".into()).stack_size(1 << 20).spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            Desk::new(poster, back).run(&notes);
            if com { CoUninitialize(); }
        });
        Self { line: Some(line) }
    }
    pub fn send(&self, order: Order) { if let Some(l) = &self.line { l.say(Note::Do(order)); } }
}
/// An empty message queue whose sender is gone would never tell the thread,
/// because the thread itself holds one. This word does.
impl Drop for Output { fn drop(&mut self) { if let Some(l) = self.line.take() { l.say(Note::Do(Order::Levels { master: f32::NAN, effects: 0.0, music: 0.0 })); } } }

struct Desk {
    poster: Poster,
    line: Line,
    mixer: Mixer,
    device: Option<Device>,
    /// No device: do not try again before Windows reports a new one.
    missing: bool,
    busy_at: Instant,
    clips: HashMap<String, (Arc<Clip>, Instant)>,
    loading: HashMap<String, u32>,
    /// Tracks that are being opened and were not called off.
    coming: HashSet<u64>,
    held: HashSet<u64>,
    scratch: Vec<Frame>,
}

impl Desk {
    fn new(poster: Poster, line: Line) -> Self {
        Self { poster, line, mixer: Mixer::default(), device: None, missing: false, busy_at: Instant::now(), clips: HashMap::new(), loading: HashMap::new(), coming: HashSet::new(), held: HashSet::new(), scratch: vec![] }
    }

    fn run(mut self, notes: &mpsc::Receiver<Note>) {
        let _follow = Follower::new(self.line.clone()).inspect_err(|e| crate::log!("sound: {}", e.message())).ok();
        loop {
            while let Ok(note) = notes.try_recv() { if !self.take(note) { return; } }
            if self.mixer.busy() {
                self.busy_at = Instant::now();
                if self.device.is_none() && !self.missing {
                    match Device::open() {
                        Ok(d) => self.device = Some(d),
                        Err(e) => { crate::log!("sound: no device to play on: {e:#}"); self.missing = true; }
                    }
                }
                if self.missing { self.mixer.drop_effects(); }
            } else if self.device.is_some() && self.busy_at.elapsed() > LINGER { self.device = None; }
            let Some(device) = &mut self.device else {
                unsafe { WaitForSingleObject(self.line.wake.0, INFINITE); }
                continue;
            };
            let mut heard = vec![];
            if let Err(e) = device.fill(&mut self.mixer, &mut self.scratch, &mut heard) {
                // Unplugged, or taken over by another program. Start over.
                crate::log!("sound: {e:#}");
                self.device = None;
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            for h in heard { self.poster.to("rules", match h { Heard::Ending(v) => MusicNews::Ending(v), Heard::Ended(v) => MusicNews::Ended(v) }); }
            device.wait(&self.line.wake);
        }
    }

    /// False: the end.
    fn take(&mut self, note: Note) -> bool {
        match note {
            Note::Do(Order::Levels { master, effects, music }) => { if master.is_nan() { return false; } self.mixer.levels(master, effects, music); }
            Note::Do(Order::Forget) => self.clips.clear(),
            Note::Do(Order::Effect { root, asset, volume, pitch }) => {
                let key = format!("{}|{asset}", root.display());
                if let Some((clip, used)) = self.clips.get_mut(&key) { *used = Instant::now(); let clip = clip.clone(); self.mixer.effect(clip, volume, pitch); }
                else if self.loading.values().sum::<u32>() < 16 {
                    // Opened elsewhere, so music never stumbles over it.
                    *self.loading.entry(key.clone()).or_default() += 1;
                    let line = self.line.clone();
                    load(move || { let clip = resolve_asset(&root, &asset).map_err(Into::into).and_then(|a| decode::clip(&a, LONGEST_EFFECT)).map(Arc::new); line.say(Note::Clip { key, clip, volume, pitch }); });
                }
            }
            Note::Clip { key, clip, volume, pitch } => {
                if let Some(n) = self.loading.get_mut(&key) { *n -= 1; if *n == 0 { self.loading.remove(&key); } }
                match clip {
                    Ok(clip) => {
                        // Two requests may have loaded it twice; one is enough.
                        let clip = self.clips.entry(key).or_insert((clip, Instant::now())).0.clone();
                        self.mixer.effect(clip, volume, pitch);
                        self.tidy();
                    }
                    Err(e) => crate::log!("sound {}: {e:#}", key.rsplit('|').next().unwrap_or("")),
                }
            }
            Note::Do(Order::Music { root, cue }) => match cue {
                Cue::Start { voice, asset, volume, fade, lead, repeat } => {
                    self.coming.insert(voice);
                    let line = self.line.clone();
                    load(move || { let stream = resolve_asset(&root, &asset).map_err(Into::into).and_then(|a: Asset| decode::open(&a)); if let Err(e) = &stream { crate::log!("music {asset}: {e:#}"); } line.say(Note::Track { voice, stream, volume, fade, lead, repeat }); });
                }
                Cue::Stop { voice, fade } => { self.coming.remove(&voice); self.mixer.stop(voice, fade); }
                Cue::Hold { voice } => { if self.coming.contains(&voice) { self.held.insert(voice); } self.mixer.hold(voice, 0.8); }
                Cue::Release { voice } => { self.held.remove(&voice); self.mixer.release(voice, 1.5); }
            },
            Note::Track { voice, stream, volume, fade, lead, repeat } => {
                let held = self.held.remove(&voice);
                if !self.coming.remove(&voice) { return true; }
                match stream {
                    Ok(s) => { self.mixer.start(voice, s, volume, fade, lead, repeat); if held { self.mixer.hold(voice, 0.0); } }
                    Err(_) => self.poster.to("rules", MusicNews::Failed(voice)),
                }
            }
            Note::DeviceChanged => { self.device = None; self.missing = false; }
        }
        true
    }

    fn tidy(&mut self) {
        let size = |c: &Clip| c.frames.len() * 4;
        let mut total: usize = self.clips.values().map(|(c, _)| size(c)).sum();
        while total > KEEP && self.clips.len() > 1 {
            let Some(oldest) = self.clips.iter().min_by_key(|(_, (_, used))| *used).map(|(k, _)| k.clone()) else { return };
            if let Some((c, _)) = self.clips.remove(&oldest) { total -= size(&c); }
        }
    }
}

fn load(work: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name("sound file".into()).stack_size(512 << 10).spawn(move || unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        work();
        if com { CoUninitialize(); }
    });
}

/// Hears about new default devices.
struct Follower { devices: IMMDeviceEnumerator, listener: IMMNotificationClient }
impl Follower {
    fn new(line: Line) -> windows::core::Result<Self> {
        unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let listener: IMMNotificationClient = Listener(Box::new(move || line.say(Note::DeviceChanged))).into();
            devices.RegisterEndpointNotificationCallback(&listener)?;
            Ok(Self { devices, listener })
        }
    }
}
impl Drop for Follower { fn drop(&mut self) { unsafe { let _ = self.devices.UnregisterEndpointNotificationCallback(&self.listener); } } }

/// Calls back when the device that plays sound changes.
#[implement(IMMNotificationClient)]
pub struct Listener(pub Box<dyn Fn() + Send + Sync>);
#[allow(non_snake_case)]
impl IMMNotificationClient_Impl for Listener_Impl {
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> windows::core::Result<()> { if flow == eRender && role == eMultimedia { (self.0)(); } Ok(()) }
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> { Ok(()) }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> { Ok(()) }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> { Ok(()) }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> { Ok(()) }
}

enum Device {
    Speakers { client: IAudioClient, render: IAudioRenderClient, ready: Arc<Event>, size: u32 },
    /// For machines without sound: the mix goes to a file, in real time.
    File { file: std::fs::File, began: Instant, written: u64 },
}

impl Device {
    fn open() -> Result<Self> {
        if let Some(path) = std::env::var_os("WINTHEMR_SOUND_FILE") {
            let file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
            return Ok(Self::File { file, began: Instant::now(), written: 0 });
        }
        unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let client: IAudioClient = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)?;
            // Stereo floats at our own rate; Windows converts for the device.
            let block = 8u16;
            let format = WAVEFORMATEXTENSIBLE {
                Format: WAVEFORMATEX { wFormatTag: WAVE_FORMAT_EXTENSIBLE as u16, nChannels: 2, nSamplesPerSec: RATE, nAvgBytesPerSec: RATE * u32::from(block), nBlockAlign: block, wBitsPerSample: 32, cbSize: 22 },
                Samples: WAVEFORMATEXTENSIBLE_0 { wValidBitsPerSample: 32 }, dwChannelMask: 3,
                SubFormat: windows::Win32::Media::Multimedia::KSDATAFORMAT_SUBTYPE_IEEE_FLOAT,
            };
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, BUFFER, 0, (&raw const format).cast(), None)?;
            if let Ok(session) = client.GetService::<IAudioSessionControl>() { let _ = session.SetDisplayName(w!("WinThemr"), std::ptr::null()); }
            let ready = Event::new();
            client.SetEventHandle(ready.0)?;
            let size = client.GetBufferSize()?;
            let render = client.GetService()?;
            client.Start()?;
            Ok(Self::Speakers { client, render, ready, size })
        }
    }

    fn fill(&mut self, mixer: &mut Mixer, scratch: &mut Vec<Frame>, heard: &mut Vec<Heard>) -> Result<()> {
        match self {
            Self::Speakers { client, render, size, .. } => unsafe {
                let free = *size - client.GetCurrentPadding()?;
                if free > 0 {
                    let data = render.GetBuffer(free)?.cast::<Frame>();
                    mixer.render(std::slice::from_raw_parts_mut(data, free as usize), heard);
                    render.ReleaseBuffer(free, 0)?;
                }
            },
            Self::File { file, began, written } => {
                let due = (began.elapsed().as_secs_f64() * f64::from(RATE)) as u64;
                scratch.resize(due.saturating_sub(*written).min(u64::from(RATE)) as usize, [0.0; 2]);
                mixer.render(scratch, heard);
                *written = due;
                let bytes: Vec<u8> = scratch.iter().flatten().flat_map(|s| ((s * 32_767.0) as i16).to_le_bytes()).collect();
                file.write_all(&bytes)?;
            }
        }
        Ok(())
    }

    fn wait(&self, wake: &Event) {
        match self {
            // The limit is for devices that vanish without a word.
            Self::Speakers { ready, .. } => unsafe { let _ = WaitForMultipleObjects(&[ready.0, wake.0], false, 500) == WAIT_OBJECT_0; },
            Self::File { .. } => unsafe { let _ = WaitForSingleObject(wake.0, 10); },
        }
    }
}
impl Drop for Device { fn drop(&mut self) { if let Self::Speakers { client, .. } = self { unsafe { let _ = client.Stop(); } } } }
