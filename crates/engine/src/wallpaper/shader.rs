//! HLSL pixel shader wallpapers. Rendered at a capped size and stretched by the
//! compositor, which keeps large screens cheap.
use super::{Frame, Next, Source};
use crate::render::{Gfx, Painter, SurfaceWindow, ThemeCtx};
use anyhow::{bail, Context, Result};
use std::{collections::BTreeMap, hash::{Hash, Hasher}, rc::Rc, time::{Duration, Instant}};
use windows::{
    core::{s, w, Interface, PCSTR},
    Win32::{
        Foundation::{FreeLibrary, HMODULE},
        Graphics::{Direct2D::ID2D1Bitmap1, Direct3D::{Fxc::*, *}, Direct3D11::*, Dxgi::*},
        System::LibraryLoader::{GetProcAddress, LoadLibraryW},
    },
};
use winthemr_theme::shader::{color_values, param_values, HEADER};

/// `uv` comes first: outputs and inputs are matched by position, and wallpaper
/// shaders take only `uv`.
const VERTEX: &str = "struct V { float2 uv : TEXCOORD0; float4 p : SV_Position; };
V main(uint id : SV_VertexID) { V v; v.uv = float2((id << 1) & 2, id & 2); v.p = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1); return v; }";

/// Longest side in pixels. Soft moving pictures do not need more.
const MAX_SIDE: f32 = 1920.0;
/// Long shaders are drawn smaller, to go easy on built-in graphics.
const MAX_SIDE_HEAVY: f32 = 1280.0;
const HEAVY: u32 = 400;
/// Without a graphics card every pixel costs CPU time.
const MAX_SIDE_SOFTWARE: f32 = 480.0;
/// There, the picture shrinks until a frame takes less than this.
const SOFTWARE_FRAME: Duration = Duration::from_millis(25);
const MIN_SIDE: f32 = 240.0;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Constants { resolution: [f32; 2], time: f32, audio: f32, mouse: [f32; 2], _pad: [f32; 2], colors: [[f32; 4]; 4], params: [f32; 8] }

pub struct ShaderWall {
    pixel: ID3D11PixelShader,
    vertex: ID3D11VertexShader,
    constants: ID3D11Buffer,
    values: Constants,
    uses_audio: bool,
    moves: bool,
    /// Longest side of the picture on the desktop.
    side: f32,
    chain: Option<(IDXGISwapChain1, u32, u32)>,
}

impl ShaderWall {
    pub fn new(gfx: &Rc<Gfx>, theme: &ThemeCtx, asset: &str, params: &BTreeMap<String, f32>, colors: &[String]) -> Result<Self> {
        let (bytes, _) = theme.asset(asset)?;
        let source = std::str::from_utf8(&bytes).context("the shader is not text")?;
        let level = unsafe { gfx.d3d.GetFeatureLevel() };
        let modern = level.0 >= D3D_FEATURE_LEVEL_11_0.0;
        let (ps, vs) = if modern { (s!("ps_5_0"), s!("vs_5_0")) } else { (s!("ps_4_0"), s!("vs_4_0")) };
        // `#line 1` makes error messages count lines like the author does.
        let pixel_code = compile_cached(&format!("{HEADER}#line 1\n{source}"), ps)?;
        let vertex_code = compile_cached(VERTEX, vs)?;
        let values = Constants { mouse: [0.5, 0.5], colors: color_values(&theme.theme, colors).map(|c| c.to_f32()), params: param_values(source, params), ..Default::default() };
        let desc = D3D11_BUFFER_DESC { ByteWidth: size_of::<Constants>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() };
        let (mut pixel, mut vertex, mut constants) = (None, None, None);
        unsafe {
            gfx.d3d.CreatePixelShader(&pixel_code, None, Some(&mut pixel))?;
            gfx.d3d.CreateVertexShader(&vertex_code, None, Some(&mut vertex))?;
            gfx.d3d.CreateBuffer(&desc, None, Some(&mut constants))?;
        }
        let side = if gfx.software { MAX_SIDE_SOFTWARE } else if instructions(&pixel_code) > HEAVY { MAX_SIDE_HEAVY } else { MAX_SIDE };
        let code: String = source.lines().map(|l| l.split("//").next().unwrap_or("")).collect();
        Ok(Self { pixel: pixel.context("no shader")?, vertex: vertex.context("no shader")?, constants: constants.context("no buffer")?, values,
            uses_audio: code.contains("Audio"), moves: ["Time", "Audio", "Mouse"].iter().any(|w| code.contains(w)), side, chain: None })
    }

    fn render(&mut self, f: &Frame, target: &ID3D11Texture2D, width: u32, height: u32) -> Result<()> {
        self.values.resolution = [width as f32, height as f32];
        self.values.time = f.time;
        self.values.audio = f.audio;
        if let Some((x, y)) = f.mouse {
            // Ease towards the mouse, so shaders do not jump.
            let m = &mut self.values.mouse;
            m[0] += (x / f.area.w - m[0]) * 0.12;
            m[1] += (y / f.area.h - m[1]) * 0.12;
        }
        let dc = &f.gfx.d3d_context;
        unsafe {
            let mut view = None;
            f.gfx.d3d.CreateRenderTargetView(target, None, Some(&mut view))?;
            dc.UpdateSubresource(&self.constants, 0, None, (&raw const self.values).cast(), 0, 0);
            dc.OMSetRenderTargets(Some(&[view]), None);
            dc.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1.0, ..Default::default() }]));
            dc.IASetInputLayout(None);
            dc.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            dc.VSSetShader(&self.vertex, None);
            dc.PSSetShader(&self.pixel, None);
            dc.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            dc.Draw(3, 0);
            dc.OMSetRenderTargets(None, None);
        }
        Ok(())
    }

    /// A picture of the current moment, for glass and previews.
    fn snapshot(&mut self, f: &Frame, width: u32, height: u32) -> Result<ID2D1Bitmap1> {
        let bitmap = f.gfx.create_target(width, height)?;
        let texture: ID3D11Texture2D = unsafe { bitmap.GetSurface()?.cast()? };
        self.render(f, &texture, width, height)?;
        Ok(bitmap)
    }
}

