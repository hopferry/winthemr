//! Loading pictures: decode with WIC, shrink to the size on screen, cache.
use super::{gfx::PIXEL_FORMAT, Gfx, ThemeCtx};
use anyhow::{Context, Result};
use std::{cell::RefCell, collections::HashMap};
use windows::{
    core::{w, Interface, GUID},
    Win32::{
        Foundation::GENERIC_WRITE,
        Graphics::{Direct2D::{Common::*, *}, Imaging::*},
        System::Com::IStream,
        UI::Shell::SHCreateMemStream,
    },
};

#[derive(Clone)]
pub enum Picture { Bitmap(ID2D1Bitmap1), Svg(ID2D1SvgDocument) }

/// Entries are dropped when the theme changes. A picture that failed to load
/// is remembered as `None`, so it is not retried on every frame.
#[derive(Default)]
pub struct ImageCache { map: RefCell<HashMap<(String, u32), Option<Picture>>> }

impl ImageCache {
    pub fn clear(&self) { self.map.borrow_mut().clear(); }

    /// `max_px` is the longest side it will have on screen, in pixels.
    pub fn get(&self, gfx: &Gfx, theme: &ThemeCtx, reference: &str, max_px: f32) -> Option<Picture> {
        // Rounded up, so an icon that grows a little does not decode again and again.
        let bucket = (max_px.max(16.0) as u32).next_power_of_two();
        let key = (reference.to_string(), bucket);
        if let Some(found) = self.map.borrow().get(&key) { return found.clone(); }
        let loaded = load(gfx, theme, reference, bucket);
        if let Err(e) = &loaded { crate::log!("picture {reference}: {e:#}"); }
        let loaded = loaded.ok();
        let mut map = self.map.borrow_mut();
        // Song covers come and go; do not collect them.
        if map.len() >= 96 { map.clear(); }
        map.insert(key, loaded.clone());
        loaded
    }
}

pub fn load(gfx: &Gfx, theme: &ThemeCtx, reference: &str, max_px: u32) -> Result<Picture> {
    let (bytes, extension) = theme.asset(reference)?;
    if extension == "svg" { return load_svg(gfx, &bytes).map(Picture::Svg); }
    decode(gfx, &bytes, max_px, max_px).map(Picture::Bitmap)
}

/// Decodes an encoded picture, never larger than needed to cover `min_w` x `min_h`.
pub fn decode(gfx: &Gfx, bytes: &[u8], min_w: u32, min_h: u32) -> Result<ID2D1Bitmap1> {
    unsafe {
        let stream = memory_stream(bytes)?;
        let decoder = gfx.wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).context("unknown picture format")?;
        // Icon files hold several sizes; take the largest.
        let mut frame = decoder.GetFrame(0)?;
        for i in 1..if decoder.GetContainerFormat()? == GUID_ContainerFormatIco { decoder.GetFrameCount()? } else { 1 } {
            let next = decoder.GetFrame(i)?;
            if size_of(&next)?.0 > size_of(&frame)?.0 { frame = next; }
        }
        let (w, h) = size_of(&frame)?;
        let k = (min_w as f32 / w as f32).max(min_h as f32 / h as f32).min(1.0);
        let mut source: IWICBitmapSource = frame.cast()?;
        if k < 1.0 {
            let scaler = gfx.wic.CreateBitmapScaler()?;
            scaler.Initialize(&source, ((w as f32 * k).ceil() as u32).max(1), ((h as f32 * k).ceil() as u32).max(1), WICBitmapInterpolationModeFant)?;
            source = scaler.cast()?;
        }
        let converter = gfx.wic.CreateFormatConverter()?;
        converter.Initialize(&source, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: PIXEL_FORMAT, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        Ok(gfx.scratch.CreateBitmapFromWicBitmap(&converter, Some(&props))?)
    }
}

fn load_svg(gfx: &Gfx, bytes: &[u8]) -> Result<ID2D1SvgDocument> {
    let dc: ID2D1DeviceContext5 = gfx.scratch.cast()?;
    unsafe {
        // The size is replaced on every draw; this only has to be valid.
        let svg = dc.CreateSvgDocument(&memory_stream(bytes)?, D2D_SIZE_F { width: 100.0, height: 100.0 })?;
        // A fixed size on the root would win over the size we draw at.
        if let Ok(root) = svg.GetRoot() {
            if root.IsAttributeSpecified(w!("viewBox"), None).as_bool() { for name in [w!("width"), w!("height")] { let _ = root.RemoveAttribute(name); } }
        }
        Ok(svg)
    }
}

unsafe fn size_of(source: &IWICBitmapFrameDecode) -> Result<(u32, u32)> {
    let (mut w, mut h) = (0, 0);
    unsafe { source.GetSize(&mut w, &mut h)?; }
    Ok((w, h))
}

pub fn memory_stream(bytes: &[u8]) -> Result<IStream> { unsafe { SHCreateMemStream(Some(bytes)) }.context("out of memory") }

/// Writes premultiplied BGRA pixels as an opaque PNG.
pub fn save_png(gfx: &Gfx, path: &std::path::Path, width: u32, height: u32, pixels: &[u8]) -> Result<()> {
    unsafe {
        let stream = gfx.wic.CreateStream()?;
        stream.InitializeFromFilename(&windows::core::HSTRING::from(path.as_os_str()), GENERIC_WRITE.0)?;
        let encoder = gfx.wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.context("no frame")?;
        frame.Initialize(None)?;
        frame.SetSize(width, height)?;
        let rgb: Vec<u8> = pixels.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        let mut format: GUID = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format)?;
        frame.WritePixels(height, width * 3, &rgb)?;
        frame.Commit()?;
        encoder.Commit()?;
    }
    Ok(())
}
