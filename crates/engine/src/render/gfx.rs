//! The one graphics device the whole engine shares.
use super::{image::ImageCache, text::Fonts, Backdrops};
use anyhow::{Context, Result};
use std::cell::{Cell, RefCell};
use windows::{
    core::Interface,
    Win32::{
        Foundation::{D2DERR_RECREATE_TARGET, HMODULE, RECT},
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::*, Direct3D11::*, DirectComposition::*, DirectWrite::*,
            Dxgi::{Common::*, *},
            Imaging::*,
        },
        System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
    },
};

pub struct Gfx {
    pub d3d: ID3D11Device,
    pub d3d_context: ID3D11DeviceContext,
    pub dxgi: IDXGIFactory2,
    pub d2d_factory: ID2D1Factory1,
    pub d2d: ID2D1Device,
    pub dcomp: IDCompositionDesktopDevice,
    pub dwrite: IDWriteFactory5,
    pub wic: IWICImagingFactory,
    /// Only for creating resources and drawing offscreen; never bound to a window.
    pub scratch: ID2D1DeviceContext,
    /// True when there is no usable graphics card and Windows renders on the CPU.
    pub software: bool,
    pub images: ImageCache,
    pub fonts: Fonts,
    pub backdrops: Backdrops,
    pub(super) formats: RefCell<std::collections::HashMap<super::text::FormatKey, IDWriteTextFormat>>,
    commit: Cell<bool>,
    lost: Cell<bool>,
}

impl Gfx {
    pub fn new() -> Result<Self> {
        let (d3d, d3d_context) = create_d3d()?;
        unsafe {
            let dxgi_device: IDXGIDevice1 = d3d.cast()?;
            // One queued frame keeps memory and latency down.
            let _ = dxgi_device.SetMaximumFrameLatency(1);
            let adapter = dxgi_device.GetAdapter()?;
            let id = adapter.GetDesc()?;
            let software = id.VendorId == 0x1414 && id.DeviceId == 0x8c;
            let dxgi: IDXGIFactory2 = adapter.GetParent()?;
            let d2d_factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d = d2d_factory.CreateDevice(&dxgi_device)?;
            d2d.SetMaximumTextureMemory(48 << 20);
            let scratch = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let dcomp: IDCompositionDesktopDevice = DCompositionCreateDevice2(&d2d).context("DirectComposition")?;
            let dwrite: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let fonts = Fonts::new(&dwrite)?;
            Ok(Self { d3d, d3d_context, dxgi, d2d_factory, d2d, dcomp, dwrite, wic, scratch, software, images: ImageCache::default(),
                fonts, backdrops: Backdrops::default(), formats: Default::default(), commit: Cell::new(false), lost: Cell::new(false) })
        }
    }

    /// Marks composition changes; the host commits them once per loop turn.
    pub fn commit_later(&self) { self.commit.set(true); }
    pub fn flush(&self) {
        if self.commit.replace(false) {
            if let Err(e) = unsafe { self.dcomp.Commit() } { self.note_error(&e.into()); }
        }
    }

    /// Remembers a lost device (driver update, sleep, unplugged card) so the
    /// host can rebuild everything. Returns true when that was the reason.
    pub fn note_error(&self, error: &anyhow::Error) -> bool {
        let code = error.downcast_ref::<windows::core::Error>().map(|e| e.code());
        let lost = matches!(code, Some(c) if [DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET, D2DERR_RECREATE_TARGET].contains(&c))
            || unsafe { self.d3d.GetDeviceRemovedReason() }.is_err();
        if lost { self.lost.set(true); }
        lost
    }
    pub fn is_lost(&self) -> bool { self.lost.get() }

    /// Hands unused graphics memory back; call after big changes or when idle.
    pub fn trim(&self) {
        unsafe {
            self.d2d.ClearResources(0);
            if let Ok(device) = self.d3d.cast::<IDXGIDevice3>() { device.Trim(); }
        }
    }

