//! How the dock looks. Everything is measured along the dock and across it
//! (0 = the screen edge), so all four edges share one description.
use super::items::{Art, Item};
use super::layout::Slot;
use crate::apps::{Icon, Icons};
use crate::render::{mix, with_alpha, ColorF, Painter, RectF, RectI, Shape, ThemeCtx};
use winthemr_theme::{Dock, Fill, Fit, Shadow, TextStyle};

pub const SEPARATOR: f32 = 2.0;
const LABEL: f32 = 30.0;
const LABEL_GAP: f32 = 10.0;
/// Space beside a vertical dock for labels, and beyond both ends for them.
const LABEL_WIDTH: f32 = 220.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edge { #[default] Bottom, Top, Left, Right }

impl Edge {
    pub fn parse(edge: &str) -> Self {
        match edge { "top" => Self::Top, "left" => Self::Left, "right" => Self::Right, _ => Self::Bottom }
    }
    pub fn is_vertical(self) -> bool { matches!(self, Self::Left | Self::Right) }
}

/// Sizes in DIPs, after making everything fit on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Geometry {
    pub edge: Edge,
    pub icon: f32,
    pub spacing: f32,
    pub padding: f32,
    pub margin: f32,
    pub magnify: f32,
    /// Window size along and across.
    pub length: f32,
    pub depth: f32,
}

impl Geometry {
    /// `rest` gives the length of the row for an icon size and spacing, and
    /// `longest` its length when magnified.
    pub fn new(dock: &Dock, screen_length: f32, calm: bool, row: impl Fn(f32, f32, f32) -> (f32, f32)) -> Self {
        let edge = Edge::parse(&dock.edge);
        let magnify = if calm { 1.0 } else { dock.magnify.clamp(1.0, 2.5) };
        let (padding, margin) = (dock.padding.clamp(0.0, 40.0), dock.margin.clamp(0.0, 80.0));
        let (mut icon, mut spacing) = (dock.icon_size.clamp(16.0, 128.0), dock.spacing.clamp(0.0, 40.0));
        let room = screen_length - 2.0 * padding - 24.0;
        for _ in 0..3 {
            let (rest, _) = row(icon, spacing, magnify);
            let k = room / rest.max(1.0);
            if k < 1.0 { (icon, spacing) = ((icon * k).max(12.0), spacing * k); }
        }
        let labels = if !dock.labels { 8.0 } else if edge.is_vertical() { LABEL_WIDTH } else { LABEL + LABEL_GAP };
        let (_, longest) = row(icon, spacing, magnify);
        Self { edge, icon, spacing, padding, margin, magnify,
            length: (longest + 2.0 * padding + LABEL_WIDTH).min(screen_length),
            depth: margin + 2.0 * padding + icon * magnify + labels }
    }

    /// Screen edge to the inner side of the resting dock.
    pub fn thickness(&self) -> f32 { self.margin + 2.0 * self.padding + self.icon }

    pub fn size(&self) -> (f32, f32) {
        if self.edge.is_vertical() { (self.depth, self.length) } else { (self.length, self.depth) }
    }

    /// A rectangle in window DIPs from its place along and across the dock.
    pub fn rect(&self, along: f32, length: f32, across: f32, depth: f32) -> RectF {
        match self.edge {
            Edge::Bottom => RectF::new(along, self.depth - across - depth, length, depth),
            Edge::Top => RectF::new(along, across, length, depth),
            Edge::Left => RectF::new(across, along, depth, length),
            Edge::Right => RectF::new(self.depth - across - depth, along, depth, length),
        }
    }

    /// The other way round: a window position as (along, across).
    pub fn locate(&self, x: f32, y: f32) -> (f32, f32) {
        match self.edge {
            Edge::Bottom => (x, self.depth - y),
            Edge::Top => (x, y),
            Edge::Left => (y, x),
            Edge::Right => (y, self.depth - x),
        }
    }

    /// Where the window goes on screen. `strip` is the space the dock sits in.
    pub fn place(&self, strip: RectI, scale: f32) -> RectI {
        let (w, h) = self.size();
        let (w, h) = ((w * scale).round() as i32, (h * scale).round() as i32);
        let (cx, cy) = (strip.x + (strip.w - w) / 2, strip.y + (strip.h - h) / 2);
        match self.edge {
            Edge::Bottom => RectI::new(cx, strip.bottom() - h, w, h),
            Edge::Top => RectI::new(cx, strip.y, w, h),
            Edge::Left => RectI::new(strip.x, cy, w, h),
            Edge::Right => RectI::new(strip.right() - w, cy, w, h),
        }
    }

