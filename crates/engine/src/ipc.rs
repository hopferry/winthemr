//! The studio talks to the engine here: one JSON object per line over a named
//! pipe that only this Windows user can open.
use crate::render::Poster;
use anyhow::{bail, Context, Result};
use std::{sync::{mpsc, Arc, Mutex}, time::Duration};
use windows::{
    core::{Free, HSTRING, PWSTR},
    Win32::{
        Foundation::*,
        Security::{Authorization::*, *},
        Storage::FileSystem::*,
        System::{IO::*, Pipes::*, Threading::*},
    },
};
use winthemr_theme::ipc::{Event, Request, Response};

/// A request and where its answer goes.
pub struct Call { pub request: Request, pub answer: Answerer }
pub struct Answerer(mpsc::Sender<Response>);
impl Answerer { pub fn send(self, response: Response) { let _ = self.0.send(response); } }

type Listeners = Arc<Mutex<Vec<Arc<Pipe>>>>;
pub struct Server { listeners: Listeners }

/// Larger lines are an error, not a reason to use all memory.
const MAX_LINE: usize = 32 << 20;

impl Server {
    pub fn start(poster: Poster) -> Result<Self> {
        let listeners = Listeners::default();
        let (name, sid) = (HSTRING::from(pipe_name()?), user_sid()?);
        // The first instance must be new, so no other program can sit on the name.
        let first = Pipe::create(&name, &sid, true)?;
        let shared = listeners.clone();
        std::thread::Builder::new().name("ipc".into()).stack_size(128 << 10).spawn(move || {
            let mut next = Some(first);
            loop {
                let pipe = match next.take() { Some(p) => p, None => match Pipe::create(&name, &sid, false) { Ok(p) => p, Err(e) => { crate::log!("ipc: {e:#}"); std::thread::sleep(Duration::from_secs(2)); continue; } } };
                if pipe.wait_for_client().is_err() { continue; }
                let (pipe, poster, listeners) = (Arc::new(pipe), poster.clone(), shared.clone());
                let _ = std::thread::Builder::new().name("ipc client".into()).stack_size(512 << 10).spawn(move || {
                    listeners.lock().unwrap().push(pipe.clone());
                    serve(&pipe, &poster);
                    listeners.lock().unwrap().retain(|p| !Arc::ptr_eq(p, &pipe));
                });
            }
        })?;
        Ok(Self { listeners })
    }

    /// Tells every connected studio.
    pub fn notify(&self, event: &Event) {
        let Ok(line) = serde_json::to_string(event) else { return };
        let pipes: Vec<_> = self.listeners.lock().unwrap().clone();
        if pipes.is_empty() { return; }
        // A studio that stopped reading must not hold up the desktop.
        let _ = std::thread::Builder::new().stack_size(64 << 10).spawn(move || for p in pipes { let _ = p.write_line(&line); });
    }
}

fn serve(pipe: &Pipe, poster: &Poster) {
    let mut buffer = Vec::new();
    // What a studio tries out: a preview, and moving widgets on top of it.
    let mut unfinished: [Option<Request>; 2] = [None, None];
    while let Ok(Some(line)) = pipe.read_line(&mut buffer) {
        let response = match serde_json::from_str::<Request>(&line) {
            Err(e) => Response::Error { message: format!("I do not understand that: {e}") },
            Ok(request) => {
                match &request {
                    Request::Preview { while_connected, .. } => unfinished[0] = while_connected.then_some(Request::CancelPreview),
                    Request::Apply { .. } | Request::CancelPreview | Request::RestoreWindows => unfinished[0] = None,
                    Request::EditMode { on } => unfinished[1] = (*on && unfinished[0].is_some()).then_some(Request::EditMode { on: false }),
                    _ => {}
                }
                let (send, receive) = mpsc::channel();
                poster.to_controller(Call { request, answer: Answerer(send) });
                receive.recv_timeout(Duration::from_secs(90)).unwrap_or(Response::Error { message: "The engine did not answer in time".into() })
            }
        };
        let Ok(text) = serde_json::to_string(&response) else { break };
        if pipe.write_line(&text).is_err() { break; }
    }
    // Whoever was trying something out is gone.
    for request in unfinished.into_iter().flatten() { poster.to_controller(Call { request, answer: Answerer(mpsc::channel().0) }); }
}

