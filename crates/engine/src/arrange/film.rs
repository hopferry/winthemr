//! Plays one opening or closing: a picture of a window, bent by a small shader
//! from `content/moves`, in a click-through window of our own above it.
use super::snapshot::Picture;
use crate::render::{compile_cached, Cx, Gfx, RectI, SurfaceWindow, WindowOptions, FULL_SCREEN, Z};
use anyhow::{Context, Result};
use std::{collections::HashMap, rc::Rc};
use windows::{
    core::s,
    Win32::Graphics::{Direct3D::*, Direct3D11::*, Dxgi::{Common::*, *}},
};
use winthemr_theme::{moves::Effect, WindowMove};

/// Longest side of what is drawn; the compositor stretches the rest.
const MAX_SIDE: f32 = 2560.0;
/// Without a graphics card every pixel costs CPU time.
const MAX_SIDE_SOFTWARE: f32 = 640.0;

/// The same order as `moves::HEADER`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Constants { room: [f32; 4], size: [f32; 2], t: f32, strength: f32, from: [f32; 2], origin: [f32; 2], target: [f32; 2], radius: f32, seed: f32, colors: [[f32; 4]; 2] }

/// What all films share; made again for a new graphics device.
pub struct Projector {
    gfx: Rc<Gfx>,
    vertex: ID3D11VertexShader,
    sampler: ID3D11SamplerState,
    effects: HashMap<String, ID3D11PixelShader>,
}

impl Projector {
    pub fn new(gfx: &Rc<Gfx>) -> Result<Self> {
        let code = compile_cached(FULL_SCREEN, if modern(gfx) { s!("vs_5_0") } else { s!("vs_4_0") })?;
        let desc = D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            ComparisonFunc: D3D11_COMPARISON_NEVER, MaxLOD: f32::MAX, ..Default::default() };
        let (mut vertex, mut sampler) = (None, None);
        unsafe {
            gfx.d3d.CreateVertexShader(&code, None, Some(&mut vertex))?;
            gfx.d3d.CreateSamplerState(&desc, Some(&mut sampler))?;
        }
        Ok(Self { gfx: gfx.clone(), vertex: vertex.context("no shader")?, sampler: sampler.context("no sampler")?, effects: HashMap::new() })
    }
    pub fn belongs_to(&self, gfx: &Rc<Gfx>) -> bool { Rc::ptr_eq(&self.gfx, gfx) }

    /// Compiled ahead of time, so the first window does not wait for it.
    pub fn effect(&mut self, effect: &Effect) -> Result<ID3D11PixelShader> {
        if let Some(e) = self.effects.get(&effect.id) { return Ok(e.clone()); }
        let code = compile_cached(&effect.program(), if modern(&self.gfx) { s!("ps_5_0") } else { s!("ps_4_0") }).with_context(|| effect.id.clone())?;
        let mut pixel = None;
        unsafe { self.gfx.d3d.CreatePixelShader(&code, None, Some(&mut pixel))?; }
        let pixel = pixel.context("no shader")?;
        self.effects.insert(effect.id.clone(), pixel.clone());
        Ok(pixel)
    }
}

fn modern(gfx: &Gfx) -> bool { unsafe { gfx.d3d.GetFeatureLevel() }.0 >= D3D_FEATURE_LEVEL_11_0.0 }

/// Where a film plays.
pub struct Scenery {
    /// The window on the screen, in pixels.
    pub frame: RectI,
    pub monitor: RectI,
    pub pointer: Option<(i32, i32)>,
    /// Its place in the taskbar.
    pub target: (i32, i32),
    pub radius: f32,
    pub colors: [[f32; 4]; 2],
}

pub struct Film {
    window: SurfaceWindow,
    chain: IDXGISwapChain1,
    size: (u32, u32),
    pixel: ID3D11PixelShader,
    constants: ID3D11Buffer,
    picture: ID3D11ShaderResourceView,
    values: Constants,
}