    /// An offscreen picture that can be drawn to and then used as a source.
    pub fn create_target(&self, width: u32, height: u32) -> Result<ID2D1Bitmap1> {
        let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: PIXEL_FORMAT, dpiX: 96.0, dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET, ..Default::default() };
        Ok(unsafe { self.scratch.CreateBitmap(D2D_SIZE_U { width: width.max(1), height: height.max(1) }, None, 0, &props)? })
    }

    /// Makes a picture from premultiplied BGRA pixels, for example a shell icon.
    pub fn bitmap_from_bgra(&self, width: u32, height: u32, pixels: &[u8]) -> Result<ID2D1Bitmap1> {
        anyhow::ensure!(pixels.len() >= (width * height * 4) as usize, "not enough pixels");
        let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: PIXEL_FORMAT, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        Ok(unsafe { self.scratch.CreateBitmap(D2D_SIZE_U { width, height }, Some(pixels.as_ptr().cast()), width * 4, &props)? })
    }

    /// Reads a picture back as premultiplied BGRA rows without padding.
    pub fn read_pixels(&self, source: &ID2D1Bitmap1) -> Result<(u32, u32, Vec<u8>)> {
        unsafe {
            let size = source.GetPixelSize();
            let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: PIXEL_FORMAT, dpiX: 96.0, dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, ..Default::default() };
            let copy = self.scratch.CreateBitmap(size, None, 0, &props)?;
            copy.CopyFromBitmap(None, source, None)?;
            let map = copy.Map(D2D1_MAP_OPTIONS_READ)?;
            let row = size.width as usize * 4;
            let mut out = Vec::with_capacity(row * size.height as usize);
            for y in 0..size.height as usize {
                out.extend_from_slice(std::slice::from_raw_parts(map.bits.add(y * map.pitch as usize), row));
            }
            copy.Unmap()?;
            Ok((size.width, size.height, out))
        }
    }

    /// A flip-model swap chain for content that redraws every frame.
    pub fn create_swap_chain(&self, width: u32, height: u32, opaque: bool) -> Result<IDXGISwapChain1> {
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width.max(1), Height: height.max(1), Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: if opaque { DXGI_ALPHA_MODE_IGNORE } else { DXGI_ALPHA_MODE_PREMULTIPLIED }, ..Default::default()
        };
        Ok(unsafe { self.dxgi.CreateSwapChainForComposition(&self.d3d, &desc, None)? })
    }

    /// Wraps the current back buffer so Direct2D can draw into it.
    pub fn back_buffer(&self, chain: &IDXGISwapChain1) -> Result<ID2D1Bitmap1> {
        let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: PIXEL_FORMAT, dpiX: 96.0, dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, ..Default::default() };
        Ok(unsafe { self.scratch.CreateBitmapFromDxgiSurface(&chain.GetBuffer::<IDXGISurface>(0)?, Some(&props))? })
    }
}

pub const PIXEL_FORMAT: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };

pub(super) fn full_rect(width: u32, height: u32) -> RECT { RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 } }

/// Prefers the low-power graphics card, then any card, then WARP.
/// `WINTHEMR_WARP=1` forces software rendering for tests.
fn create_d3d() -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let base = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
    let mut last = None;
    if std::env::var_os("WINTHEMR_WARP").is_none() {
        let low_power = unsafe {
            CreateDXGIFactory1::<IDXGIFactory6>().and_then(|f| f.EnumAdapterByGpuPreference::<IDXGIAdapter1>(0, DXGI_GPU_PREFERENCE_MINIMUM_POWER))
        };
        if let Ok(adapter) = low_power {
            for flags in [base | D3D11_CREATE_DEVICE_VIDEO_SUPPORT, base] {
                match try_d3d(Some(&adapter), D3D_DRIVER_TYPE_UNKNOWN, flags) { Ok(d) => return Ok(d), Err(e) => last = Some(e) }
            }
        }
        match try_d3d(None, D3D_DRIVER_TYPE_HARDWARE, base) { Ok(d) => return Ok(d), Err(e) => last = Some(e) }
    }
    try_d3d(None, D3D_DRIVER_TYPE_WARP, base).with_context(|| format!("no graphics device (last error: {last:?})"))
}

fn try_d3d(adapter: Option<&IDXGIAdapter1>, kind: D3D_DRIVER_TYPE, flags: D3D11_CREATE_DEVICE_FLAG) -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0];
    let (mut device, mut context) = (None, None);
    let adapter: Option<IDXGIAdapter> = adapter.map(|a| a.cast()).transpose()?;
    unsafe {
        D3D11CreateDevice(adapter.as_ref(), kind, HMODULE::default(), flags, Some(&levels), D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context))?;
    }
    device.zip(context).context("no device returned")
}
