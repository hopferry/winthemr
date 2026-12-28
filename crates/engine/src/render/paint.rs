//! Drawing in DIPs with theme colours. Get a `Painter` from
//! `SurfaceWindow::paint` or `Painter::offscreen`.
use super::{backdrop::{set_f32, set_u32}, geometry::fit, image::Picture, text, theme::with_alpha, Gfx, RectF, ThemeCtx};
use anyhow::Result;
use std::cell::Cell;
use windows::{
    core::Interface,
    Win32::Graphics::Direct2D::{Common::*, *},
};
use windows_numerics::{Matrix3x2, Vector2};
use winthemr_theme::{Fill, Fit, Shadow, Stroke, TextStyle};

pub use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F as ColorF;

#[derive(Clone)]
pub enum Shape { Rect(RectF), Round(RectF, f32), Ellipse(RectF), Path(ID2D1Geometry, RectF) }

impl Shape {
    pub fn bounds(&self) -> RectF { match self { Self::Rect(r) | Self::Round(r, _) | Self::Ellipse(r) | Self::Path(_, r) => *r } }
}

/// All coordinates are DIPs. Errors inside drawing calls are left to the end
/// of the frame, which is how Direct2D reports them anyway.
pub struct Painter<'a> {
    pub dc: ID2D1DeviceContext,
    pub gfx: &'a Gfx,
    pub theme: &'a ThemeCtx,
    /// Pixels per DIP.
    pub scale: f32,
    /// Screen position, in pixels, of this surface's top left corner.
    pub origin: (i32, i32),
    base: Matrix3x2,
    current: Cell<Matrix3x2>,
}