impl Film {
    pub fn new(cx: &mut Cx, projector: &mut Projector, effect: &Effect, how: &WindowMove, picture: &Picture, at: &Scenery) -> Result<Self> {
        let pixel = projector.effect(effect)?;
        let gfx = cx.gfx.clone();
        let f = at.frame;
        let inside = |(x, y): (i32, i32)| [(x - f.x) as f32 / f.w as f32, (y - f.y) as f32 / f.h as f32];
        let from = direction(how, effect, at);
        let origin = match (how.from.as_str(), at.pointer) {
            ("pointer", Some(p)) => inside(p).map(|v| v.clamp(0.0, 1.0)),
            _ => [0.5, 0.5],
        };
        let room = room(f, at.monitor, effect.reach, effect.to_target.then_some(at.target));
        let values = Constants {
            room: [(room.x - f.x) as f32 / f.w as f32, (room.y - f.y) as f32 / f.h as f32, room.w as f32 / f.w as f32, room.h as f32 / f.h as f32],
            size: [f.w as f32, f.h as f32], t: 0.0, strength: how.strength.clamp(0.0, 1.0), from, origin, target: inside(at.target), radius: at.radius,
            // Small numbers: the shader's chance gets coarse with large ones.
            seed: (f.x.wrapping_mul(31) ^ f.y.wrapping_mul(17) ^ cx.now.elapsed().subsec_nanos() as i32).rem_euclid(97) as f32, colors: at.colors,
        };
        let k = (if gfx.software { MAX_SIDE_SOFTWARE } else { MAX_SIDE } / room.w.max(room.h) as f32).min(1.0);
        let size = (((room.w as f32 * k) as u32).max(1), ((room.h as f32 * k) as u32).max(1));
        let window = cx.create_window(&WindowOptions { name: "WinThemr Move", rect: room, z: Z::Top, click_through: true, ..Default::default() })?;
        let chain = gfx.create_swap_chain(size.0, size.1, false)?;
        window.set_content(&chain)?;
        window.set_placement(0.0, 0.0, room.w as f32 / size.0 as f32, room.h as f32 / size.1 as f32);
        let (constants, picture) = unsafe {
            let desc = D3D11_BUFFER_DESC { ByteWidth: size_of::<Constants>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() };
            let mut constants = None;
            gfx.d3d.CreateBuffer(&desc, None, Some(&mut constants))?;
            let desc = D3D11_TEXTURE2D_DESC { Width: picture.width, Height: picture.height, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, ..Default::default() };
            let data = D3D11_SUBRESOURCE_DATA { pSysMem: picture.pixels.as_ptr().cast(), SysMemPitch: picture.width * 4, SysMemSlicePitch: 0 };
            let (mut texture, mut view) = (None, None);
            gfx.d3d.CreateTexture2D(&desc, Some(&data), Some(&mut texture))?;
            gfx.d3d.CreateShaderResourceView(texture.as_ref().context("no picture")?, None, Some(&mut view))?;
            (constants.context("no buffer")?, view.context("no picture")?)
        };
        Ok(Self { window, chain, size, pixel, constants, picture, values })
    }

    /// `t` runs from 0, gone, to 1, there.
    pub fn show(&mut self, cx: &Cx, projector: &Projector, t: f32) -> Result<()> {
        self.values.t = t;
        let dc = &cx.gfx.d3d_context;
        unsafe {
            let buffer: ID3D11Texture2D = self.chain.GetBuffer(0)?;
            let mut view = None;
            cx.gfx.d3d.CreateRenderTargetView(&buffer, None, Some(&mut view))?;
            dc.UpdateSubresource(&self.constants, 0, None, (&raw const self.values).cast(), 0, 0);
            dc.OMSetRenderTargets(Some(&[view]), None);
            dc.OMSetBlendState(None, None, u32::MAX);
            dc.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: self.size.0 as f32, Height: self.size.1 as f32, MaxDepth: 1.0, ..Default::default() }]));
            dc.IASetInputLayout(None);
            dc.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            dc.VSSetShader(&projector.vertex, None);
            dc.PSSetShader(&self.pixel, None);
            dc.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            dc.PSSetShaderResources(0, Some(&[Some(self.picture.clone())]));
            dc.PSSetSamplers(0, Some(&[Some(projector.sampler.clone())]));
            dc.Draw(3, 0);
            dc.PSSetShaderResources(0, Some(&[None]));
            dc.OMSetRenderTargets(None, None);
            self.chain.Present(0, DXGI_PRESENT(0)).ok()?;
        }
        // Only now there is something to see.
        if !self.window.is_visible() { self.window.show(); }
        Ok(())
    }
}

