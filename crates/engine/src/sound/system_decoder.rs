//! mp3, m4a, flac and whatever else Media Foundation can read.
use super::{decode::to_stereo, mixer::{Frame, Stream}};
use anyhow::{bail, Context, Result};
use windows::{
    core::{s, w, GUID, HRESULT, HSTRING, PCWSTR},
    Win32::{Media::MediaFoundation::*, System::{Com::StructuredStorage::{PropVariantToInt64, PROPVARIANT}, LibraryLoader::{GetProcAddress, LoadLibraryW}}},
};
use winthemr_theme::Asset;

const AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

type Start = unsafe extern "system" fn(u32, u32) -> HRESULT;
type NewType = unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT;
type NewReader = unsafe extern "system" fn(PCWSTR, *mut core::ffi::c_void, *mut Option<IMFSourceReader>) -> HRESULT;

struct System { reader: IMFSourceReader, rate: u32, channels: usize, length: Option<u64> }
// The reader is made for use from any thread, one at a time.
unsafe impl Send for System {}

pub fn open(asset: &Asset) -> Result<Box<dyn Stream>> {
    let Asset::File(path) = asset else { bail!("built-in sounds are ogg or wav") };
    const MISSING: &str = "Windows' media features are not installed";
    unsafe {
        // Looked up when needed: some editions of Windows do not have them.
        let (platform, readers) = (LoadLibraryW(w!("mfplat.dll")).context(MISSING)?, LoadLibraryW(w!("mfreadwrite.dll")).context(MISSING)?);
        let start: Start = std::mem::transmute(GetProcAddress(platform, s!("MFStartup")).context(MISSING)?);
        let new_type: NewType = std::mem::transmute(GetProcAddress(platform, s!("MFCreateMediaType")).context(MISSING)?);
        let new_reader: NewReader = std::mem::transmute(GetProcAddress(readers, s!("MFCreateSourceReaderFromURL")).context(MISSING)?);
        start(MF_VERSION, MFSTARTUP_LITE).ok().context(MISSING)?;
        let name = path.to_string_lossy();
        let name = HSTRING::from(name.strip_prefix(r"\\?\").unwrap_or(&name));
        let mut reader = None;
        new_reader(PCWSTR(name.as_ptr()), std::ptr::null_mut(), &mut reader).ok().context("Windows cannot read this sound file")?;
        let reader = reader.context("no reader")?;
        reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        reader.SetStreamSelection(AUDIO, true).context("there is no sound in this file")?;
        let mut wanted = None;
        new_type(&mut wanted).ok()?;
        let wanted = wanted.context("no media type")?;
        wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        wanted.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
        reader.SetCurrentMediaType(AUDIO, None, &wanted)?;
        let given = reader.GetCurrentMediaType(AUDIO)?;
        let (rate, channels) = (given.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?, given.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as usize);
        if !(4_000..=384_000).contains(&rate) || channels == 0 { bail!("odd sound format"); }
        let length = reader.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION).ok()
            .and_then(|v| PropVariantToInt64(&v).ok()).map(|ticks| (ticks as f64 / 1e7 * f64::from(rate)) as u64);
        Ok(Box::new(System { reader, rate, channels, length }))
    }
}

impl System {
    fn next(&mut self, out: &mut Vec<Frame>) -> windows::core::Result<bool> {
        unsafe {
            let (mut flags, mut sample) = (0u32, None);
            self.reader.ReadSample(AUDIO, 0, None, Some(&mut flags), None, Some(&mut sample))?;
            if let Some(sample) = sample {
                let buffer = sample.ConvertToContiguousBuffer()?;
                let (mut data, mut size) = (std::ptr::null_mut(), 0);
                buffer.Lock(&mut data, None, Some(&mut size))?;
                if !data.is_null() { to_stereo(std::slice::from_raw_parts(data.cast::<f32>(), size as usize / 4), self.channels, out); }
                buffer.Unlock()?;
            }
            Ok(flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 | MF_SOURCE_READERF_ERROR.0) as u32 == 0)
        }
    }
}

impl Stream for System {
    fn rate(&self) -> u32 { self.rate }
    fn length(&self) -> Option<u64> { self.length }
    fn read(&mut self, out: &mut Vec<Frame>) -> bool { self.next(out).unwrap_or(false) }
    fn rewind(&mut self) -> bool { unsafe { self.reader.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(0i64)).is_ok() } }
}