impl Source for ShaderWall {
    fn paint(&mut self, f: &Frame, p: &Painter) {
        let (w, h) = capped(f.area.w * p.scale, f.area.h * p.scale, if f.gfx.software { 960.0 } else { MAX_SIDE });
        match self.snapshot(f, w, h) {
            Ok(b) => p.bitmap(&b, f.area, winthemr_theme::Fit::Stretch, 0.0, 1.0),
            Err(e) => crate::log!("shader: {e:#}"),
        }
    }

    fn present(&mut self, f: &Frame, window: &SurfaceWindow) -> Result<()> {
        let begin = Instant::now();
        let r = window.rect();
        let (w, h) = capped(r.w as f32, r.h as f32, self.side);
        if self.chain.as_ref().map(|c| (c.1, c.2)) != Some((w, h)) {
            let chain = f.gfx.create_swap_chain(w, h, true)?;
            window.set_content(&chain)?;
            window.set_placement(0.0, 0.0, r.w as f32 / w as f32, r.h as f32 / h as f32);
            self.chain = Some((chain, w, h));
        }
        let chain = self.chain.as_ref().map(|c| c.0.clone()).context("no swap chain")?;
        let buffer: ID3D11Texture2D = unsafe { chain.GetBuffer(0)? };
        self.render(f, &buffer, w, h)?;
        unsafe { chain.Present(0, DXGI_PRESENT(0)).ok()?; }
        if f.gfx.software && begin.elapsed() > SOFTWARE_FRAME { self.side = (self.side * 0.75).max(MIN_SIDE); }
        Ok(())
    }

    fn next(&self, _: &Frame) -> Next { if self.moves { Next::Frame } else { Next::Never } }
    fn wants_audio(&self) -> bool { self.uses_audio }
}

fn capped(w: f32, h: f32, side: f32) -> (u32, u32) {
    let k = (side / w.max(h)).min(1.0);
    (((w * k) as u32).max(1), ((h * k) as u32).max(1))
}

/// The compiler leaves the length of the program in the `STAT` part.
fn instructions(code: &[u8]) -> u32 {
    code.windows(4).position(|w| w == b"STAT").and_then(|at| code.get(at + 8..at + 12)).map_or(0, |n| u32::from_le_bytes([n[0], n[1], n[2], n[3]]))
}

/// Compiled shaders are kept on disk, so the compiler is loaded only once per
/// shader and not at every start.
fn compile_cached(source: &str, profile: PCSTR) -> Result<Vec<u8>> {
    let mut hasher = std::hash::DefaultHasher::new();
    (source, unsafe { profile.to_string().unwrap_or_default() }, 1u8).hash(&mut hasher);
    let dir = winthemr_system::data_dir().join("cache").join("shaders");
    let path = dir.join(format!("{:016x}.cso", hasher.finish()));
    if let Ok(code) = std::fs::read(&path) { if code.starts_with(b"DXBC") { return Ok(code); } }
    let code = compile(source, profile)?;
    let _ = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, &code));
    Ok(code)
}

/// Loads the compiler only while it is needed; it is several megabytes.
fn compile(source: &str, profile: PCSTR) -> Result<Vec<u8>> {
    struct Library(HMODULE);
    impl Drop for Library { fn drop(&mut self) { unsafe { let _ = FreeLibrary(self.0); } } }
    unsafe {
        let library = Library(LoadLibraryW(w!("d3dcompiler_47.dll")).context("the shader compiler is missing")?);
        type Compile = unsafe extern "system" fn(*const u8, usize, PCSTR, *const D3D_SHADER_MACRO, *mut core::ffi::c_void, PCSTR, PCSTR, u32, u32, *mut Option<ID3DBlob>, *mut Option<ID3DBlob>) -> windows::core::HRESULT;
        let entry = GetProcAddress(library.0, s!("D3DCompile")).context("the shader compiler is missing")?;
        let compile: Compile = std::mem::transmute(entry);
        let (mut code, mut errors) = (None, None);
        // No include handler, so a shader cannot read files.
        let result = compile(source.as_ptr(), source.len(), s!("shader"), std::ptr::null(), std::ptr::null_mut(), s!("main"), profile,
            D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, &mut errors);
        let text = errors.map(|e| String::from_utf8_lossy(blob(&e)).trim_end_matches(['\0', '\n']).to_string()).unwrap_or_default();
        if result.is_err() { bail!("{}", text.lines().find(|l| l.contains("error")).unwrap_or("it does not compile").replace("shader(", "line (")); }
        // Copied and released here: the memory belongs to the library.
        let code = code.context("no code")?;
        let bytes = blob(&code).to_vec();
        drop(code);
        Ok(bytes)
    }
}
unsafe fn blob(b: &ID3DBlob) -> &[u8] { unsafe { std::slice::from_raw_parts(b.GetBufferPointer().cast(), b.GetBufferSize()) } }

