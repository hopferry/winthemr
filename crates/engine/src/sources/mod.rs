//! Live values for widgets. A source is read only while something shows it.
pub mod audio;
mod gpu;
pub mod http;
pub mod media;
pub mod meters;
pub mod place;
mod volume;
pub mod weather;
pub mod worker;

use crate::render::Poster;
use std::{collections::{BTreeSet, HashMap}, sync::{Arc, Mutex}, time::{Duration, Instant}};
use weather::Place;
use windows::Win32::System::{SystemInformation::GetLocalTime, Time::{GetDynamicTimeZoneInformation}};
use winthemr_theme::binding::{DateTime, Value};
use worker::Worker;

/// Sent to the widgets, or another part, when a worker thread has new values.
pub struct Changed;

/// The latest values, shared with the worker threads.
#[derive(Clone)]
pub struct Board { values: Arc<Mutex<HashMap<String, Value>>>, poster: Arc<Mutex<Poster>>, part: &'static str }
impl Board {
    pub fn set(&self, source: &str, value: Option<Value>) {
        let mut all = self.values.lock().unwrap();
        match value { Some(v) => { all.insert(source.into(), v); } None => { all.remove(source); } }
    }
    fn get(&self, source: &str) -> Option<Value> { self.values.lock().unwrap().get(source).cloned() }
    pub fn changed(&self) { self.poster.lock().unwrap().to(self.part, Changed); }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Group { Cpu, Ghz, Ram, DiskSpace, DiskSpeed, Net, Connection, Battery, Uptime }
impl Group {
    fn of(source: &str) -> Option<Self> {
        Some(match source {
            "cpu.percent" => Self::Cpu,
            "cpu.ghz" => Self::Ghz,
            "disk.read" | "disk.write" => Self::DiskSpeed,
            "net.down" | "net.up" => Self::Net,
            "net.name" | "net.online" => Self::Connection,
            "uptime" => Self::Uptime,
            s if s.starts_with("ram.") => Self::Ram,
            s if s.starts_with("disk.") => Self::DiskSpace,
            s if s.starts_with("battery.") => Self::Battery,
            _ => return None,
        })
    }
    fn every(self) -> Duration {
        Duration::from_millis(match self {
            Self::Cpu | Self::Net | Self::DiskSpeed | Self::Uptime => 1000,
            Self::Ghz | Self::Ram => 2000,
            Self::Connection => 15_000,
            Self::DiskSpace | Self::Battery => 30_000,
        })
    }
}

pub struct Sources {
    board: Board,
    due: HashMap<Group, Instant>,
    drives: BTreeSet<char>,
    meters: meters::Meters,
    gpu: Option<Worker>,
    media: Option<Worker>,
    weather: Option<(BTreeSet<String>, Worker)>,
    volume: Option<volume::Volume>,
    ear: Option<audio::Ear>,
}

impl Sources {
    pub fn new(poster: Poster) -> Self { Self::for_part(poster, "widgets") }
    /// Values for another part, which then gets the `Changed` messages.
    pub fn for_part(poster: Poster, part: &'static str) -> Self {
        Self { board: Board { values: Default::default(), poster: Arc::new(Mutex::new(poster)), part }, due: HashMap::new(), drives: BTreeSet::new(), meters: Default::default(),
            gpu: None, media: None, weather: None, volume: None, ear: None }
    }

    /// Starts and stops readings so they match what is on screen.
    pub fn set_demand(&mut self, sources: &BTreeSet<String>, places: Vec<Place>) {
        let wanted: BTreeSet<Group> = sources.iter().filter_map(|s| Group::of(s)).collect();
        self.due.retain(|g, _| wanted.contains(g));
        let now = Instant::now();
        for g in wanted { self.due.entry(g).or_insert(now); }
        self.drives = sources.iter().filter_map(|s| { let mut p = s.strip_prefix("disk.")?.split('.'); let d = p.next()?; p.next()?; (d.len() == 1).then(|| d.chars().next())? }).collect();
        let any = |prefix: &str| sources.iter().any(|s| s.starts_with(prefix));
        let board = &self.board;
        keep(&mut self.gpu, any("gpu."), || { let b = board.clone(); Worker::spawn("gpu", |s| gpu::watch(s, b)) });
        keep(&mut self.media, any("media."), || { let b = board.clone(); Worker::spawn("media", |s| media::watch(s, b)) });
        keep(&mut self.ear, any("audio."), audio::Ear::new);
        if !(any("volume") || any("muted")) { self.volume = None; }
        else if self.volume.is_none() { self.volume = volume::Volume::watch(board).inspect_err(|e| crate::log!("volume: {}", e.message())).ok(); }
        let names: BTreeSet<String> = places.iter().map(|p| p.key("")).collect();
        if places.is_empty() { self.weather = None; }
        else if self.weather.as_ref().map(|w| &w.0) != Some(&names) { let b = board.clone(); self.weather = Some((names, Worker::spawn("weather", |s| weather::watch(s, b, places)))); }
    }