    /// How far to move the picture, in DIPs, to slide the dock off screen.
    pub fn slide(&self, hidden: f32) -> (f32, f32) {
        let by = (self.thickness() + 6.0) * hidden;
        match self.edge { Edge::Bottom => (0.0, by), Edge::Top => (0.0, -by), Edge::Left => (-by, 0.0), Edge::Right => (by, 0.0) }
    }
}

/// One thing in the row, with everything needed to draw it.
pub struct Cell<'a> {
    pub slot: Slot,
    /// `None` is the line between pinned and running apps.
    pub item: Option<&'a Item>,
    /// 0..1 while it appears.
    pub grow: f32,
    /// How far it jumps away from the edge, for launching.
    pub lift: f32,
    /// 0..1, wants attention.
    pub flash: f32,
    pub active: bool,
    pub dragged: bool,
}

pub struct Scene<'a> {
    pub cells: Vec<Cell<'a>>,
    /// Start and length of the background.
    pub panel: (f32, f32),
    pub label: Option<(f32, &'a str, f32)>,
    /// Insertion mark while something is dragged over from another app.
    pub mark: Option<f32>,
    pub ghost: Option<(f32, f32, &'a Item)>,
}

pub fn paint(p: &Painter, g: &Geometry, dock: &Dock, scene: &Scene, icons: &mut Icons) {
    let panel = g.rect(scene.panel.0, scene.panel.1, g.margin, g.icon + 2.0 * g.padding);
    p.panel(panel, dock.radius, &dock.background, dock.border.as_ref(), None);
    if dock.border.is_none() {
        // A hair of light on the edge keeps glass readable on any wallpaper.
        p.stroke_color(&Shape::Round(panel, dock.radius), p.faded("$text", 0.12), 1.0);
    }
    for cell in &scene.cells {
        let base = g.margin + g.padding;
        let Some(item) = cell.item else {
            let line = g.rect(cell.slot.start, SEPARATOR.min(cell.slot.size), base + g.icon * 0.15, g.icon * 0.7);
            p.fill_color(&Shape::Round(line, 1.0), p.faded("$text", 0.22));
            continue;
        };
        if cell.dragged { continue; }
        let size = cell.slot.size * cell.grow;
        let area = g.rect(cell.slot.center() - size / 2.0, size, base + cell.lift, size);
        if cell.flash > 0.0 {
            p.fill_color(&Shape::Round(area.inflate(4.0), size * 0.26), p.faded("$accent", 0.55 * cell.flash));
        }
        p.with_opacity(cell.grow, |p| draw_art(p, &item.art, &item.name, area, icons));
        if !item.windows.is_empty() { indicator(p, g, dock, cell, item.windows.len()); }
    }
    if let Some(at) = scene.mark {
        p.fill_color(&Shape::Round(g.rect(at - 1.5, 3.0, g.margin + g.padding, g.icon), 1.5), p.theme.color("$accent"));
    }
    if let Some((along, across, item)) = &scene.ghost {
        let size = g.icon * 1.1;
        p.with_opacity(0.85, |p| draw_art(p, &item.art, &item.name, g.rect(along - size / 2.0, size, across - size / 2.0, size), icons));
    }
    if let Some((along, text, alpha)) = scene.label { label(p, g, along, text, alpha); }
}

/// An app's picture: its icon, a theme picture, a symbol, or its first letter.
pub fn draw_art(p: &Painter, art: &Art, name: &str, area: RectF, icons: &mut Icons) {
    match art {
        Art::Shell(target) => match icons.get(target, area.w * p.scale) {
            Icon::Ready(bitmap) => p.bitmap(bitmap, area, Fit::Contain, 0.0, 1.0),
            Icon::Loading => p.fill_color(&Shape::Round(area, area.w * 0.24), p.faded("$text", 0.08)),
            Icon::Missing => letter(p, name, area),
        },
        Art::Asset(asset) => if !p.image(asset, area, Fit::Contain, 0.0, None) { letter(p, name, area) },
        Art::Glyph(glyph) => {
            tile(p, area);
            p.icon(glyph, area.inflate(-area.w * 0.24), on_accent(p.theme));
        }
    }
}

fn tile(p: &Painter, area: RectF) {
    p.fill(&Shape::Round(area, area.w * 0.24), &Fill::Linear { stops: vec!["$accent".into(), "$accent2".into()], angle: 145.0 });
}

fn letter(p: &Painter, name: &str, area: RectF) {
    tile(p, area);
    let first: String = name.chars().find(|c| c.is_alphanumeric()).into_iter().flat_map(char::to_uppercase).collect();
    let ink = p.theme.rgba(readable_on_accent(p.theme)).to_hex();
    p.text(&first, area, &TextStyle { size: area.w * 0.5, weight: 600, align: "center".into(), fill: Fill::Solid { color: ink }, ..Default::default() });
}

/// Black or white, whichever reads better on the accent colour.
pub fn readable_on_accent(theme: &ThemeCtx) -> &'static str {
    if theme.theme.palette.contains_key("onAccent") { "$onAccent" } else if theme.rgba("$accent").luminance() > 0.4 { "#101018" } else { "#FFFFFF" }
}
pub fn on_accent(theme: &ThemeCtx) -> ColorF { theme.color(readable_on_accent(theme)) }

