//! Vector cursor sets. The format is described in content/cursors/README.md.
//!
//! `CursorArt::draw` does all the thinking (paths, colours, animation), so the
//! system crate only has to fill and stroke the shapes it gets back.
use crate::Rgba;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Every cursor Windows lets a user replace.
pub const ROLES: [&str; 15] = ["Arrow", "Hand", "IBeam", "Wait", "AppStarting", "Cross", "SizeNS", "SizeWE",
    "SizeNWSE", "SizeNESW", "SizeAll", "No", "Help", "UpArrow", "NWPen"];
/// Cursors are drawn on a square of this size, then scaled.
pub const CANVAS: f32 = 32.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CursorArt {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Colours used when the theme does not choose its own.
    pub fill: String,
    pub outline: String,
    pub accent: String,
    pub roles: BTreeMap<String, RoleArt>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RoleArt {
    /// The pixel that clicks, on the 32 x 32 canvas.
    pub hotspot: [f32; 2],
    /// More than 1 makes an animated cursor.
    pub frames: u32,
    /// Milliseconds per frame.
    pub ms: u32,
    /// Turns the whole drawing around the middle, in degrees.
    pub rotate: f32,
    pub shapes: Vec<Shape>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Shape {
    /// SVG path data: M L H V C S Q T Z, absolute or relative.
    pub d: Option<String>,
    /// `[x, y, radius]`
    pub circle: Option<[f32; 3]>,
    /// `fill`, `outline`, `accent`, or a fixed `#RRGGBB(AA)`.
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub width: f32,
    /// Turns this shape around `origin`, in degrees.
    pub rotate: f32,
    pub origin: Option<[f32; 2]>,
    pub opacity: Option<f32>,
    pub animate: Option<Motion>,
}

/// One loop over all frames, always seamless.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Motion {
    /// Degrees turned per loop, at an even speed.
    pub spin: f32,
    /// These go from the normal look to this value and back.
    pub scale: Option<f32>,
    pub shift: Option<[f32; 2]>,
    pub opacity: Option<f32>,
    /// 0..1: starts later in the loop.
    pub phase: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment { Move([f32; 2]), Line([f32; 2]), Cubic([f32; 2], [f32; 2], [f32; 2]), Close }

/// A shape ready to paint. Fill first (non-zero), then stroke with round caps
/// and joins, centred on the path.
#[derive(Debug, Clone, PartialEq)]
pub struct Painted { pub path: Vec<Segment>, pub fill: Option<Rgba>, pub stroke: Option<(Rgba, f32)> }

#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    pub hotspot: [f32; 2],
    pub ms: u32,
    /// Shapes per frame, bottom first, in 32 x 32 units.
    pub frames: Vec<Vec<Painted>>,
}

/// Colours for one drawing; `None` keeps the set's own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Inks { pub fill: Option<Rgba>, pub outline: Option<Rgba>, pub accent: Option<Rgba> }

impl CursorArt {
    /// `None` when the set does not draw this role.
    pub fn draw(&self, role: &str, inks: Inks) -> Option<Drawing> {
        let art = self.roles.get(role)?;
        let count = art.frames.clamp(1, 60);
        let middle = [CANVAS / 2.0; 2];
        let frames = (0..count).map(|frame| {
            let time = frame as f32 / count as f32;
            art.shapes.iter().filter_map(|shape| self.paint(shape, time, inks)).map(|mut painted| {
                transform(&mut painted.path, |p| turn(p, middle, art.rotate));
                painted
            }).collect()
        }).collect();
        Some(Drawing { hotspot: turn(art.hotspot, middle, art.rotate), ms: art.ms.max(16), frames })
    }

    fn color(&self, name: &str, inks: Inks) -> Option<Rgba> {
        let own = |ink: Option<Rgba>, default: &str| ink.or_else(|| Rgba::parse(default));
        match name {
            "fill" => own(inks.fill, &self.fill),
            "outline" => own(inks.outline, &self.outline),
            "accent" => own(inks.accent, &self.accent),
            fixed => Rgba::parse(fixed),
        }
    }

    fn paint(&self, shape: &Shape, time: f32, inks: Inks) -> Option<Painted> {
        let mut path = match (&shape.d, shape.circle) {
            (Some(d), _) => parse_path(d)?,
            (None, Some([x, y, r])) => circle(x, y, r),
            _ => return None,
        };
        let origin = shape.origin.or(shape.circle.map(|c| [c[0], c[1]])).unwrap_or([CANVAS / 2.0; 2]);
        let (mut angle, mut scale, mut shift, mut opacity) = (shape.rotate, 1.0, [0.0; 2], shape.opacity.unwrap_or(1.0));
        if let Some(motion) = &shape.animate {
            let t = (time + motion.phase).fract();
            let swing = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
            angle += motion.spin * t;
            scale += (motion.scale.unwrap_or(1.0) - 1.0) * swing;
            shift = motion.shift.unwrap_or_default().map(|s| s * swing);
            opacity += (motion.opacity.unwrap_or(opacity) - opacity) * swing;
        }
        transform(&mut path, |p| {
            let grown = [origin[0] + (p[0] - origin[0]) * scale, origin[1] + (p[1] - origin[1]) * scale];
            let turned = turn(grown, origin, angle);
            [turned[0] + shift[0], turned[1] + shift[1]]
        });
        let ink = |name: &Option<String>| self.color(name.as_deref()?, inks)
            .map(|c| Rgba { a: (f32::from(c.a) * opacity.clamp(0.0, 1.0)).round() as u8, ..c });
        Some(Painted { path, fill: ink(&shape.fill), stroke: ink(&shape.stroke).map(|c| (c, shape.width * scale)) })
    }
}

fn turn(p: [f32; 2], around: [f32; 2], degrees: f32) -> [f32; 2] {
    if degrees == 0.0 { return p; }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (x, y) = (p[0] - around[0], p[1] - around[1]);
    [around[0] + x * cos - y * sin, around[1] + x * sin + y * cos]
}

fn transform(path: &mut [Segment], f: impl Fn([f32; 2]) -> [f32; 2]) {
    for segment in path {
        *segment = match *segment {
            Segment::Move(p) => Segment::Move(f(p)),
            Segment::Line(p) => Segment::Line(f(p)),
            Segment::Cubic(a, b, c) => Segment::Cubic(f(a), f(b), f(c)),
            Segment::Close => Segment::Close,
        };
    }
}

fn circle(x: f32, y: f32, r: f32) -> Vec<Segment> {
    // The usual four-arc approximation of a circle.
    let k = r * 0.552_284_8;
    let arc = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| Segment::Cubic([x + a[0], y + a[1]], [x + b[0], y + b[1]], [x + c[0], y + c[1]]);
    vec![Segment::Move([x + r, y]), arc([r, k], [k, r], [0.0, r]), arc([-k, r], [-r, k], [-r, 0.0]),
        arc([-r, -k], [-k, -r], [0.0, -r]), arc([k, -r], [r, -k], [r, 0.0]), Segment::Close]
}

/// Reads SVG path data. Arcs (`A`) are not part of the format; use `circle`.
pub fn parse_path(d: &str) -> Option<Vec<Segment>> {
    let mut out = Vec::new();
    let mut words = PathWords(d);
    let (mut at, mut start, mut control) = ([0.0f32; 2], [0.0f32; 2], None::<(char, [f32; 2])>);
    let mut command = words.letter()?;
    if !command.eq_ignore_ascii_case(&'M') { return None; }
    loop {
        let relative = command.is_ascii_lowercase();
        let base = if relative { at } else { [0.0; 2] };
        let kind = command.to_ascii_uppercase();
        let mirrored = |family: char| match control { Some((f, c)) if f == family => [2.0 * at[0] - c[0], 2.0 * at[1] - c[1]], _ => at };
        let (smooth_c, smooth_q) = (mirrored('C'), mirrored('Q'));
        let mut next_control = None;
        let mut point = || Some([words.number()? + base[0], words.number()? + base[1]]);
        match kind {
            'M' => { at = point()?; start = at; out.push(Segment::Move(at)); }
            'L' => { at = point()?; out.push(Segment::Line(at)); }
            'H' => { at[0] = words.number()? + base[0]; out.push(Segment::Line(at)); }
            'V' => { at[1] = words.number()? + base[1]; out.push(Segment::Line(at)); }
            'C' | 'S' => {
                let a = if kind == 'C' { point()? } else { smooth_c };
                let (b, end) = (point()?, point()?);
                out.push(Segment::Cubic(a, b, end));
                next_control = Some(('C', b));
                at = end;
            }
            'Q' | 'T' => {
                let q = if kind == 'Q' { point()? } else { smooth_q };
                let end = point()?;
                let toward = |from: [f32; 2]| [from[0] + (q[0] - from[0]) * 2.0 / 3.0, from[1] + (q[1] - from[1]) * 2.0 / 3.0];
                out.push(Segment::Cubic(toward(at), toward(end), end));
                next_control = Some(('Q', q));
                at = end;
            }
            'Z' => { at = start; out.push(Segment::Close); }
            _ => return None,
        }
        control = next_control;
        // A number straight after a command repeats it; after M it means L.
        match words.letter() {
            Some(letter) => command = letter,
            None if words.is_done() => return Some(out),
            None => match command { 'M' => command = 'L', 'm' => command = 'l', 'Z' | 'z' => return None, _ => {} },
        }
    }
}

struct PathWords<'a>(&'a str);
impl PathWords<'_> {
    fn skip(&mut self) { self.0 = self.0.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ','); }
    fn is_done(&mut self) -> bool { self.skip(); self.0.is_empty() }
    fn letter(&mut self) -> Option<char> {
        self.skip();
        let first = self.0.chars().next().filter(char::is_ascii_alphabetic)?;
        self.0 = &self.0[1..];
        Some(first)
    }
    fn number(&mut self) -> Option<f32> {
        self.skip();
        let mut seen_dot = false;
        let end = self.0.char_indices().find(|&(i, c)| match c {
            '0'..='9' => false,
            '-' | '+' => i > 0,
            '.' => std::mem::replace(&mut seen_dot, true),
            _ => true,
        }).map_or(self.0.len(), |(i, _)| i);
        let value: f32 = self.0[..end].parse().ok()?;
        self.0 = &self.0[end..];
        value.is_finite().then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_absolute_relative_and_repeated() {
        let absolute = parse_path("M1 2 L4 6 H8 V1 Z").unwrap();
        assert_eq!(parse_path("m1,2 3,4 h4v-5z").unwrap(), absolute);
        assert_eq!(parse_path("M0 0Q3 3 6 0").unwrap()[1], Segment::Cubic([2.0, 2.0], [4.0, 2.0], [6.0, 0.0]));
        assert_eq!(parse_path("M.5.5-1-1").unwrap()[1], Segment::Line([-1.0, -1.0]));
        for bad in ["", "L1 1", "M1", "M1 1 A1 1 0 0 0 2 2", "M1 1 Z 3", "M1 1 é"] { assert!(parse_path(bad).is_none(), "{bad}"); }
    }

    #[test]
    fn colours_and_motion_are_applied() {
        let shape = Shape { circle: Some([16.0, 4.0, 2.0]), origin: Some([16.0, 16.0]), fill: Some("accent".into()),
            animate: Some(Motion { spin: 360.0, ..Default::default() }), ..Default::default() };
        let role = RoleArt { frames: 4, ms: 50, shapes: vec![shape], hotspot: [16.0, 16.0], ..Default::default() };
        let art = CursorArt { accent: "#102030".into(), roles: [("Wait".to_string(), role)].into(), ..Default::default() };
        let drawing = art.draw("Wait", Inks::default()).unwrap();
        assert_eq!(drawing.frames.len(), 4);
        assert_eq!(drawing.frames[0][0].fill.unwrap().to_hex(), "#102030FF");
        // A quarter turn moves the dot from the top to the right.
        let Segment::Move(p) = drawing.frames[1][0].path[0] else { panic!() };
        assert!((p[0] - 28.0).abs() < 0.01 && (p[1] - 18.0).abs() < 0.01, "{p:?}");
        assert!(art.draw("Hand", Inks::default()).is_none());
    }
}
