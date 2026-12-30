//! Compiles HLSL, for wallpapers and for the way windows open and close.
use anyhow::{bail, Context, Result};
use std::hash::{Hash, Hasher};
use windows::{
    core::{s, w, PCSTR},
    Win32::{
        Foundation::{FreeLibrary, HMODULE},
        Graphics::Direct3D::{Fxc::*, *},
        System::LibraryLoader::{GetProcAddress, LoadLibraryW},
    },
};

/// One triangle over everything. `uv` comes first: outputs and inputs are matched by position, and wallpaper
/// shaders take only `uv`.
pub const FULL_SCREEN: &str = "struct V { float2 uv : TEXCOORD0; float4 p : SV_Position; };
V main(uint id : SV_VertexID) { V v; v.uv = float2((id << 1) & 2, id & 2); v.p = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1); return v; }";

/// Compiled shaders are kept on disk, so the compiler is loaded only once per
/// shader and not at every start.
pub fn compile_cached(source: &str, profile: PCSTR) -> Result<Vec<u8>> {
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