    pub fn is_due(&self, now: Instant) -> bool { self.due.values().any(|at| *at <= now + Duration::from_millis(30)) }

    /// Reads everything that is due. Returns when to call again.
    pub fn poll(&mut self, now: Instant) -> Option<Instant> {
        let due: Vec<Group> = self.due.iter().filter(|(_, at)| **at <= now + Duration::from_millis(30)).map(|(g, _)| *g).collect();
        for group in due {
            self.read(group);
            self.due.insert(group, now + group.every());
        }
        self.due.values().min().copied()
    }

    /// Windows says power changed; do not wait for the next turn.
    pub fn power_changed(&mut self) { if let Some(at) = self.due.get_mut(&Group::Battery) { *at = Instant::now(); } }

    fn read(&mut self, group: Group) {
        let board = self.board.clone();
        let number = |name: &str, v: f64| board.set(name, Some(Value::Number(v)));
        match group {
            Group::Cpu => number("cpu.percent", self.meters.cpu()),
            Group::Ghz => board.set("cpu.ghz", meters::cpu_ghz().map(Value::Number)),
            Group::Ram => {
                let (total, free) = meters::memory();
                let used = total.saturating_sub(free);
                number("ram.total", total as f64); number("ram.free", free as f64); number("ram.used", used as f64);
                number("ram.percent", used as f64 / total.max(1) as f64 * 100.0);
            }
            Group::DiskSpace => for drive in std::iter::once(None).chain(self.drives.iter().map(|d| Some(*d))) {
                let base = drive.map_or("disk".to_string(), |d| format!("disk.{d}"));
                let Some((total, free)) = meters::disk(drive) else { continue };
                let used = total.saturating_sub(free);
                number(&format!("{base}.total"), total as f64); number(&format!("{base}.free"), free as f64); number(&format!("{base}.used"), used as f64);
                number(&format!("{base}.percent"), used as f64 / total.max(1) as f64 * 100.0);
            },
            Group::DiskSpeed => { let (r, w) = self.meters.disk_speed(); number("disk.read", r); number("disk.write", w); }
            Group::Net => { let (d, u) = self.meters.network(); number("net.down", d); number("net.up", u); }
            Group::Connection => { let (online, name) = meters::connection(); board.set("net.online", Some(Value::Bool(online))); board.set("net.name", name.map(Value::Text)); }
            Group::Battery => {
                let b = meters::battery();
                board.set("battery.present", Some(Value::Bool(b.present)));
                board.set("battery.charging", Some(Value::Bool(b.charging)));
                board.set("battery.percent", b.present.then_some(Value::Number(b.percent)));
                board.set("battery.left", b.seconds_left.map(Value::Duration));
            }
            Group::Uptime => board.set("uptime", Some(Value::Duration(meters::uptime()))),
        }
    }

    pub fn get(&self, source: &str, place: Option<&Place>) -> Option<Value> {
        match source {
            "user" => Some(Value::Text(meters::user_name())),
            "pc" => Some(Value::Text(meters::pc_name())),
            "audio.level" => self.ear.as_ref().map(|e| Value::Number(f64::from(e.loudness() * 100.0))),
            "media.position" | "media.length" | "media.percent" => {
                let p = media::position();
                let at = p.at?;
                if p.length <= 0.0 { return None; }
                let seconds = (p.seconds + at.elapsed().as_secs_f64() * p.rate).clamp(0.0, p.length);
                Some(match source { "media.position" => Value::Duration(seconds), "media.length" => Value::Duration(p.length), _ => Value::Number(seconds / p.length * 100.0) })
            }
            s if s.starts_with("weather.") => self.board.get(&place?.key(s)),
            s => self.board.get(s),
        }
    }
}

fn keep<T>(slot: &mut Option<T>, wanted: bool, make: impl FnOnce() -> T) { if !wanted { *slot = None; } else if slot.is_none() { *slot = Some(make()); } }

/// `TIME_ZONE_ID_DAYLIGHT`: summer time is in effect.
const DAYLIGHT: u32 = 2;

/// Local time with its offset from UTC.
pub fn local_now() -> DateTime {
    let t = unsafe { GetLocalTime() };
    let mut zone = Default::default();
    let kind = unsafe { GetDynamicTimeZoneInformation(&mut zone) };
    let bias = zone.Bias + if kind == DAYLIGHT { zone.DaylightBias } else { zone.StandardBias };
    DateTime { year: i32::from(t.wYear), month: u32::from(t.wMonth), day: u32::from(t.wDay), hour: u32::from(t.wHour), minute: u32::from(t.wMinute), second: u32::from(t.wSecond), offset: -bias }
}
