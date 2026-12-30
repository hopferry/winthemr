//! Looping videos through Media Foundation, which decodes on the graphics card.
use super::{Frame, Next, Source};
use crate::render::{fit, Gfx, Painter, RectF, SurfaceWindow, ThemeCtx};
use anyhow::{Context, Result};
use std::{rc::Rc, time::Duration};
use windows::{
    core::{implement, s, w, Interface, BSTR, HRESULT},
    Win32::{
        Foundation::{RECT, S_OK},
        Graphics::{Direct2D::ID2D1Bitmap1, Direct3D11::{ID3D11Multithread, ID3D11Texture2D}, Dxgi::{Common::DXGI_FORMAT_B8G8R8A8_UNORM, IDXGISwapChain1, DXGI_PRESENT}},
        Media::MediaFoundation::*,
        System::{Com::{CoCreateInstance, CLSCTX_INPROC_SERVER}, LibraryLoader::{GetProcAddress, LoadLibraryW}},
    },
};
use winthemr_theme::{Asset, Fit};

pub struct VideoWall { engine: IMFMediaEngine, how: Fit, chain: Option<(IDXGISwapChain1, u32, u32)>, visible: bool }

/// Some Windows editions have no Media Foundation, so its functions are looked
/// up when needed. Linking to them would stop the whole engine from starting.
struct Mf {
    create_attributes: unsafe extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT,
    create_manager: unsafe extern "system" fn(*mut u32, *mut Option<IMFDXGIDeviceManager>) -> HRESULT,
}
impl Mf {
    fn load() -> Result<Self> {
        const MISSING: &str = "Windows' media features are not installed";
        unsafe {
            let library = LoadLibraryW(w!("mfplat.dll")).context(MISSING)?;
            let start: unsafe extern "system" fn(u32, u32) -> HRESULT = std::mem::transmute(GetProcAddress(library, s!("MFStartup")).context(MISSING)?);
            start(MF_VERSION, 0).ok().context(MISSING)?;
            Ok(Self { create_attributes: std::mem::transmute(GetProcAddress(library, s!("MFCreateAttributes")).context(MISSING)?),
                create_manager: std::mem::transmute(GetProcAddress(library, s!("MFCreateDXGIDeviceManager")).context(MISSING)?) })
        }
    }
}

/// The engine insists on a listener, but its state is simply read each frame.
#[implement(IMFMediaEngineNotify)]
struct Listener;
impl IMFMediaEngineNotify_Impl for Listener_Impl {
    fn EventNotify(&self, event: u32, param1: usize, param2: u32) -> windows::core::Result<()> {
        if event == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 { crate::log!("video: error {param1} ({param2:#x})"); }
        Ok(())
    }
}

impl VideoWall {
    pub fn new(gfx: &Rc<Gfx>, theme: &ThemeCtx, asset: &str, how: Fit, muted: bool, speed: f32) -> Result<Self> {
        let path = match winthemr_theme::resolve_asset(&theme.root, asset)? { Asset::File(path) => path, Asset::Builtin { .. } => anyhow::bail!("built-in videos are not supported") };
        let mf = Mf::load()?;
        unsafe {
            // The decoder works on its own threads with our device.
            let _ = gfx.d3d.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
            let (mut token, mut manager, mut attributes) = (0, None, None);
            (mf.create_manager)(&mut token, &mut manager).ok()?;
            let manager = manager.context("no device manager")?;
            manager.ResetDevice(&gfx.d3d, token)?;
            (mf.create_attributes)(&mut attributes, 4).ok()?;
            let attributes = attributes.context("no attributes")?;
            let listener: IMFMediaEngineNotify = Listener.into();
            attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &listener)?;
            attributes.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager)?;
            attributes.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;
            let factory: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER).context("Windows' media features are not installed")?;
            let flags = if muted { MF_MEDIA_ENGINE_FORCEMUTE.0 as u32 } else { 0 };
            let engine = factory.CreateInstance(flags, &attributes)?;
            engine.SetLoop(true)?;
            engine.SetMuted(muted)?;
            engine.SetAutoPlay(true)?;
            engine.SetDefaultPlaybackRate(f64::from(speed.clamp(0.1, 4.0)))?;
            engine.SetSource(&BSTR::from(plain(&path)))?;
            Ok(Self { engine, how, chain: None, visible: true })
        }
    }

    fn native_size(&self) -> Option<(f32, f32)> {
        let (mut w, mut h) = (0, 0);
        unsafe { self.engine.GetNativeVideoSize(Some(&mut w), Some(&mut h)).ok()?; }
        (w > 0 && h > 0).then_some((w as f32, h as f32))
    }
    /// Whether there is a picture that was not shown yet. Without one the call
    /// answers S_FALSE, which the wrapper in `windows` cannot tell from S_OK.
    fn new_picture(&self) -> bool {
        let mut time = 0;
        // SAFETY: the plain COM call, with a live object and out pointer.
        unsafe { (Interface::vtable(&self.engine).OnVideoStreamTick)(self.engine.as_raw(), &mut time) == S_OK }
    }
    fn has_picture(&self) -> bool { unsafe { self.engine.GetReadyState() >= MF_MEDIA_ENGINE_READY_HAVE_CURRENT_DATA.0 as u16 } }

    /// Copies the current picture, cropped or boxed the way the theme asks.
    fn transfer(&self, texture: &ID3D11Texture2D, width: u32, height: u32) -> Result<()> {
        let size = self.native_size().context("no picture yet")?;
        let area = RectF::new(0.0, 0.0, width as f32, height as f32);
        let how = if self.how == Fit::Tile { Fit::Cover } else { self.how };
        let place = fit(size, area, how);
        let (left, top) = ((-place.x).max(0.0) / place.w, (-place.y).max(0.0) / place.h);
        let source = MFVideoNormalizedRect { left, top, right: 1.0 - left, bottom: 1.0 - top };
        let to = RECT { left: place.x.max(0.0) as i32, top: place.y.max(0.0) as i32, right: place.right().min(area.w).round() as i32, bottom: place.bottom().min(area.h).round() as i32 };
        unsafe { self.engine.TransferVideoFrame(texture, Some(&source), &to, Some(&MFARGB { rgbAlpha: 255, ..Default::default() }))?; }
        Ok(())
    }

    fn snapshot(&self, gfx: &Gfx, width: u32, height: u32) -> Result<ID2D1Bitmap1> {
        let bitmap = gfx.create_target(width, height)?;
        self.transfer(&unsafe { bitmap.GetSurface()?.cast()? }, width, height)?;
        Ok(bitmap)
    }
}

