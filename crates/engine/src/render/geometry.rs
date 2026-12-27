//! Plain rectangles. `RectF` is in DIPs, `RectI` in physical screen pixels.
use windows::Win32::{Foundation::RECT, Graphics::Direct2D::Common::D2D_RECT_F};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectF { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self { Self { x, y, w, h } }
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    pub fn center(&self) -> (f32, f32) { (self.x + self.w / 2.0, self.y + self.h / 2.0) }
    pub fn contains(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.right() && y < self.bottom() }
    pub fn inflate(&self, by: f32) -> Self { Self::new(self.x - by, self.y - by, self.w + by * 2.0, self.h + by * 2.0) }
    pub fn offset(&self, x: f32, y: f32) -> Self { Self::new(self.x + x, self.y + y, self.w, self.h) }
    pub fn union(&self, o: &Self) -> Self {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Self::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    pub fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() } }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct RectI { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

impl RectI {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self { Self { x, y, w, h } }
    pub fn right(&self) -> i32 { self.x + self.w }
    pub fn bottom(&self) -> i32 { self.y + self.h }
    pub fn contains(&self, x: i32, y: i32) -> bool { x >= self.x && y >= self.y && x < self.right() && y < self.bottom() }
    /// The same area measured in DIPs.
    pub fn to_dips(self, scale: f32) -> RectF {
        RectF::new(self.x as f32 / scale, self.y as f32 / scale, self.w as f32 / scale, self.h as f32 / scale)
    }
}
impl From<RECT> for RectI {
    fn from(r: RECT) -> Self { Self::new(r.left, r.top, r.right - r.left, r.bottom - r.top) }
}
impl From<RectI> for RECT {
    fn from(r: RectI) -> Self { RECT { left: r.x, top: r.y, right: r.right(), bottom: r.bottom() } }
}

/// Where a picture of `size` goes inside `area`. `Tile` is the caller's job.
pub fn fit(size: (f32, f32), area: RectF, fit: winthemr_theme::Fit) -> RectF {
    use winthemr_theme::Fit::*;
    let (w, h) = (size.0.max(1.0), size.1.max(1.0));
    let k = match fit {
        Stretch => return area,
        Center | Tile => 1.0,
        Cover => (area.w / w).max(area.h / h),
        Contain => (area.w / w).min(area.h / h),
    };
    RectF::new(area.x + (area.w - w * k) / 2.0, area.y + (area.h - h * k) / 2.0, w * k, h * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use winthemr_theme::Fit;
    #[test]
    fn cover_fills_and_contain_fits() {
        let area = RectF::new(0.0, 0.0, 200.0, 100.0);
        assert_eq!(fit((100.0, 100.0), area, Fit::Cover), RectF::new(0.0, -50.0, 200.0, 200.0));
        assert_eq!(fit((100.0, 100.0), area, Fit::Contain), RectF::new(50.0, 0.0, 100.0, 100.0));
    }
}
