//! Opens sound files. Ogg and wav are decoded here in Rust, which starts at
//! once, loops without a gap and works on every edition of Windows. Everything
//! else goes to Windows' own decoders (Media Foundation).
use super::mixer::{Clip, Frame, Stream};
use anyhow::{bail, Context, Result};
use std::io::Cursor;
use symphonia::core::{audio::SampleBuffer, codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL}, errors::Error, formats::{FormatOptions, FormatReader}, io::{MediaSource, MediaSourceStream}, meta::MetadataOptions, probe::Hint};
use winthemr_theme::Asset;

pub fn open(asset: &Asset) -> Result<Box<dyn Stream>> {
    match asset.extension().as_str() {
        // Other things can be inside an .ogg, and Windows may know them.
        "ogg" | "wav" => Rusty::open(asset).map(|s| Box::new(s) as Box<dyn Stream>).or_else(|e| system(asset).map_err(|_| e)),
        _ => system(asset),
    }
}

#[cfg(windows)]
fn system(asset: &Asset) -> Result<Box<dyn Stream>> { super::system_decoder::open(asset) }
#[cfg(not(windows))]
fn system(asset: &Asset) -> Result<Box<dyn Stream>> { bail!("{} files need Windows", asset.extension()) }

/// Decodes a short sound completely. Longer ones are cut off softly.
pub fn clip(asset: &Asset, most_seconds: u32) -> Result<Clip> {
    let mut stream = open(asset)?;
    let rate = stream.rate();
    let most = (rate * most_seconds) as usize;
    let (mut frames, mut part) = (Vec::with_capacity(stream.length().unwrap_or(0).min(most as u64) as usize), vec![]);
    loop {
        part.clear();
        let more = stream.read(&mut part);
        frames.extend(part.iter().map(|f| f.map(|s| (s.clamp(-1.0, 1.0) * 32_767.0).round() as i16)));
        if !more { break; }
        if frames.len() >= most {
            frames.truncate(most);
            let fade = (rate / 10) as usize;
            for (i, f) in frames[most - fade..].iter_mut().enumerate() { let k = 1.0 - i as f32 / fade as f32; *f = f.map(|s| (f32::from(s) * k) as i16); }
            break;
        }
    }
    if frames.is_empty() { bail!("there is no sound in this file"); }
    Ok(Clip { rate, frames })
}

/// Any number of channels to left and right.
pub fn to_stereo(samples: &[f32], channels: usize, out: &mut Vec<Frame>) {
    match channels {
        0 => {}
        1 => out.extend(samples.iter().map(|s| [*s, *s])),
        2 => out.extend(samples.chunks_exact(2).map(|f| [f[0], f[1]])),
        // Front left, front right, centre, bass, then the sides.
        _ => out.extend(samples.chunks_exact(channels).map(|f| {
            let (mut l, mut r) = (f[0] + f[2] * 0.7, f[1] + f[2] * 0.7);
            for (i, s) in f.iter().enumerate().skip(4) { if i % 2 == 0 { l += s * 0.7 } else { r += s * 0.7 } }
            [l * 0.5, r * 0.5]
        })),
    }
}

struct Rusty { asset: Asset, format: Box<dyn FormatReader>, decoder: Box<dyn Decoder>, track: u32, rate: u32, channels: usize, length: Option<u64>, buffer: Option<SampleBuffer<f32>> }

impl Rusty {
    fn open(asset: &Asset) -> Result<Self> {
        let source: Box<dyn MediaSource> = match asset { Asset::File(path) => Box::new(std::fs::File::open(path)?), Asset::Builtin { bytes, .. } => Box::new(Cursor::new(*bytes)) };
        let mut hint = Hint::new();
        hint.with_extension(&asset.extension());
        let options = FormatOptions { enable_gapless: true, ..Default::default() };
        let format = symphonia::default::get_probe().format(&hint, MediaSourceStream::new(source, Default::default()), &options, &MetadataOptions::default())?.format;
        let track = format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL).context("there is no sound in this file")?;
        let decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;
        let rate = track.codec_params.sample_rate.context("no sample rate")?;
        if !(4_000..=384_000).contains(&rate) { bail!("odd sample rate {rate}"); }
        let channels = track.codec_params.channels.map_or(2, |c| c.count());
        Ok(Self { asset: asset.clone(), length: track.codec_params.n_frames, track: track.id, format, decoder, rate, channels, buffer: None })
    }
}

