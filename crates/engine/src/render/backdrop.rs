//! Small copies of what the desktop looks like, so `Fill::Glass` can blur the
//! wallpaper without asking Windows to blur the screen.
use super::{gfx::full_rect, Gfx, RectI};
use anyhow::Result;
use std::{cell::{Cell, RefCell}, collections::HashMap};
use windows::{core::Interface, Win32::Graphics::Direct2D::{Common::*, *}};

/// The copies are this many times smaller than the screen.
pub const SHRINK: u32 = 8;

struct Backdrop { area: RectI, image: ID2D1Bitmap1, blurred: HashMap<u32, ID2D1Bitmap1> }

#[derive(Default)]
pub struct Backdrops { list: RefCell<Vec<Backdrop>>, version: Cell<u64> }

impl Backdrops {
    /// Called by the wallpaper after it drew something new on `area`.
    pub fn set(&self, area: RectI, image: ID2D1Bitmap1) {
        let mut list = self.list.borrow_mut();
        list.retain(|b| b.area != area);
        list.push(Backdrop { area, image, blurred: HashMap::new() });
        self.version.set(self.version.get() + 1);
    }
    pub fn clear(&self) { self.list.borrow_mut().clear(); self.version.set(self.version.get() + 1); }
    /// Changes whenever glass has to be drawn again.
    pub fn version(&self) -> u64 { self.version.get() }

    /// The blurred picture behind a screen position, and the area it covers.
    pub fn blurred(&self, gfx: &Gfx, at: (i32, i32), blur_px: f32) -> Option<(ID2D1Bitmap1, RectI)> {
        let mut list = self.list.borrow_mut();
        let index = list.iter().position(|b| b.area.contains(at.0, at.1)).unwrap_or(0);
        let b = list.get_mut(index)?;
        let key = blur_px.clamp(0.0, 400.0) as u32;
        if key < SHRINK / 2 { return Some((b.image.clone(), b.area)); }
        if !b.blurred.contains_key(&key) {
            b.blurred.insert(key, blur(gfx, &b.image, key as f32 / SHRINK as f32).ok()?);
        }
        Some((b.blurred[&key].clone(), b.area))
    }
}

/// Gaussian blur into a new picture of the same size.
pub fn blur(gfx: &Gfx, source: &ID2D1Bitmap1, deviation: f32) -> Result<ID2D1Bitmap1> {
    unsafe {
        let size = source.GetPixelSize();
        let out = gfx.create_target(size.width, size.height)?;
        let effect = gfx.scratch.CreateEffect(&CLSID_D2D1GaussianBlur)?;
        effect.SetInput(0, source, true);
        set_f32(&effect, D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32, deviation)?;
        set_u32(&effect, D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32, D2D1_BORDER_MODE_HARD.0 as u32)?;
        gfx.draw_to(&out, |dc| {
            dc.DrawImage(&effect.cast::<ID2D1Image>()?, None, None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_COPY);
            Ok(())
        })?;
        Ok(out)
    }
}

/// A copy `SHRINK` times smaller, averaged so fine detail does not flicker.
pub fn shrink(gfx: &Gfx, source: &ID2D1Bitmap1) -> Result<ID2D1Bitmap1> {
    unsafe {
        let size = source.GetPixelSize();
        let out = gfx.create_target(size.width.div_ceil(SHRINK), size.height.div_ceil(SHRINK))?;
        let target = full_rect(size.width.div_ceil(SHRINK), size.height.div_ceil(SHRINK));
        gfx.draw_to(&out, |dc| {
            let to = D2D_RECT_F { left: 0.0, top: 0.0, right: target.right as f32, bottom: target.bottom as f32 };
            dc.DrawBitmap(source, Some(&to), 1.0, D2D1_INTERPOLATION_MODE_MULTI_SAMPLE_LINEAR, None, None);
            Ok(())
        })?;
        Ok(out)
    }
}

pub(super) unsafe fn set_f32(effect: &ID2D1Effect, index: u32, value: f32) -> windows::core::Result<()> {
    unsafe { effect.SetValue(index, D2D1_PROPERTY_TYPE_FLOAT, &value.to_ne_bytes()) }
}
pub(super) unsafe fn set_u32(effect: &ID2D1Effect, index: u32, value: u32) -> windows::core::Result<()> {
    unsafe { effect.SetValue(index, D2D1_PROPERTY_TYPE_ENUM, &value.to_ne_bytes()) }
}

impl Gfx {
    /// Clears an offscreen picture and draws into it, in pixels.
    pub fn draw_to(&self, target: &ID2D1Bitmap1, draw: impl FnOnce(&ID2D1DeviceContext) -> Result<()>) -> Result<()> {
        unsafe {
            let dc = self.d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetTarget(target);
            dc.SetDpi(96.0, 96.0);
            dc.BeginDraw();
            dc.Clear(None);
            let drawn = draw(&dc);
            let ended = dc.EndDraw(None, None);
            dc.SetTarget(None);
            drawn?;
            if let Err(e) = ended { let e = e.into(); self.note_error(&e); return Err(e); }
            Ok(())
        }
    }
}
