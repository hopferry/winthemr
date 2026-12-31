//! What is playing in any app, through Windows' media session.
use super::{worker::{Event, Signals}, Board};
use std::{hash::{DefaultHasher, Hash, Hasher}, path::PathBuf, sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc, Arc, Mutex, OnceLock}, time::Duration};
use windows::{
    Foundation::{TypedEventHandler, TimeSpan},
    Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status},
    Storage::Streams::{DataReader, IRandomAccessStreamReference},
};
use winthemr_theme::binding::Value;

/// Where the song was at a moment; the engine counts on from there.
#[derive(Clone, Copy, Default)]
pub struct Position { pub seconds: f64, pub length: f64, pub rate: f64, pub at: Option<std::time::Instant> }
static POSITION: Mutex<Position> = Mutex::new(Position { seconds: 0.0, length: 0.0, rate: 0.0, at: None });
pub fn position() -> Position { *POSITION.lock().unwrap() }

pub enum Order { PlayPause, Next, Previous }
type Desk = Mutex<Option<(mpsc::Sender<Order>, Arc<Event>)>>;
fn desk() -> &'static Desk { static DESK: OnceLock<Desk> = OnceLock::new(); DESK.get_or_init(Default::default) }

/// Whether any app offers its music to Windows right now.
static PLAYER: AtomicBool = AtomicBool::new(false);

/// Controls the app that is playing. False when there is none, or nobody
/// watches; the caller then presses the media key, which can wake a player.
pub fn order(order: Order) -> bool {
    if !PLAYER.load(Relaxed) { return false; }
    desk().lock().unwrap().as_ref().is_some_and(|(send, wake)| send.send(order).map(|()| wake.set()).is_ok())
}

pub fn watch(signals: Signals, board: Board) {
    let (send, orders) = mpsc::channel();
    *desk().lock().unwrap() = Some((send, signals.wake.clone()));
    if let Err(e) = run(&signals, &board, &orders) { crate::log!("media: {}", e.message()); }
    // Another watcher may have taken over the desk in the meantime.
    let mut desk = desk().lock().unwrap();
    if desk.as_ref().is_some_and(|(_, wake)| Arc::ptr_eq(wake, &signals.wake)) { *desk = None; PLAYER.store(false, Relaxed); }
}

fn run(signals: &Signals, board: &Board, orders: &mpsc::Receiver<Order>) -> windows::core::Result<()> {
    let manager = Manager::RequestAsync()?.join()?;
    let wake = signals.wake.clone();
    let token = manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| { wake.set(); Ok(()) }))?;
    let mut watched: Option<Watched> = None;
    let mut art = None;
    loop {
        let current = manager.GetCurrentSession().ok();
        PLAYER.store(current.is_some(), Relaxed);
        let id = current.as_ref().and_then(|s| s.SourceAppUserModelId().ok()).map(|s| s.to_string_lossy());
        if watched.as_ref().map(|w| &w.id) != id.as_ref() { watched = current.clone().zip(id.clone()).and_then(|(s, id)| Watched::new(s, id, signals.wake.clone()).ok()); }
        while let Ok(order) = orders.try_recv() {
            if let Some(s) = &current { let _ = match order { Order::PlayPause => s.TryTogglePlayPauseAsync(), Order::Next => s.TrySkipNextAsync(), Order::Previous => s.TrySkipPreviousAsync() }; }
        }
        match &current { Some(s) => read(s, id.as_deref().unwrap_or(""), board, &mut art), None => clear(board) }
        board.changed();
        // Apps report changes themselves; without a session there is nothing to ask.
        if !signals.wait(None) { break; }
        // Apps send several events per change; take them together.
        if !signals.wait(Some(Duration::from_millis(120))) { break; }
    }
    manager.RemoveCurrentSessionChanged(token)
}