/// Sends one request to a running engine and waits for the answer.
pub fn ask(request: &Request) -> Result<Response> {
    let name = HSTRING::from(pipe_name()?);
    let handle = unsafe {
        let _ = WaitNamedPipeW(&name, 2000);
        CreateFileW(&name, (GENERIC_READ | GENERIC_WRITE).0, FILE_SHARE_NONE, None, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, None).context("The engine is not running")?
    };
    let pipe = Pipe { handle, writing: Mutex::new(()) };
    pipe.write_line(&serde_json::to_string(request)?)?;
    let mut buffer = Vec::new();
    // Events for the studio may come first.
    while let Some(line) = pipe.read_line(&mut buffer)? { if let Ok(r) = serde_json::from_str::<Response>(&line) { return Ok(r); } }
    bail!("The engine closed the connection")
}

pub fn pipe_name() -> Result<String> { Ok(format!(r"\\.\pipe\winthemr-{}", user_sid()?)) }

pub fn user_sid() -> Result<String> {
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
        let sid = text.to_string()?;
        HLOCAL(text.0.cast()).free();
        Ok(sid)
    }
}

/// One end of a pipe. Overlapped, because a normal handle cannot be read and
/// written at the same time.
struct Pipe { handle: HANDLE, writing: Mutex<()> }
unsafe impl Send for Pipe {}
unsafe impl Sync for Pipe {}
impl Drop for Pipe { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.handle); } } }

impl Pipe {
    fn create(name: &HSTRING, sid: &str, first: bool) -> Result<Self> {
        unsafe {
            let mut descriptor = PSECURITY_DESCRIPTOR::default();
            // Full access for this user, nobody else.
            ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(format!("D:P(A;;GA;;;{sid})")), SDDL_REVISION_1, &mut descriptor, None)?;
            let security = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: descriptor.0, bInheritHandle: false.into() };
            let mut open = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
            if first { open |= FILE_FLAG_FIRST_PIPE_INSTANCE; }
            let handle = CreateNamedPipeW(name, open, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES, 16 << 10, 16 << 10, 0, Some(&security));
            let error = windows::core::Error::from_thread();
            HLOCAL(descriptor.0).free();
            if handle.is_invalid() { return Err(error.into()); }
            Ok(Self { handle, writing: Mutex::new(()) })
        }
    }

    /// Runs one overlapped call to its end and returns the bytes moved.
    fn finish(&self, begin: impl FnOnce(*mut OVERLAPPED) -> windows::core::Result<()>) -> windows::core::Result<u32> {
        unsafe {
            let event = CreateEventW(None, true, false, None)?;
            let mut o = OVERLAPPED { hEvent: event, ..Default::default() };
            let mut moved = 0;
            let result = match begin(&mut o) {
                Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => Ok(()),
                Err(e) if e.code() != ERROR_IO_PENDING.to_hresult() => Err(e),
                _ => GetOverlappedResult(self.handle, &o, &mut moved, true),
            };
            let _ = CloseHandle(event);
            result.map(|()| moved)
        }
    }
    fn wait_for_client(&self) -> windows::core::Result<()> { self.finish(|o| unsafe { ConnectNamedPipe(self.handle, Some(o)) }).map(drop) }

    fn write_line(&self, line: &str) -> Result<()> {
        let _turn = self.writing.lock().unwrap();
        let bytes: Vec<u8> = line.bytes().chain([b'\n']).collect();
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            let n = self.finish(|o| unsafe { WriteFile(self.handle, Some(rest), None, Some(o)) })?;
            if n == 0 { bail!("closed"); }
            rest = &rest[n as usize..];
        }
        Ok(())
    }

    /// `None` when the other side hung up. `buffer` keeps what came after.
    fn read_line(&self, buffer: &mut Vec<u8>) -> Result<Option<String>> {
        let mut seen = 0;
        loop {
            if let Some(end) = buffer[seen..].iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = buffer.drain(..=seen + end).collect();
                return Ok(Some(String::from_utf8_lossy(&line).trim().to_string()));
            }
            seen = buffer.len();
            if seen > MAX_LINE { bail!("the message is too long"); }
            let mut chunk = [0u8; 16 << 10];
            match self.finish(|o| unsafe { ReadFile(self.handle, Some(&mut chunk), None, Some(o)) }) {
                Ok(0) => return Ok(None),
                Ok(n) => buffer.extend_from_slice(&chunk[..n as usize]),
                Err(e) if [ERROR_BROKEN_PIPE, ERROR_PIPE_NOT_CONNECTED].iter().any(|c| c.to_hresult() == e.code()) => return Ok(None),
                Err(e) => return Err(e.into()),
            }
        }
    }
}