impl<'a> Painter<'a> {
    pub(super) fn new(dc: ID2D1DeviceContext, gfx: &'a Gfx, theme: &'a ThemeCtx, scale: f32, origin: (i32, i32), base: Matrix3x2) -> Self {
        let p = Self { dc, gfx, theme, scale, origin, base, current: Cell::new(Matrix3x2::identity()) };
        unsafe {
            p.dc.SetDpi(96.0 * scale, 96.0 * scale);
            // ClearType needs an opaque background, which these surfaces do not have.
            p.dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        p.set_transform(p.current.get());
        p
    }

    /// Draws into an offscreen picture. `origin` tells glass where it is on screen.
    pub fn offscreen(gfx: &'a Gfx, theme: &'a ThemeCtx, target: &ID2D1Bitmap1, scale: f32, origin: (i32, i32), draw: impl FnOnce(&Painter)) -> Result<()> {
        gfx.draw_to(target, |dc| { draw(&Painter::new(dc.clone(), gfx, theme, scale, origin, Matrix3x2::identity())); Ok(()) })
    }

    fn set_transform(&self, m: Matrix3x2) {
        self.current.set(m);
        unsafe { self.dc.SetTransform(&(m * self.base)); }
    }

    pub fn with_transform(&self, m: Matrix3x2, draw: impl FnOnce(&Self)) {
        let before = self.current.get();
        self.set_transform(m * before);
        draw(self);
        self.set_transform(before);
    }
    /// Rotates (degrees) and scales around a point.
    pub fn with_spin(&self, center: (f32, f32), degrees: f32, scale: f32, draw: impl FnOnce(&Self)) {
        if degrees == 0.0 && scale == 1.0 { return draw(self); }
        let c = Vector2 { x: center.0, y: center.1 };
        self.with_transform(Matrix3x2::translation(-c.x, -c.y) * Matrix3x2::scale(scale, scale) * Matrix3x2::rotation(degrees) * Matrix3x2::translation(c.x, c.y), draw);
    }
    pub fn with_offset(&self, x: f32, y: f32, draw: impl FnOnce(&Self)) { self.with_transform(Matrix3x2::translation(x, y), draw); }

    /// Fades everything drawn inside as one picture.
    pub fn with_opacity(&self, opacity: f32, draw: impl FnOnce(&Self)) {
        if opacity >= 0.999 { return draw(self); }
        if opacity > 0.001 { self.layer(opacity, None, draw); }
    }
    pub fn with_clip(&self, shape: &Shape, draw: impl FnOnce(&Self)) {
        if let Shape::Rect(r) = shape {
            unsafe { self.dc.PushAxisAlignedClip(&r.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); }
            draw(self);
            unsafe { self.dc.PopAxisAlignedClip(); }
        } else if let Ok(geometry) = self.geometry(shape) { self.layer(1.0, Some(geometry), draw); }
    }
    fn layer(&self, opacity: f32, mask: Option<ID2D1Geometry>, draw: impl FnOnce(&Self)) {
        let all = D2D_RECT_F { left: f32::MIN, top: f32::MIN, right: f32::MAX, bottom: f32::MAX };
        let params = D2D1_LAYER_PARAMETERS1 { contentBounds: all, geometricMask: std::mem::ManuallyDrop::new(mask), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(), opacity, opacityBrush: std::mem::ManuallyDrop::new(None), layerOptions: D2D1_LAYER_OPTIONS1_NONE };
        unsafe { self.dc.PushLayer(&params, None); }
        draw(self);
        unsafe { self.dc.PopLayer(); }
        drop(std::mem::ManuallyDrop::into_inner(params.geometricMask));
    }

    /// Records drawing so an effect can use it as a picture.
    fn record(&self, draw: impl FnOnce(&Painter)) -> Result<ID2D1CommandList> {
        unsafe {
            let dc = self.gfx.d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let list = dc.CreateCommandList()?;
            dc.SetTarget(&list);
            // The list is replayed under the current transform, so undo it here;
            // `current` is kept because glass needs to know where it is.
            let mut undo = self.current.get();
            let _ = D2D1InvertMatrix(&mut undo);
            let inner = Painter::new(dc.clone(), self.gfx, self.theme, self.scale, self.origin, undo);
            dc.BeginDraw();
            inner.set_transform(self.current.get());
            draw(&inner);
            dc.EndDraw(None, None)?;
            list.Close()?;
            Ok(list)
        }
    }

    /// Draws something with a soft shadow of its own shape underneath.
    pub fn with_shadow(&self, shadow: Option<&Shadow>, draw: impl Fn(&Painter)) {
        let Some(s) = shadow else { return draw(self) };
        let color = self.theme.color(&s.color);
        if color.a > 0.0 { let _ = self.shadow_of(color, s.blur, (s.x, s.y), &draw); }
        draw(self);
    }
    /// Only the shadow, without what throws it.
    pub fn shadow_only(&self, s: &Shadow, draw: impl Fn(&Painter)) {
        let _ = self.shadow_of(self.theme.color(&s.color), s.blur, (s.x, s.y), draw);
    }
    fn shadow_of(&self, color: ColorF, blur: f32, offset: (f32, f32), draw: impl Fn(&Painter)) -> Result<()> {
        let list = self.record(|p| draw(p))?;
        unsafe {
            let effect = self.dc.CreateEffect(&CLSID_D2D1Shadow)?;
            effect.SetInput(0, &list, true);
            set_f32(&effect, D2D1_SHADOW_PROP_BLUR_STANDARD_DEVIATION.0 as u32, (blur / 2.0).clamp(0.0, 250.0))?;
            set_color(&effect, D2D1_SHADOW_PROP_COLOR.0 as u32, color)?;
            set_u32(&effect, D2D1_SHADOW_PROP_OPTIMIZATION.0 as u32, D2D1_SHADOW_OPTIMIZATION_BALANCED.0 as u32)?;
            self.dc.DrawImage(&effect.cast::<ID2D1Image>()?, Some(&Vector2 { x: offset.0, y: offset.1 }), None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
        }
        Ok(())
    }

    /// Turns the hue of everything drawn inside.
    pub fn with_hue(&self, degrees: f32, draw: impl Fn(&Painter)) {
        let turned = self.record(|p| draw(p)).and_then(|list| unsafe {
            let effect = self.dc.CreateEffect(&CLSID_D2D1HueRotation)?;
            effect.SetInput(0, &list, true);
            set_f32(&effect, D2D1_HUEROTATION_PROP_ANGLE.0 as u32, degrees.rem_euclid(360.0))?;
            self.dc.DrawImage(&effect.cast::<ID2D1Image>()?, None, None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
            Ok(())
        });
        if turned.is_err() { draw(self); }
    }

    // ---------------------------------------------------------------- shapes

    pub fn solid(&self, color: ColorF) -> Option<ID2D1Brush> { unsafe { self.dc.CreateSolidColorBrush(&color, None).ok()?.cast().ok() } }

    /// One brush whose colour can be changed between shapes; for drawing many.
    pub fn pen(&self) -> Option<ID2D1SolidColorBrush> { unsafe { self.dc.CreateSolidColorBrush(&ColorF::default(), None).ok() } }

    /// `angle` is in degrees like CSS: 0 runs up, 90 to the right, 180 down.
    pub fn linear(&self, stops: &[ColorF], angle: f32, r: RectF) -> Option<ID2D1Brush> {
        let (sin, cos) = angle.to_radians().sin_cos();
        let half = (r.w * sin.abs() + r.h * cos.abs()) / 2.0;
        let (cx, cy) = r.center();
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 { x: cx - sin * half, y: cy + cos * half }, endPoint: Vector2 { x: cx + sin * half, y: cy - cos * half } };
        unsafe { self.dc.CreateLinearGradientBrush(&props, None, &self.stops(stops)?).ok()?.cast().ok() }
    }
    pub fn radial(&self, stops: &[ColorF], r: RectF) -> Option<ID2D1Brush> {
        let (cx, cy) = r.center();
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { x: cx, y: cy }, gradientOriginOffset: Vector2::default(), radiusX: r.w.max(r.h) / 2.0, radiusY: r.w.max(r.h) / 2.0 };
        unsafe { self.dc.CreateRadialGradientBrush(&props, None, &self.stops(stops)?).ok()?.cast().ok() }
    }
    fn stops(&self, colors: &[ColorF]) -> Option<ID2D1GradientStopCollection> {
        let last = (colors.len().max(2) - 1) as f32;
        let mut stops: Vec<_> = colors.iter().enumerate().map(|(i, c)| D2D1_GRADIENT_STOP { position: i as f32 / last, color: *c }).collect();
        if stops.is_empty() { return None; }
        if stops.len() == 1 { stops.push(D2D1_GRADIENT_STOP { position: 1.0, ..stops[0] }); }
        unsafe { self.dc.cast::<ID2D1RenderTarget>().ok()?.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok() }
    }

    /// A brush for everything except glass, which needs two passes (see `fill`).
    pub fn brush(&self, fill: &Fill, bounds: RectF) -> Option<ID2D1Brush> {
        let colors = |stops: &[String]| stops.iter().map(|c| self.theme.color(c)).collect::<Vec<_>>();
        match fill {
            Fill::None => None,
            Fill::Solid { color } | Fill::Glass { tint: color, .. } => self.solid(self.theme.color(color)),
            Fill::Linear { stops, angle } => self.linear(&colors(stops), *angle, bounds),
            Fill::Radial { stops } => self.radial(&colors(stops), bounds),
            Fill::Image { asset } => {
                let Picture::Bitmap(image) = self.gfx.images.get(self.gfx, self.theme, asset, bounds.w.max(bounds.h) * self.scale)? else { return None };
                self.bitmap_brush(&image, placed(&image, fit(pixels(&image), bounds, Fit::Cover)), D2D1_EXTEND_MODE_CLAMP)
            }
        }
    }

    pub fn fill(&self, shape: &Shape, fill: &Fill) {
        if let Fill::Glass { blur, .. } = fill {
            if let Some(brush) = self.glass_brush(*blur) { self.fill_brush(shape, &brush); }
        }
        if let Some(brush) = self.brush(fill, shape.bounds()) { self.fill_brush(shape, &brush); }
    }
    pub fn fill_color(&self, shape: &Shape, color: ColorF) { if let Some(b) = self.solid(color) { self.fill_brush(shape, &b); } }

    /// The blurred desktop, lined up with the screen whatever the transform is.
    fn glass_brush(&self, blur: f32) -> Option<ID2D1Brush> {
        let (image, area) = self.gfx.backdrops.blurred(self.gfx, self.origin, blur * self.scale)?;
        unsafe {
            let size = image.GetPixelSize();
            let place = Matrix3x2 {
                m11: area.w as f32 / size.width as f32 / self.scale, m12: 0.0, m21: 0.0, m22: area.h as f32 / size.height as f32 / self.scale,
                m31: (area.x - self.origin.0) as f32 / self.scale, m32: (area.y - self.origin.1) as f32 / self.scale };
            let mut undo = self.current.get();
            if !D2D1InvertMatrix(&mut undo).as_bool() { return None; }
            self.bitmap_brush(&image, place * undo, D2D1_EXTEND_MODE_MIRROR)
        }
    }
    fn bitmap_brush(&self, image: &ID2D1Bitmap1, transform: Matrix3x2, extend: D2D1_EXTEND_MODE) -> Option<ID2D1Brush> {
        let props = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: extend, extendModeY: extend, interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR };
        let brush = D2D1_BRUSH_PROPERTIES { opacity: 1.0, transform };
        unsafe { self.dc.CreateBitmapBrush(image, Some(&props), Some(&brush)).ok()?.cast().ok() }
    }

