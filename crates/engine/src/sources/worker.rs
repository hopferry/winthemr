//! A background thread that sleeps on an event and ends when it is dropped.
use std::{sync::Arc, thread::JoinHandle, time::Duration};
use windows::Win32::{Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0}, System::{Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED}, Threading::*}};

pub struct Event(pub HANDLE);
unsafe impl Send for Event {}
unsafe impl Sync for Event {}
impl Event {
    pub fn new() -> Arc<Self> { Arc::new(Self(unsafe { CreateEventW(None, false, false, None) }.unwrap_or_default())) }
    pub fn set(&self) { unsafe { let _ = SetEvent(self.0); } }
}
impl Drop for Event { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

/// What the thread's own code uses.
pub struct Signals { stop: Arc<Event>, pub wake: Arc<Event> }
impl Signals {
    /// Sleeps until `wake`, the time limit, or the end. False means: finish now.
    pub fn wait(&self, limit: Option<Duration>) -> bool {
        let ms = limit.map_or(INFINITE, |d| d.as_millis().min(0x7fff_ffff) as u32);
        unsafe { WaitForMultipleObjects(&[self.stop.0, self.wake.0], false, ms) != WAIT_OBJECT_0 }
    }
}

pub struct Worker { stop: Arc<Event>, pub wake: Arc<Event>, thread: Option<JoinHandle<()>> }
impl Worker {
    pub fn spawn(name: &str, run: impl FnOnce(Signals) + Send + 'static) -> Self {
        let (stop, wake) = (Event::new(), Event::new());
        let signals = Signals { stop: stop.clone(), wake: wake.clone() };
        // These threads do little; the default 2 MB stack would be a waste.
        let thread = std::thread::Builder::new().name(name.into()).stack_size(256 << 10).spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            run(signals);
            if com { CoUninitialize(); }
        }).ok();
        Self { stop, wake, thread }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.set();
        // Not joined: a thread inside a slow network call must not hold up the desktop.
        self.thread.take();
    }
}
