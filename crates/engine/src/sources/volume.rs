//! Speaker volume. Windows calls back when it changes.
use super::Board;
use windows::{core::implement, Win32::{Media::Audio::{eMultimedia, eRender, Endpoints::*, IMMDeviceEnumerator, MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA}, System::Com::{CoCreateInstance, CLSCTX_ALL}}};
use winthemr_theme::binding::Value;

pub struct Volume { endpoint: IAudioEndpointVolume, listener: IAudioEndpointVolumeCallback }

#[implement(IAudioEndpointVolumeCallback)]
struct Listener(Board);
impl IAudioEndpointVolumeCallback_Impl for Listener_Impl {
    fn OnNotify(&self, data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        if let Some(d) = unsafe { data.as_ref() } { show(&self.0, d.fMasterVolume, d.bMuted.as_bool()); self.0.changed(); }
        Ok(())
    }
}

fn show(board: &Board, level: f32, muted: bool) {
    board.set("volume", Some(Value::Number(f64::from((level * 100.0).round()))));
    board.set("muted", Some(Value::Bool(muted)));
}

impl Volume {
    pub fn watch(board: &Board) -> windows::core::Result<Self> {
        unsafe {
            let endpoint = endpoint()?;
            show(board, endpoint.GetMasterVolumeLevelScalar()?, endpoint.GetMute()?.as_bool());
            let listener: IAudioEndpointVolumeCallback = Listener(board.clone()).into();
            endpoint.RegisterControlChangeNotify(&listener)?;
            Ok(Self { endpoint, listener })
        }
    }
}
impl Drop for Volume { fn drop(&mut self) { unsafe { let _ = self.endpoint.UnregisterControlChangeNotify(&self.listener); } } }

fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)
    }
}