    pub fn fill_brush(&self, shape: &Shape, brush: &ID2D1Brush) {
        unsafe {
            match shape {
                Shape::Rect(r) => self.dc.FillRectangle(&r.d2d(), brush),
                Shape::Round(r, radius) => self.dc.FillRoundedRectangle(&round(r, *radius), brush),
                Shape::Ellipse(r) => self.dc.FillEllipse(&ellipse(r), brush),
                Shape::Path(g, _) => self.dc.FillGeometry(g, brush, None),
            }
        }
    }

    /// Strokes sit inside the shape's edge, so nothing is cut off.
    pub fn stroke(&self, shape: &Shape, stroke: &Stroke) {
        if stroke.width > 0.0 { self.stroke_color(shape, self.theme.color(&stroke.color), stroke.width); }
    }
    pub fn stroke_color(&self, shape: &Shape, color: ColorF, width: f32) {
        let Some(brush) = self.solid(color) else { return };
        let half = -width / 2.0;
        unsafe {
            match shape {
                Shape::Rect(r) => self.dc.DrawRectangle(&r.inflate(half).d2d(), &brush, width, None),
                Shape::Round(r, radius) => self.dc.DrawRoundedRectangle(&round(&r.inflate(half), (radius + half).max(0.0)), &brush, width, None),
                Shape::Ellipse(r) => self.dc.DrawEllipse(&ellipse(&r.inflate(half)), &brush, width, None),
                Shape::Path(g, _) => self.dc.DrawGeometry(g, &brush, width, None),
            }
        }
    }
    pub fn line(&self, a: (f32, f32), b: (f32, f32), color: ColorF, width: f32) {
        if let Some(brush) = self.solid(color) { self.line_brush(a, b, &brush, width); }
    }
    pub fn line_brush(&self, a: (f32, f32), b: (f32, f32), brush: &ID2D1Brush, width: f32) {
        let round = self.round_caps();
        unsafe { self.dc.DrawLine(Vector2 { x: a.0, y: a.1 }, Vector2 { x: b.0, y: b.1 }, brush, width, round.as_ref()); }
    }
    pub fn round_caps(&self) -> Option<ID2D1StrokeStyle> {
        let props = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 1.0, ..Default::default() };
        unsafe { self.gfx.d2d_factory.cast::<ID2D1Factory>().ok()?.CreateStrokeStyle(&props, None).ok() }
    }

    /// Straight lines through the points.
    pub fn polyline(&self, points: &[(f32, f32)], closed: bool) -> Option<ID2D1PathGeometry> {
        let first = points.first()?;
        let rest: Vec<_> = points[1..].iter().map(|p| Vector2 { x: p.0, y: p.1 }).collect();
        unsafe {
            self.path(|sink| {
                sink.BeginFigure(Vector2 { x: first.0, y: first.1 }, if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
                sink.AddLines(&rest);
                sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            })
        }
    }
    /// Part of a circle. Angles are clockwise from the top, in degrees.
    pub fn arc(&self, center: (f32, f32), radius: f32, from: f32, sweep: f32) -> Option<ID2D1PathGeometry> {
        let sweep = sweep.clamp(-359.99, 359.99);
        let at = |deg: f32| { let (s, c) = deg.to_radians().sin_cos(); Vector2 { x: center.0 + s * radius, y: center.1 - c * radius } };
        unsafe {
            self.path(|sink| {
                sink.BeginFigure(at(from), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddArc(&D2D1_ARC_SEGMENT { point: at(from + sweep), size: D2D_SIZE_F { width: radius, height: radius }, rotationAngle: 0.0,
                    sweepDirection: if sweep >= 0.0 { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                    arcSize: if sweep.abs() > 180.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
            })
        }
    }
    pub fn path(&self, build: impl FnOnce(&ID2D1GeometrySink)) -> Option<ID2D1PathGeometry> {
        unsafe {
            let path = self.gfx.d2d_factory.cast::<ID2D1Factory>().ok()?.CreatePathGeometry().ok()?;
            let sink = path.Open().ok()?;
            build(&sink);
            sink.Close().ok()?;
            Some(path)
        }
    }
    pub fn stroke_path(&self, path: &ID2D1PathGeometry, brush: &ID2D1Brush, width: f32) {
        let round = self.round_caps();
        unsafe { self.dc.DrawGeometry(path, brush, width, round.as_ref()); }
    }
    fn geometry(&self, shape: &Shape) -> Result<ID2D1Geometry> {
        let f: ID2D1Factory = self.gfx.d2d_factory.cast()?;
        unsafe {
            Ok(match shape {
                Shape::Rect(r) => f.CreateRectangleGeometry(&r.d2d())?.cast()?,
                Shape::Round(r, radius) => f.CreateRoundedRectangleGeometry(&round(r, *radius))?.cast()?,
                Shape::Ellipse(r) => f.CreateEllipseGeometry(&ellipse(r))?.cast()?,
                Shape::Path(g, _) => g.clone(),
            })
        }
    }

    // ------------------------------------------------------------------ text

    /// One line, cut with an ellipsis when it does not fit.
    pub fn text(&self, text: &str, area: RectF, style: &TextStyle) { self.draw_text(text, area, style, false); }
    pub fn text_wrapped(&self, text: &str, area: RectF, style: &TextStyle) { self.draw_text(text, area, style, true); }

    fn draw_text(&self, text: &str, area: RectF, style: &TextStyle, wrap: bool) {
        if text.is_empty() { return; }
        let Ok(layout) = text::layout(self.gfx, self.theme, text, area.w, area.h, style, wrap) else { return };
        let draw = |p: &Painter| {
            // Gradients run over the letters, not over the whole empty box.
            let mut m = Default::default();
            let _ = unsafe { layout.GetMetrics(&mut m) };
            let ink = RectF::new(area.x + m.left, area.y + m.top, m.width.max(1.0), m.height.max(1.0));
            if let Some(brush) = p.brush(&style.fill, ink) {
                unsafe { p.dc.cast::<ID2D1RenderTarget>().unwrap().DrawTextLayout(Vector2 { x: area.x, y: area.y }, &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
            }
        };
        if style.glow > 0.0 { let _ = self.shadow_of(self.glow_color(&style.fill), style.glow, (0.0, 0.0), draw); }
        draw(self);
    }
    /// Text prepared once, for drawing the same letters many times.
    pub fn layout(&self, text: &str, width: f32, height: f32, style: &TextStyle) -> Option<windows::Win32::Graphics::DirectWrite::IDWriteTextLayout> {
        text::layout(self.gfx, self.theme, text, width, height, style, false).ok()
    }
    fn glow_color(&self, fill: &Fill) -> ColorF {
        match fill {
            Fill::Solid { color } | Fill::Glass { tint: color, .. } => self.theme.color(color),
            Fill::Linear { stops, .. } | Fill::Radial { stops } => self.theme.color(stops.first().map_or("$accent", |s| s)),
            Fill::None => self.theme.color("$accent"),
            Fill::Image { .. } => self.theme.color("$text"),
        }
    }
    /// Width and height the text needs. `max_width` wraps it.
    pub fn text_size(&self, text: &str, style: &TextStyle, max_width: Option<f32>) -> (f32, f32) {
        let mut m = Default::default();
        match text::layout(self.gfx, self.theme, text, max_width.unwrap_or(100_000.0), 100_000.0, style, max_width.is_some()) {
            Ok(l) if unsafe { l.GetMetrics(&mut m) }.is_ok() => (m.widthIncludingTrailingWhitespace, m.height),
            _ => (0.0, 0.0),
        }
    }

    /// A Segoe Fluent Icons glyph given as hex, such as "E774".
    pub fn icon(&self, glyph: &str, area: RectF, color: ColorF) {
        let Some(c) = u32::from_str_radix(glyph.trim(), 16).ok().and_then(char::from_u32) else { return };
        let style = TextStyle { font: "Segoe Fluent Icons".into(), size: area.w.min(area.h), align: "center".into(), ..Default::default() };
        let Ok(layout) = text::layout(self.gfx, self.theme, &c.to_string(), area.w, area.h, &style, false) else { return };
        if let Some(brush) = self.solid(color) {
            unsafe { self.dc.cast::<ID2D1RenderTarget>().unwrap().DrawTextLayout(Vector2 { x: area.x, y: area.y }, &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_NONE); }
        }
    }

    // --------------------------------------------------------------- pictures

    /// A theme picture. Missing pictures draw nothing.
    pub fn image(&self, asset: &str, area: RectF, how: Fit, radius: f32, tint: Option<ColorF>) -> bool {
        // Bindings give an empty name when there is no picture.
        if asset.is_empty() { return false; }
        let Some(picture) = self.gfx.images.get(self.gfx, self.theme, asset, area.w.max(area.h) * self.scale) else { return false };
        match (picture, tint) {
            (Picture::Bitmap(b), None) => self.bitmap(&b, area, how, radius, 1.0),
            (Picture::Bitmap(b), Some(t)) => self.tinted(t, |p| p.bitmap(&b, area, how, radius, 1.0)),
            (Picture::Svg(s), None) => self.svg(&s, area),
            (Picture::Svg(s), Some(t)) => self.tinted(t, |p| p.svg(&s, area)),
        }
        true
    }

    pub fn bitmap(&self, image: &ID2D1Bitmap1, area: RectF, how: Fit, radius: f32, opacity: f32) {
        let place = fit(pixels(image), area, how);
        let m = placed(image, place);
        let extend = if how == Fit::Tile { D2D1_EXTEND_MODE_WRAP } else { D2D1_EXTEND_MODE_CLAMP };
        let Some(brush) = self.bitmap_brush(image, m, extend) else { return };
        unsafe { brush.SetOpacity(opacity); }
        let (x, y) = (place.x.max(area.x), place.y.max(area.y));
        let shown = if how == Fit::Tile { area } else { RectF::new(x, y, place.right().min(area.right()) - x, place.bottom().min(area.bottom()) - y) };
        self.fill_brush(&if radius > 0.0 { Shape::Round(shown, radius) } else { Shape::Rect(shown) }, &brush);
    }

    /// One cell of a sheet of equal cells, mirrored when `flip` is set.
    pub fn cell(&self, asset: &str, (columns, rows): (u32, u32), index: u32, area: RectF, flip: bool) {
        let (columns, rows) = (columns.max(1), rows.max(1));
        let wanted = (area.w * columns as f32).max(area.h * rows as f32) * self.scale;
        let Some(Picture::Bitmap(image)) = self.gfx.images.get(self.gfx, self.theme, asset, wanted) else { return };
        let (w, h) = pixels(&image);
        let (cw, ch) = (w / columns as f32, h / rows as f32);
        let from = RectF::new(cw * (index % columns) as f32, ch * (index / columns % rows) as f32, cw, ch);
        let draw = |p: &Self| unsafe { p.dc.DrawBitmap(&image, Some(&area.d2d()), 1.0, D2D1_INTERPOLATION_MODE_LINEAR, Some(&from.d2d()), None); };
        if flip { let x = area.center().0; self.with_transform(Matrix3x2 { m11: -1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: x * 2.0, m32: 0.0 }, draw); } else { draw(self); }
    }

    fn svg(&self, svg: &ID2D1SvgDocument, area: RectF) {
        let Ok(dc) = self.dc.cast::<ID2D1DeviceContext5>() else { return };
        self.with_offset(area.x, area.y, |_| unsafe {
            let _ = svg.SetViewportSize(D2D_SIZE_F { width: area.w, height: area.h });
            dc.DrawSvgDocument(svg);
        });
    }

    /// Replaces every colour with one, keeping the transparency.
    fn tinted(&self, color: ColorF, draw: impl Fn(&Painter)) {
        let Ok(list) = self.record(|p| draw(p)) else { return };
        let _: windows::core::Result<()> = unsafe {
            (|| {
                let effect = self.dc.CreateEffect(&CLSID_D2D1ColorMatrix)?;
                effect.SetInput(0, &list, true);
                let mut m = [0f32; 20];
                m[15] = color.a;
                m[16] = color.r; m[17] = color.g; m[18] = color.b;
                let bytes: Vec<u8> = m.iter().flat_map(|v| v.to_ne_bytes()).collect();
                effect.SetValue(D2D1_COLORMATRIX_PROP_COLOR_MATRIX.0 as u32, D2D1_PROPERTY_TYPE_MATRIX_5X4, &bytes)?;
                self.dc.DrawImage(&effect.cast::<ID2D1Image>()?, None, None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
                Ok(())
            })()
        };
    }

    /// Background, border and shadow of a card in one call.
    pub fn panel(&self, area: RectF, radius: f32, fill: &Fill, border: Option<&Stroke>, shadow: Option<&Shadow>) {
        let shape = Shape::Round(area, radius);
        self.with_shadow(shadow, |p| p.fill(&shape, fill));
        if let Some(border) = border { self.stroke(&shape, border); }
    }
    pub fn faded(&self, color: &str, k: f32) -> ColorF { with_alpha(self.theme.color(color), k) }
}

fn pixels(image: &ID2D1Bitmap1) -> (f32, f32) { let s = unsafe { image.GetPixelSize() }; (s.width as f32, s.height as f32) }
/// Stretches a picture over a place.
fn placed(image: &ID2D1Bitmap1, to: RectF) -> Matrix3x2 {
    let (w, h) = pixels(image);
    Matrix3x2 { m11: to.w / w, m12: 0.0, m21: 0.0, m22: to.h / h, m31: to.x, m32: to.y }
}
fn round(r: &RectF, radius: f32) -> D2D1_ROUNDED_RECT {
    let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: radius, radiusY: radius }
}
fn ellipse(r: &RectF) -> D2D1_ELLIPSE {
    let (x, y) = r.center();
    D2D1_ELLIPSE { point: Vector2 { x: x, y: y }, radiusX: r.w / 2.0, radiusY: r.h / 2.0 }
}
unsafe fn set_color(effect: &ID2D1Effect, index: u32, c: ColorF) -> windows::core::Result<()> {
    let bytes: Vec<u8> = [c.r, c.g, c.b, c.a].iter().flat_map(|v| v.to_ne_bytes()).collect();
    unsafe { effect.SetValue(index, D2D1_PROPERTY_TYPE_VECTOR4, &bytes) }
}