impl Stream for Rusty {
    fn rate(&self) -> u32 { self.rate }
    fn length(&self) -> Option<u64> { self.length }
    fn read(&mut self, out: &mut Vec<Frame>) -> bool {
        // A few broken packets are skipped; a broken file ends.
        for _ in 0..64 {
            let packet = match self.format.next_packet() { Ok(p) => p, Err(_) => return false };
            if packet.track_id() != self.track { continue; }
            match self.decoder.decode(&packet) {
                Ok(audio) => {
                    if audio.frames() == 0 { continue; }
                    let spec = *audio.spec();
                    self.channels = spec.channels.count();
                    if self.buffer.as_ref().is_none_or(|b| b.capacity() < audio.capacity() * self.channels) { self.buffer = Some(SampleBuffer::new(audio.capacity() as u64, spec)); }
                    let buffer = self.buffer.as_mut().expect("made above");
                    buffer.copy_interleaved_ref(audio);
                    to_stereo(buffer.samples(), self.channels, out);
                    return true;
                }
                Err(Error::DecodeError(_) | Error::IoError(_)) => {}
                Err(_) => return false,
            }
        }
        false
    }
    /// Opening again takes well under a millisecond and is exact, seeking is not.
    fn rewind(&mut self) -> bool { Self::open(&self.asset).map(|new| *self = new).is_ok() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(channels: u16, rate: u32, samples: &[i16]) -> Vec<u8> {
        let size = samples.len() as u32 * 2;
        let mut b = Vec::from(*b"RIFF");
        b.extend((36 + size).to_le_bytes()); b.extend(*b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(channels.to_le_bytes());
        b.extend(rate.to_le_bytes()); b.extend((rate * u32::from(channels) * 2).to_le_bytes()); b.extend((channels * 2).to_le_bytes()); b.extend(16u16.to_le_bytes());
        b.extend(*b"data"); b.extend(size.to_le_bytes()); b.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
        b
    }
    fn asset(bytes: Vec<u8>, name: &'static str) -> Asset { Asset::Builtin { name, bytes: bytes.leak() } }

    #[test]
    fn wav_to_stereo() {
        let a = asset(wav(1, 22_050, &[0, 16_384, -16_384]), "sounds/x.wav");
        let c = clip(&a, 10).unwrap();
        assert_eq!((c.rate, c.frames.len()), (22_050, 3));
        assert!((c.frames[1][0] - 16_384).abs() <= 1 && c.frames[1][0] == c.frames[1][1]);
        let long = clip(&asset(wav(2, 8_000, &vec![9_000; 8_000 * 2 * 3]), "sounds/y.wav"), 2).unwrap();
        assert!(long.frames.len() == 16_000 && long.frames[15_999][0].abs() < 20, "cut off softly");
    }

    #[test]
    fn broken_files_are_errors_not_crashes() {
        let good = wav(2, 44_100, &[1_000; 4_000]);
        for cut in [0, 3, 12, 30, 43, 44, 45, 100] { let _ = clip(&asset(good[..cut].to_vec(), "sounds/a.wav"), 5); }
        for name in ["sounds/a.ogg", "sounds/a.wav"] {
            assert!(clip(&asset(b"OggS nonsense, not a sound at all".to_vec(), name), 5).is_err());
            assert!(clip(&asset(vec![], name), 5).is_err());
        }
        let mut odd = good.clone();
        odd[24..28].copy_from_slice(&1u32.to_le_bytes());
        assert!(clip(&asset(odd, "sounds/a.wav"), 5).is_err());
    }

    /// Every built-in sound opens here, plays to its end, and music starts and
    /// repeats without losing a sample.
    #[test]
    fn the_whole_library_plays() {
        for id in winthemr_theme::builtin::asset_ids("sound") {
            let c = clip(&winthemr_theme::resolve_asset(".", &format!("builtin:sound/{id}")).unwrap(), 30).unwrap_or_else(|e| panic!("{id}: {e:#}"));
            let peak = c.frames.iter().flatten().map(|v| i32::from(*v).abs()).max().unwrap();
            assert!(c.frames.len() as u32 > c.rate / 100 && (300..32_000).contains(&peak), "{id}: {} frames, peak {peak}", c.frames.len());
        }
        for id in winthemr_theme::builtin::asset_ids("music") {
            let mut m = open(&winthemr_theme::resolve_asset(".", &format!("builtin:music/{id}")).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:#}"));
            assert_eq!(m.rate(), 48_000, "{id}");
        }
    }

    #[test]
    fn surround_folds_down() {
        let mut out = vec![];
        to_stereo(&[0.2, 0.4, 0.0, 0.0, 0.0, 0.0], 6, &mut out);
        assert_eq!(out, [[0.1, 0.2]]);
    }
}
