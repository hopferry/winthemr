//! The line to the engine: JSON lines over the user's own named pipe. The
//! engine sends its own news over the same line.
use crate::{words, Result};
use std::{path::PathBuf, process::Stdio, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc}, time::{Duration, Instant}};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, ReadHalf, WriteHalf},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    sync::{mpsc, Mutex},
    time::{sleep, timeout},
};
use windows::{core::{Free, PWSTR}, Win32::{Foundation::*, Security::{Authorization::ConvertSidToStringSidW, *}, System::Threading::{GetCurrentProcess, OpenProcessToken}}};
use winthemr_theme::ipc::{Event, Request, Response};

const DETACHED_PROCESS: u32 = 0x8;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_LINE: u64 = 32 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State { Off, Starting, On, Missing }

type News = Arc<dyn Fn(Event) + Send + Sync>;

pub struct Engine {
    exe: PathBuf,
    pipe: String,
    news: News,
    line: Mutex<Option<Line>>,
    starting: AtomicBool,
    /// Counts previews, so that only the newest waiting one is sent.
    newest: AtomicU64,
}
struct Line { send: WriteHalf<NamedPipeClient>, answers: mpsc::Receiver<Response> }

impl Engine {
    pub fn new(exe: PathBuf, news: impl Fn(Event) + Send + Sync + 'static) -> Result<Self> { Ok(Self::at(exe, format!(r"\\.\pipe\winthemr-{}", user_sid().map_err(words)?), news)) }
    fn at(exe: PathBuf, pipe: String, news: impl Fn(Event) + Send + Sync + 'static) -> Self {
        Self { exe, pipe, news: Arc::new(news), line: Mutex::new(None), starting: AtomicBool::new(false), newest: AtomicU64::new(0) }
    }

    pub async fn state(&self) -> State {
        if self.starting.load(Ordering::SeqCst) { return State::Starting; }
        // Busy answering someone means it is there.
        let Ok(mut line) = self.line.try_lock() else { return State::On };
        if self.connected(&mut line).await { State::On } else if self.exe.is_file() { State::Off } else { State::Missing }
    }

    async fn connected(&self, line: &mut Option<Line>) -> bool {
        if line.as_ref().is_some_and(|l| l.answers.is_closed()) { *line = None; }
        if line.is_none() {
            if let Ok(pipe) = ClientOptions::new().open(&self.pipe) {
                let (read, send) = tokio::io::split(pipe);
                let (tell, answers) = mpsc::channel(4);
                tokio::spawn(listen(read, tell, self.news.clone()));
                *line = Some(Line { send, answers });
            }
        }
        line.is_some()
    }

    async fn start(&self, line: &mut Option<Line>) -> Result<()> {
        if !self.exe.is_file() { return Err("The WinThemr engine is missing. Run Setup again to repair it.".into()); }
        self.starting.store(true, Ordering::SeqCst);
        let begin = Instant::now();
        let spawned = tokio::process::Command::new(&self.exe).arg("run").creation_flags(DETACHED_PROCESS).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        let result = match spawned {
            Err(e) => Err(format!("The engine could not start. {e}")),
            Ok(_) => loop {
                if self.connected(line).await { break Ok(()); }
                if begin.elapsed() > Duration::from_secs(15) { break Err("The engine did not start in time.".to_string()); }
                sleep(Duration::from_millis(60)).await;
            },
        };
        self.starting.store(false, Ordering::SeqCst);
        result
    }

    /// Sends one request, starting the engine first when `start` is set.
    pub async fn ask(&self, request: &Request, start: bool) -> Result<Response> {
        let mut line = self.line.lock().await;
        self.ask_on(&mut line, request, start).await
    }
    async fn ask_on(&self, line: &mut Option<Line>, request: &Request, start: bool) -> Result<Response> {
        if !self.connected(line).await {
            if !start { return Err("The engine is not running.".into()); }
            self.start(line).await?;
        }
        let open = line.as_mut().ok_or("The engine is not running.")?;
        let mut text = serde_json::to_vec(request).map_err(words)?;
        text.push(b'\n');
        let talk = async { open.send.write_all(&text).await.ok()?; open.answers.recv().await };
        match timeout(Duration::from_secs(95), talk).await {
            Ok(Some(Response::Error { message })) => Err(message),
            Ok(Some(answer)) => Ok(answer),
            // A late answer would be taken for the next one, so hang up.
            late => { *line = None; Err(if late.is_err() { "The engine did not answer in time." } else { "The engine stopped." }.into()) }
        }
    }

    /// Shows a theme. While one is being sent, only the newest of those that
    /// arrive meanwhile is worth sending.
    pub async fn preview(&self, request: &Request) -> Result<()> {
        let mine = self.newest.fetch_add(1, Ordering::SeqCst) + 1;
        let mut line = self.line.lock().await;
        if self.newest.load(Ordering::SeqCst) != mine { return Ok(()); }
        self.ask_on(&mut line, request, true).await.map(drop)
    }
    /// Drops previews that are still waiting, then goes back.
    pub async fn cancel_preview(&self) -> Result<()> {
        self.newest.fetch_add(1, Ordering::SeqCst);
        if self.ask(&Request::Ping, false).await.is_err() { return Ok(()); }
        self.ask(&Request::CancelPreview, false).await.map(drop)
    }

    /// Undoes everything, with the engine or, if it is not running, by a
    /// one-off run of it.
    pub async fn restore(&self) -> Result<Vec<String>> {
        {
            let mut line = self.line.lock().await;
            if self.connected(&mut line).await { return Ok(warnings(self.ask_on(&mut line, &Request::RestoreWindows, false).await?)); }
        }
        if !self.exe.is_file() { return Err("The WinThemr engine is missing. Run Setup again to repair it.".into()); }
        let run = tokio::process::Command::new(&self.exe).arg("restore").creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null()).output();
        let done = timeout(Duration::from_secs(90), run).await.map_err(|_| "It took too long.")?.map_err(words)?;
        if !done.status.success() { return Err("The engine could not do it. Its log has the reason.".into()); }
        Ok(String::from_utf8_lossy(&done.stdout).lines().map(str::to_owned).filter(|l| !l.is_empty()).collect())
    }
}