fn indicator(p: &Painter, g: &Geometry, dock: &Dock, cell: &Cell, windows: usize) {
    let color = if cell.active { p.theme.color("$accent") } else { p.faded("$text", 0.6) };
    let across = g.margin + (g.padding / 2.0 - 2.0).max(1.0);
    let center = cell.slot.center();
    match dock.indicator.as_str() {
        "none" => {}
        "line" => {
            let length = if cell.active { g.icon * 0.45 } else { g.icon * 0.18 };
            p.fill_color(&Shape::Round(g.rect(center - length / 2.0, length, across, 3.0), 1.5), color);
        }
        "glow" => {
            let glow = g.rect(center - g.icon * 0.4, g.icon * 0.8, across - 4.0, 12.0);
            let strong = if cell.active { 0.9 } else { 0.45 };
            if let Some(brush) = p.radial(&[p.faded("$accent", strong), p.faded("$accent", 0.0)], glow) { p.fill_brush(&Shape::Ellipse(glow), &brush); }
        }
        _ => {
            let n = windows.min(3) as f32;
            for i in 0..windows.min(3) {
                let at = center + (i as f32 - (n - 1.0) / 2.0) * 7.0;
                p.fill_color(&Shape::Ellipse(g.rect(at - 2.0, 4.0, across, 4.0)), color);
            }
        }
    }
}

fn label(p: &Painter, g: &Geometry, along: f32, text: &str, alpha: f32) {
    let style = TextStyle { font: "Segoe UI Variable Text".into(), size: 13.0, weight: 600, align: "center".into(), ..Default::default() };
    let width = (p.text_size(text, &style, None).0 + 24.0).min(LABEL_WIDTH - 16.0);
    let across = g.margin + 2.0 * g.padding + g.icon * g.magnify + LABEL_GAP - 4.0;
    let area = if g.edge.is_vertical() {
        g.rect((along - 14.0).clamp(0.0, g.length - 28.0), 28.0, across, width)
    } else {
        g.rect((along - width / 2.0).clamp(0.0, g.length - width), width, across - 4.0, 28.0)
    };
    p.with_opacity(alpha, |p| {
        let back = with_alpha(mix(p.theme.color("$bg"), p.theme.color("$surface"), 0.3), 0.96);
        p.with_shadow(Some(&Shadow { color: "#00000066".into(), blur: 6.0, x: 0.0, y: 1.0 }), |p| p.fill_color(&Shape::Round(area.inflate(-1.0), 9.0), back));
        p.text(text, area.inflate(-4.0), &style);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry(edge: &str) -> Geometry {
        Geometry::new(&Dock { edge: edge.into(), ..Default::default() }, 1000.0, false, |i, s, m| (5.0 * i + 4.0 * s, 5.0 * i * m + 4.0 * s))
    }

    #[test]
    fn every_edge_maps_back() {
        for edge in ["bottom", "top", "left", "right"] {
            let g = geometry(edge);
            let r = g.rect(100.0, 40.0, 20.0, 30.0);
            let (along, across) = g.locate(r.center().0, r.center().1);
            assert_eq!((along, across), (120.0, 35.0), "{edge}");
        }
    }

    #[test]
    fn sits_on_its_edge() {
        let strip = RectI::new(0, 940, 1000, 100);
        let r = geometry("bottom").place(strip, 1.0);
        assert_eq!(r.bottom(), 1040);
        assert!((r.x + r.w / 2 - 500).abs() <= 1);
        let r = geometry("right").place(RectI::new(900, 0, 100, 800), 1.0);
        assert_eq!(r.right(), 1000);
    }

    #[test]
    fn a_crowded_dock_shrinks_to_fit() {
        let g = Geometry::new(&Dock::default(), 800.0, false, |i, s, _| (40.0 * i + 39.0 * s, 40.0 * i + 39.0 * s));
        assert!(40.0 * g.icon + 39.0 * g.spacing <= 800.0, "{g:?}");
    }
}