/// The side it comes from, as a direction of length 1.
fn direction(how: &WindowMove, effect: &Effect, at: &Scenery) -> [f32; 2] {
    let side = if how.from == "auto" || how.from.is_empty() { effect.from.as_str() } else { how.from.as_str() };
    match (side, at.pointer) {
        ("up", _) => [0.0, -1.0],
        ("left", _) => [-1.0, 0.0],
        ("right", _) => [1.0, 0.0],
        ("pointer", Some((x, y))) => {
            let (dx, dy) = ((x - at.frame.x - at.frame.w / 2) as f32, (y - at.frame.y - at.frame.h / 2) as f32);
            let length = dx.hypot(dy);
            if length < 1.0 { [0.0, 1.0] } else { [dx / length, dy / length] }
        }
        _ => [0.0, 1.0],
    }
}

/// The part of the screen a film needs: the window, some space around it and,
/// if it goes there, its place in the taskbar.
fn room(frame: RectI, monitor: RectI, reach: f32, target: Option<(i32, i32)>) -> RectI {
    let (dx, dy) = ((frame.w as f32 * reach) as i32 + 30, (frame.h as f32 * reach) as i32 + 30);
    let (mut left, mut top, mut right, mut bottom) = (frame.x - dx, frame.y - dy, frame.right() + dx, frame.bottom() + dy);
    if let Some((x, y)) = target {
        let wide = frame.w / 7 + 20;
        (left, top, right, bottom) = (left.min(x - wide), top.min(y - 4), right.max(x + wide), bottom.max(y + 4));
    }
    // Never on the next screen, but always all of the window itself.
    let (left, top) = (left.max(monitor.x.min(frame.x)), top.max(monitor.y.min(frame.y)));
    let (right, bottom) = (right.min(monitor.right().max(frame.right())), bottom.min(monitor.bottom().max(frame.bottom())));
    RectI::new(left, top, (right - left).max(1), (bottom - top).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: RectI = RectI::new(0, 0, 1920, 1080);

    #[test]
    fn the_room_stays_on_the_screen_and_holds_window_and_target() {
        let window = RectI::new(100, 100, 800, 600);
        let r = room(window, SCREEN, 0.5, None);
        assert_eq!((r.x, r.y), (0, 0));
        assert!(r.right() >= 1300 && r.bottom() <= 1080);
        let r = room(window, SCREEN, 0.0, Some((1500, 1060)));
        assert!(r.contains(1500, 1060) && r.contains(100, 100));
        let half_out = RectI::new(-300, 900, 800, 600);
        let r = room(half_out, SCREEN, 1.0, None);
        assert!(r.x <= -300 && r.bottom() >= 1500);
    }

    #[test]
    fn the_numbers_line_up_with_the_shader() {
        assert_eq!(size_of::<Constants>() % 16, 0);
        assert_eq!(std::mem::offset_of!(Constants, colors), 64);
    }

    #[test]
    fn every_effect_compiles() {
        for level in [s!("ps_5_0"), s!("ps_4_0")] {
            for e in winthemr_theme::builtin::moves() {
                if let Err(error) = compile_cached(&e.program(), level) { panic!("{}: {error:#}", e.id); }
            }
        }
    }
}
