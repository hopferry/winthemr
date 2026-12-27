//! Draws one frame of a vector cursor at a pixel size.
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
use winthemr_theme::cursor::{Drawing, Painted, Segment, CANVAS};
use winthemr_theme::Rgba;

pub struct Picture {
    pub size: u32,
    /// The pixel that clicks.
    pub hotspot: [u16; 2],
    /// Straight (not premultiplied) alpha, top row first.
    pub rgba: Vec<u8>,
}

pub fn render(drawing: &Drawing, frame: usize, size: u32) -> Option<Picture> {
    let mut pixmap = Pixmap::new(size, size)?;
    let scale = size as f32 / CANVAS;
    for shape in drawing.frames.get(frame)? {
        paint(&mut pixmap, shape, Transform::from_scale(scale, scale));
    }
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    let last = (size - 1) as f32;
    let hotspot = drawing.hotspot.map(|v| (v * scale).floor().clamp(0.0, last) as u16);
    Some(Picture { size, hotspot, rgba })
}

fn paint(pixmap: &mut Pixmap, shape: &Painted, transform: Transform) {
    let mut builder = PathBuilder::new();
    for segment in &shape.path {
        match *segment {
            Segment::Move([x, y]) => builder.move_to(x, y),
            Segment::Line([x, y]) => builder.line_to(x, y),
            Segment::Cubic(a, b, c) => builder.cubic_to(a[0], a[1], b[0], b[1], c[0], c[1]),
            Segment::Close => builder.close(),
        }
    }
    let Some(path) = builder.finish() else { return };
    if let Some(color) = shape.fill {
        pixmap.fill_path(&path, &solid(color), FillRule::Winding, transform, None);
    }
    if let Some((color, width)) = shape.stroke {
        let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        pixmap.stroke_path(&path, &solid(color), &stroke, transform, None);
    }
}

fn solid(c: Rgba) -> Paint<'static> {
    let mut paint = Paint { anti_alias: true, ..Default::default() };
    paint.set_color(Color::from_rgba8(c.r, c.g, c.b, c.a));
    paint
}