/// `canonicalize` adds a `\\?\` prefix that Media Foundation does not accept.
fn plain(path: &std::path::Path) -> String { let s = path.to_string_lossy(); s.strip_prefix(r"\\?\").unwrap_or(&s).to_string() }

impl Source for VideoWall {
    fn paint(&mut self, f: &Frame, p: &Painter) {
        let shape = crate::render::Shape::Rect(f.area);
        p.fill_color(&shape, f.theme.color("$bg"));
        // Previews are drawn once, so give the first picture a moment to arrive.
        let wait = if f.preview { 60 } else { 0 };
        for _ in 0..wait { if self.has_picture() { break; } std::thread::sleep(Duration::from_millis(50)); }
        if let Ok(b) = self.snapshot(f.gfx, (f.area.w * p.scale) as u32, (f.area.h * p.scale) as u32) { p.bitmap(&b, f.area, Fit::Stretch, 0.0, 1.0); }
    }

    fn present(&mut self, f: &Frame, window: &SurfaceWindow) -> Result<()> {
        // The player says it has a picture a little before it can hand one out.
        // Taking it then gives a black one, and a covered desktop would keep that.
        if !self.has_picture() || !self.new_picture() {
            return if self.chain.is_none() { window.paint(f.theme, None, |p| p.fill_color(&crate::render::Shape::Rect(f.area), f.theme.color("$bg"))) } else { Ok(()) };
        }
        let r = window.rect();
        let native = self.native_size().context("no picture yet")?;
        // Never more pixels than the video or the screen has.
        let k = (native.0.max(native.1) / (r.w.max(r.h) as f32)).min(1.0);
        let (w, h) = (((r.w as f32 * k) as u32).max(1), ((r.h as f32 * k) as u32).max(1));
        if self.chain.as_ref().map(|c| (c.1, c.2)) != Some((w, h)) {
            let chain = f.gfx.create_swap_chain(w, h, true)?;
            window.set_content(&chain)?;
            window.set_placement(0.0, 0.0, r.w as f32 / w as f32, r.h as f32 / h as f32);
            self.chain = Some((chain, w, h));
        }
        let chain = &self.chain.as_ref().context("no swap chain")?.0;
        self.transfer(&unsafe { chain.GetBuffer(0)? }, w, h)?;
        unsafe { chain.Present(0, DXGI_PRESENT(0)).ok()?; }
        Ok(())
    }

    fn next(&self, _: &Frame) -> Next { if self.chain.is_none() { Next::After(Duration::from_millis(60)) } else { Next::Frame } }

    fn is_loading(&self) -> bool { self.chain.is_none() }

    fn set_visible(&mut self, visible: bool) {
        if std::mem::replace(&mut self.visible, visible) != visible { unsafe { let _ = if visible { self.engine.Play() } else { self.engine.Pause() }; } }
    }
}

impl Drop for VideoWall { fn drop(&mut self) { unsafe { let _ = self.engine.Shutdown(); } } }
