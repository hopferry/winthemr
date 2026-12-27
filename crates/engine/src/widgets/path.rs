//! Reads SVG path data (`M L H V C S Q Z`, upper and lower case) into Direct2D
//! geometry. The built-in creatures are written this way.
use crate::render::Painter;
use windows::Win32::Graphics::Direct2D::{Common::*, ID2D1GeometrySink, ID2D1PathGeometry, D2D1_QUADRATIC_BEZIER_SEGMENT};
use windows_numerics::Vector2;

pub fn build(p: &Painter, data: &str, filled: bool) -> Option<ID2D1PathGeometry> { p.path(|sink| trace(sink, data, filled)) }

fn trace(sink: &ID2D1GeometrySink, data: &str, filled: bool) {
    let mut pen = Pen { sink, at: (0.0, 0.0), start: (0.0, 0.0), last: None, open: false, filled };
    for (command, numbers) in commands(data) { pen.run(command, &numbers); }
    pen.end(false);
}

/// Splits `M8 9L-2.5 3` into commands and their numbers.
fn commands(data: &str) -> Vec<(char, Vec<f32>)> {
    let mut out: Vec<(char, Vec<f32>)> = vec![];
    let mut number = String::new();
    let mut finish = |number: &mut String, out: &mut Vec<(char, Vec<f32>)>| {
        if let (Ok(n), Some(last)) = (number.parse(), out.last_mut()) { last.1.push(n); }
        number.clear();
    };
    for c in data.chars() {
        match c {
            '0'..='9' | '.' => number.push(c),
            '-' => { finish(&mut number, &mut out); number.push(c); }
            _ => { finish(&mut number, &mut out); if c.is_ascii_alphabetic() { out.push((c, vec![])); } }
        }
    }
    finish(&mut number, &mut out);
    out
}

struct Pen<'a> { sink: &'a ID2D1GeometrySink, at: (f32, f32), start: (f32, f32), last: Option<(f32, f32)>, open: bool, filled: bool }

impl Pen<'_> {
    fn end(&mut self, close: bool) {
        if std::mem::take(&mut self.open) { unsafe { self.sink.EndFigure(if close { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN }); } }
    }
    fn begin(&mut self) {
        if !std::mem::replace(&mut self.open, true) { unsafe { self.sink.BeginFigure(v(self.at), if self.filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW }); } }
    }
    fn run(&mut self, command: char, n: &[f32]) {
        let from = |at: (f32, f32), x: f32, y: f32| if command.is_ascii_lowercase() { (at.0 + x, at.1 + y) } else { (x, y) };
        match command.to_ascii_uppercase() {
            'M' => for (i, p) in n.chunks_exact(2).enumerate() {
                if i == 0 { self.end(false); self.at = from(self.at, p[0], p[1]); self.start = self.at; } else { self.line(from(self.at, p[0], p[1])); }
            },
            'L' => for p in n.chunks_exact(2) { self.line(from(self.at, p[0], p[1])); },
            'H' => for x in n { let to = (from(self.at, *x, 0.0).0, self.at.1); self.line(to); },
            'V' => for y in n { let to = (self.at.0, from(self.at, 0.0, *y).1); self.line(to); },
            'C' => for p in n.chunks_exact(6) { self.cubic(from(self.at, p[0], p[1]), from(self.at, p[2], p[3]), from(self.at, p[4], p[5])); },
            'S' => for p in n.chunks_exact(4) {
                // Mirrors the control point of the curve before it.
                let first = self.last.map_or(self.at, |l| (self.at.0 * 2.0 - l.0, self.at.1 * 2.0 - l.1));
                self.cubic(first, from(self.at, p[0], p[1]), from(self.at, p[2], p[3]));
            },
            'Q' => for p in n.chunks_exact(4) {
                let (c, to) = (from(self.at, p[0], p[1]), from(self.at, p[2], p[3]));
                self.begin();
                unsafe { self.sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: v(c), point2: v(to) }); }
                self.at = to;
            },
            'Z' => { self.end(true); self.at = self.start; }
            _ => {}
        }
        if !matches!(command, 'C' | 'c' | 'S' | 's') { self.last = None; }
    }
    fn line(&mut self, to: (f32, f32)) { self.begin(); unsafe { self.sink.AddLine(v(to)); } self.at = to; }
    fn cubic(&mut self, a: (f32, f32), b: (f32, f32), to: (f32, f32)) {
        self.begin();
        unsafe { self.sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(a), point2: v(b), point3: v(to) }); }
        (self.at, self.last) = (to, Some(b));
    }
}
fn v(p: (f32, f32)) -> Vector2 { Vector2 { x: p.0, y: p.1 } }

#[cfg(test)]
mod tests {
    use super::commands;
    #[test]
    fn splits_numbers_that_touch() {
        assert_eq!(commands("M8 9L-2.5-3q1 2 3 4Z"), [('M', vec![8.0, 9.0]), ('L', vec![-2.5, -3.0]), ('q', vec![1.0, 2.0, 3.0, 4.0]), ('Z', vec![])]);
    }
}
