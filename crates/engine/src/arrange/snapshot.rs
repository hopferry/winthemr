//! Takes a picture of another app's window. Stays in memory, is never saved,
//! and apps that forbid pictures of themselves simply give none.
use crate::render::RectI;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsHungAppWindow, IsIconic, IsWindow};

/// Also asks for what the graphics card draws, such as browsers and videos.
const RENDER_FULL_CONTENT: u32 = 2;
/// Larger pictures are halved: nobody counts pixels of something that moves.
const LARGEST: i32 = 2600;

#[derive(Debug, Clone)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Opaque BGRA, row by row.
    pub pixels: Vec<u8>,
}

/// The window as people see it. Windows adds invisible edges for the mouse to
/// what it calls the window.
pub fn frame(hwnd: HWND) -> Option<RectI> {
    let mut seen = RECT::default();
    unsafe { DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut seen).cast(), size_of::<RECT>() as u32) }.ok()?;
    let seen = RectI::from(seen);
    (seen.w > 0 && seen.h > 0).then_some(seen)
}

pub fn outer(hwnd: HWND) -> Option<RectI> {
    let mut all = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut all) }.ok()?;
    Some(all.into())
}

/// Answers on another thread, because a busy app may let us wait. It looks again
/// a few times when the app has not drawn anything yet.
pub fn take(hwnd: isize, first: Duration, tries: u32, answer: impl FnOnce(Option<Picture>) + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(first);
        let window = || HWND(hwnd as *mut _);
        let mut picture = None;
        for i in 0..tries.max(1) {
            if i > 0 { std::thread::sleep(Duration::from_millis(45)); }
            if !unsafe { IsWindow(Some(window())) }.as_bool() { break; }
            picture = capture(window());
            if picture.is_some() { break; }
        }
        answer(picture);
    });
}

fn capture(hwnd: HWND) -> Option<Picture> {
    if unsafe { IsHungAppWindow(hwnd).as_bool() || IsIconic(hwnd).as_bool() } { return None; }
    let (all, seen) = (outer(hwnd)?, frame(hwnd)?);
    if all.w <= 0 || all.h <= 0 || all.w > 16_384 || all.h > 16_384 { return None; }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: all.w, biHeight: -all.h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
        ..Default::default()
    };
    unsafe {
        let dc = CreateCompatibleDC(None);
        let mut bits = std::ptr::null_mut();
        let picture = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok().filter(|_| !bits.is_null()).and_then(|bitmap| {
            let old = SelectObject(dc, bitmap.into());
            let drawn = PrintWindow(hwnd, dc, PRINT_WINDOW_FLAGS(RENDER_FULL_CONTENT)).as_bool();
            let _ = GdiFlush();
            let result = if drawn { cut_out(std::slice::from_raw_parts(bits.cast(), (all.w * all.h * 4) as usize), all, seen) } else { None };
            SelectObject(dc, old);
            let _ = DeleteObject(bitmap.into());
            result
        });
        let _ = DeleteDC(dc);
        picture
    }
}

/// Only what people see, opaque; `None` when there is nothing in it yet.
fn cut_out(all: &[u8], outer: RectI, seen: RectI) -> Option<Picture> {
    let (left, top) = ((seen.x - outer.x).clamp(0, outer.w), (seen.y - outer.y).clamp(0, outer.h));
    let (w, h) = (seen.w.min(outer.w - left), seen.h.min(outer.h - top));
    let step = if w.max(h) > LARGEST { 2 } else { 1 };
    let (width, height) = ((w / step) as usize, (h / step) as usize);
    if width == 0 || height == 0 { return None; }
    let mut pixels = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let row = ((top as usize + y * step as usize) * outer.w as usize + left as usize) * 4;
        for x in 0..width {
            let at = row + x * step as usize * 4;
            pixels.extend_from_slice(&[all[at], all[at + 1], all[at + 2], 255]);
        }
    }
    // Before an app draws, its window is black all over.
    let blank = pixels.chunks_exact(4).all(|p| p[0] < 4 && p[1] < 4 && p[2] < 4);
    (!blank).then_some(Picture { width: width as u32, height: height as u32, pixels })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_what_is_seen_and_drops_the_invisible_edges() {
        // 4 x 3 with a one pixel edge left, right and below.
        let mut all = vec![0u8; 4 * 3 * 4];
        for y in 0..2 { for x in 1..3 { all[(y * 4 + x) * 4..][..4].copy_from_slice(&[10 + x as u8, 20 + y as u8, 30, 0]); } }
        let (outer, seen) = (RectI::new(100, 50, 4, 3), RectI::new(101, 50, 2, 2));
        let p = cut_out(&all, outer, seen).unwrap();
        assert_eq!((p.width, p.height), (2, 2));
        assert_eq!(p.pixels, [11, 20, 30, 255, 12, 20, 30, 255, 11, 21, 30, 255, 12, 21, 30, 255]);
        assert!(cut_out(&[0; 48], outer, seen).is_none(), "nothing drawn yet");
    }
}
