//! Whether other programs are making sound. Windows says when one starts or
//! stops; only while one is open do we look once a second at how loud it is,
//! because many programs keep a silent stream open.
use super::output::Listener;
use crate::{render::Poster, sources::worker::{Event, Signals, Worker}};
use std::{sync::Arc, time::Duration};
use windows::{
    core::{implement, Interface, Ref, BOOL, GUID, PCWSTR},
    Win32::{Media::Audio::{Endpoints::IAudioMeterInformation, *}, System::{Com::{CoCreateInstance, CLSCTX_ALL}, Threading::GetCurrentProcessId}},
};

/// Sent to the rules part.
pub struct OthersPlay(pub bool);

/// Watches for as long as it exists.
pub struct Others(#[allow(dead_code)] Worker);
impl Others { pub fn watch(poster: Poster) -> Self { Self(Worker::spawn("other sound", move |s| watch(&s, &poster))) } }

/// A beep is not music: sound has to last, and so has silence.
const STARTS: u32 = 2;
const STOPS: u32 = 4;
const QUIET: f32 = 0.0005;

fn watch(signals: &Signals, poster: &Poster) {
    let mut playing = false;
    loop {
        let result = listen(signals, poster, &mut playing);
        if std::mem::take(&mut playing) { poster.to("rules", OthersPlay(false)); }
        match result {
            Ok(true) => {}
            Ok(false) => return,
            // No sound device. One that is plugged in wakes us.
            Err(_) => if !signals.wait(Some(Duration::from_secs(60))) { return; },
        }
    }
}

/// True: the default device changed, start over. False: the end.
fn listen(signals: &Signals, poster: &Poster, playing: &mut bool) -> windows::core::Result<bool> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let moved = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (flag, wake) = (moved.clone(), signals.wake.clone());
        let follower: IMMNotificationClient = Listener(Box::new(move || { flag.store(true, std::sync::atomic::Ordering::Relaxed); wake.set(); })).into();
        devices.RegisterEndpointNotificationCallback(&follower)?;
        let result = (|| {
            let manager: IAudioSessionManager2 = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)?;
            let news: IAudioSessionNotification = NewSession(signals.wake.clone()).into();
            manager.RegisterSessionNotification(&news)?;
            let result = sessions(signals, poster, &manager, playing, &moved);
            let _ = manager.UnregisterSessionNotification(&news);
            result
        })();
        let _ = devices.UnregisterEndpointNotificationCallback(&follower);
        result
    }
}

unsafe fn sessions(signals: &Signals, poster: &Poster, manager: &IAudioSessionManager2, playing: &mut bool, moved: &std::sync::atomic::AtomicBool) -> windows::core::Result<bool> {
    let events: IAudioSessionEvents = Change(signals.wake.clone()).into();
    let mut known: Vec<(IAudioSessionControl2, IAudioMeterInformation)> = vec![];
    let forget = |known: &mut Vec<(IAudioSessionControl2, IAudioMeterInformation)>| for (s, _) in known.drain(..) { let _ = s.UnregisterAudioSessionNotification(&events); };
    let (mut loud, mut quiet) = (0, 0);
    let mut fresh = true;
    loop {
        if std::mem::take(&mut fresh) {
            forget(&mut known);
            let list = manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                let Ok(session) = list.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                // Windows' own beeps and our own sounds are not "others".
                if session.IsSystemSoundsSession().0 == 0 || session.GetProcessId().unwrap_or(0) == GetCurrentProcessId() { continue; }
                if session.GetState()? == AudioSessionStateExpired { continue; }
                let Ok(meter) = session.cast::<IAudioMeterInformation>() else { continue };
                if session.RegisterAudioSessionNotification(&events).is_ok() { known.push((session, meter)); }
            }
        }
        let open: Vec<_> = known.iter().filter(|(s, _)| s.GetState().is_ok_and(|s| s == AudioSessionStateActive)).collect();
        if open.iter().any(|(_, m)| m.GetPeakValue().is_ok_and(|p| p > QUIET)) { loud += 1; quiet = 0; } else { quiet += 1; loud = 0; }
        let now = if *playing { quiet < STOPS && !open.is_empty() } else { loud >= STARTS };
        if now != *playing { *playing = now; poster.to("rules", OthersPlay(now)); }
        let limit = (!open.is_empty()).then_some(Duration::from_secs(1));
        let began = std::time::Instant::now();
        let go_on = signals.wait(limit);
        if !go_on || moved.load(std::sync::atomic::Ordering::Relaxed) { forget(&mut known); return Ok(go_on); }
        // Woken before the second was over: a program came or went.
        if limit.is_none_or(|l| began.elapsed() < l) {
            fresh = true;
            // It reports before it can be listed, and often several times.
            if !signals.wait(Some(Duration::from_millis(150))) { forget(&mut known); return Ok(false); }
        }
    }
}

#[implement(IAudioSessionNotification)]
struct NewSession(Arc<Event>);
#[allow(non_snake_case)]
impl IAudioSessionNotification_Impl for NewSession_Impl { fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> windows::core::Result<()> { self.0.set(); Ok(()) } }

#[implement(IAudioSessionEvents)]
struct Change(Arc<Event>);
#[allow(non_snake_case)]
impl IAudioSessionEvents_Impl for Change_Impl {
    fn OnStateChanged(&self, _: AudioSessionState) -> windows::core::Result<()> { self.0.set(); Ok(()) }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> windows::core::Result<()> { self.0.set(); Ok(()) }
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> windows::core::Result<()> { Ok(()) }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> windows::core::Result<()> { Ok(()) }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> windows::core::Result<()> { Ok(()) }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> windows::core::Result<()> { Ok(()) }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> windows::core::Result<()> { Ok(()) }
}