/// The engine lists the apps on this PC as JSON; it needs no running engine.
pub async fn installed_apps(exe: &std::path::Path) -> Result<serde_json::Value> {
    if !exe.is_file() { return Err("The WinThemr engine is missing. Run Setup again to repair it.".into()); }
    let run = tokio::process::Command::new(exe).arg("apps").creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true).output();
    let out = timeout(Duration::from_secs(60), run).await.map_err(|_| "Looking for your apps took too long.")?.map_err(words)?;
    if !out.status.success() { return Err("Your apps could not be listed.".into()); }
    serde_json::from_slice(&out.stdout).map_err(words)
}

/// Starts Start, search and the taskbar afresh. A program of its own does it,
/// so it also helps when the engine is stuck.
pub async fn repair(exe: &std::path::Path) -> Result<()> {
    if !exe.is_file() { return Err("The WinThemr engine is missing. Run Setup again to repair it.".into()); }
    let run = tokio::process::Command::new(exe).arg("repair").creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let done = timeout(Duration::from_secs(60), run).await.map_err(|_| "It took too long.")?.map_err(words)?;
    if done.success() { Ok(()) } else { Err("The taskbar did not come back. Press Ctrl+Shift+Esc, choose Run new task and type explorer.".into()) }
}

pub fn warnings(answer: Response) -> Vec<String> { if let Response::Applied { warnings } = answer { warnings } else { vec![] } }

async fn listen(read: ReadHalf<NamedPipeClient>, tell: mpsc::Sender<Response>, news: News) {
    let mut read = BufReader::new(read);
    loop {
        let mut line = Vec::new();
        match (&mut read).take(MAX_LINE).read_until(b'\n', &mut line).await { Ok(n) if n > 0 && line.ends_with(b"\n") => {} _ => return }
        if let Ok(event) = serde_json::from_slice::<Event>(&line) { news(event); }
        else if let Ok(answer) = serde_json::from_slice::<Response>(&line) { if tell.send(answer).await.is_err() { return; } }
    }
}