struct Watched { id: String, session: Session, tokens: [i64; 3] }
impl Watched {
    fn new(session: Session, id: String, wake: Arc<Event>) -> windows::core::Result<Self> {
        let (a, b, c) = (wake.clone(), wake.clone(), wake);
        let tokens = [session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| { a.set(); Ok(()) }))?,
            session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| { b.set(); Ok(()) }))?,
            session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| { c.set(); Ok(()) }))?];
        Ok(Self { id, session, tokens })
    }
}
impl Drop for Watched {
    fn drop(&mut self) {
        let _ = self.session.RemoveMediaPropertiesChanged(self.tokens[0]);
        let _ = self.session.RemovePlaybackInfoChanged(self.tokens[1]);
        let _ = self.session.RemoveTimelinePropertiesChanged(self.tokens[2]);
    }
}

const KEYS: [&str; 7] = ["media.title", "media.artist", "media.album", "media.app", "media.art", "media.present", "media.playing"];
fn clear(board: &Board) {
    for key in KEYS { board.set(key, None); }
    *POSITION.lock().unwrap() = Position::default();
}

fn read(s: &Session, id: &str, board: &Board, art: &mut Option<(u64, Option<PathBuf>)>) {
    let text = |t: windows::core::Result<windows::core::HSTRING>| t.ok().map(|t| t.to_string_lossy()).filter(|t| !t.is_empty()).map(Value::Text);
    if let Ok(p) = s.TryGetMediaPropertiesAsync().and_then(|p| p.join()) {
        let mut hasher = DefaultHasher::new();
        (id, p.Title().unwrap_or_default().to_string_lossy(), p.Artist().unwrap_or_default().to_string_lossy(), p.AlbumTitle().unwrap_or_default().to_string_lossy()).hash(&mut hasher);
        let song = hasher.finish();
        // The picture often arrives after the title, so an empty one is tried again.
        if art.as_ref().is_none_or(|(s, file)| *s != song || file.is_none()) { *art = Some((song, p.Thumbnail().ok().and_then(|t| save_art(&t, song).ok()))); }
        board.set("media.title", text(p.Title()));
        board.set("media.artist", text(p.Artist()));
        board.set("media.album", text(p.AlbumTitle()));
        board.set("media.art", art.as_ref().and_then(|a| a.1.as_ref()).map(|p| Value::Text(p.to_string_lossy().into())));
    }
    // "Spotify.exe" and "Microsoft.ZuneMusic_8we...!App" both become a name.
    let app = id.split('!').next().unwrap_or(id).split('_').next().unwrap_or(id).trim_end_matches(".exe");
    board.set("media.app", Some(Value::Text(app.rsplit('.').next().unwrap_or(app).to_string())));
    let playing = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|s| s == Status::Playing);
    board.set("media.present", Some(Value::Bool(true)));
    board.set("media.playing", Some(Value::Bool(playing)));
    if let Ok(t) = s.GetTimelineProperties() {
        let seconds = |t: windows::core::Result<TimeSpan>| t.map_or(0.0, |t| t.duration as f64 / 1e7);
        let since = t.LastUpdatedTime().map_or(0.0, |u| (now_ticks() - u.universal_time) as f64 / 1e7);
        // Some apps never update this; a silly age means the value is unusable.
        let ahead = if playing && (0.0..86_400.0).contains(&since) { since } else { 0.0 };
        *POSITION.lock().unwrap() = Position { seconds: seconds(t.Position()) + ahead, length: seconds(t.EndTime()) - seconds(t.StartTime()),
            rate: if playing { 1.0 } else { 0.0 }, at: Some(std::time::Instant::now()) };
    }
}

fn now_ticks() -> i64 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
    i64::from(t.dwHighDateTime) << 32 | i64::from(t.dwLowDateTime)
}

pub fn covers() -> PathBuf { winthemr_system::data_dir().join("cache").join("covers") }

/// Keeps one cover at a time in the cache folder.
fn save_art(picture: &IRandomAccessStreamReference, song: u64) -> anyhow::Result<PathBuf> {
    let stream = picture.OpenReadAsync()?.join()?;
    let size = stream.Size()? as u32;
    anyhow::ensure!((1..16 << 20).contains(&size), "odd picture size");
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; size as usize];
    reader.ReadBytes(&mut bytes)?;
    let dir = covers();
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{song:016x}.img"));
    std::fs::write(&path, bytes)?;
    for old in std::fs::read_dir(&dir)?.flatten() { if old.path() != path { let _ = std::fs::remove_file(old.path()); } }
    Ok(path)
}