fn user_sid() -> windows::core::Result<String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let mut buffer = [0u64; 32];
        let mut size = 0;
        let read = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), size_of_val(&buffer) as u32, &mut size);
        let _ = CloseHandle(token);
        read?;
        let mut text = PWSTR::null();
        ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut text)?;
        let sid = text.to_string();
        HLOCAL(text.0.cast()).free();
        Ok(sid?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    async fn pretend(pipe: NamedPipeServer, slow: Duration) -> Vec<String> {
        pipe.connect().await.unwrap();
        let (read, mut write) = tokio::io::split(pipe);
        let (mut lines, mut seen) = (BufReader::new(read).lines(), vec![]);
        while let Ok(Some(line)) = lines.next_line().await {
            let cmd = serde_json::from_str::<serde_json::Value>(&line).unwrap()["cmd"].as_str().unwrap().to_owned();
            sleep(slow).await;
            let answer = match cmd.as_str() { "stats" => r#"{"kind":"stats","cpuPercent":1.5}"#, "editMode" => r#"{"kind":"error","message":"Not now"}"#, "quit" => break, _ => r#"{"kind":"ok"}"# };
            // News may arrive just before an answer.
            write.write_all(format!("{{\"event\":\"widgetSelected\",\"id\":\"{cmd}\"}}\n{answer}\n").as_bytes()).await.unwrap();
            seen.push(cmd);
        }
        seen
    }
    fn setup(name: &str) -> (Arc<Engine>, NamedPipeServer, Arc<std::sync::Mutex<Vec<String>>>) {
        let pipe = format!(r"\\.\pipe\winthemr-test-{name}-{}", std::process::id());
        let server = ServerOptions::new().first_pipe_instance(true).create(&pipe).unwrap();
        let heard = Arc::new(std::sync::Mutex::new(vec![]));
        let keep = heard.clone();
        let engine = Engine::at("no-such-engine.exe".into(), pipe, move |e| if let Event::WidgetSelected { id } = e { keep.lock().unwrap().push(id) });
        (Arc::new(engine), server, heard)
    }

    #[tokio::test]
    async fn answers_and_news_are_kept_apart() {
        let (engine, server, heard) = setup("talk");
        let other = tokio::spawn(pretend(server, Duration::ZERO));
        assert_eq!(engine.state().await, State::On);
        let Response::Stats(stats) = engine.ask(&Request::Stats, false).await.unwrap() else { panic!("not stats") };
        assert_eq!(stats.cpu_percent, 1.5);
        assert_eq!(engine.ask(&Request::EditMode { on: true }, false).await.unwrap_err(), "Not now");
        assert!(engine.ask(&Request::Quit, false).await.is_err());
        assert_eq!(other.await.unwrap(), ["stats", "editMode"]);
        assert_eq!(*heard.lock().unwrap(), ["stats", "editMode"]);
        assert_eq!(engine.state().await, State::Missing);
        assert!(engine.ask(&Request::Ping, true).await.unwrap_err().contains("missing"));
        assert!(engine.cancel_preview().await.is_ok(), "nothing to cancel is fine");
    }

    #[tokio::test]
    async fn only_the_newest_waiting_preview_is_sent() {
        let (engine, server, _) = setup("newest");
        let other = tokio::spawn(pretend(server, Duration::from_millis(120)));
        let request = Arc::new(Request::Preview { theme: Box::default(), root: String::new(), while_connected: true, night: None });
        let mut all = vec![];
        for _ in 0..8 { let (e, r) = (engine.clone(), request.clone()); all.push(tokio::spawn(async move { e.preview(&r).await })); sleep(Duration::from_millis(5)).await; }
        for one in all { one.await.unwrap().unwrap(); }
        let _ = engine.ask(&Request::Quit, false).await;
        assert_eq!(other.await.unwrap().len(), 2);
    }

    #[test]
    fn the_pipe_is_named_after_the_user() { assert!(user_sid().unwrap().starts_with("S-1-")); }
}
