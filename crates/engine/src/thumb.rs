//! `render-thumb`: a theme drawn into one picture, without touching the
//! desktop. Used for galleries and the README.
use crate::{render::*, runtime::state, wallpaper::{self, Frame}};
use anyhow::Result;
use std::{path::Path, rc::Rc};
use winthemr_theme::{Fill, TextStyle, Theme};

/// The desktop is laid out as if it were this wide, then scaled to the picture.
const DESKTOP_WIDTH: f32 = 1600.0;
/// A moment at which most animations look good.
const MOMENT: f32 = 14.0;

/// With `start` the Start menu is open, which covers part of the desktop.
pub fn render(name: &str, out: &Path, width: u32, height: u32, start: bool) -> Result<()> {
    let (theme, root) = state::find(name)?;
    let cx = state::context(theme, &root);
    let gfx = Rc::new(Gfx::new()?);
    gfx.fonts.load_theme(&gfx.dwrite, &cx.root);
    let scale = width as f32 / DESKTOP_WIDTH;
    let area = RectF::new(0.0, 0.0, width as f32 / scale, height as f32 / scale);
    let picture = gfx.create_target(width, height)?;
    let mut source = wallpaper::for_monitor(&cx.theme, 0).map(|w| wallpaper::create(&gfx, &cx, w));
    let frame = Frame { gfx: &gfx, theme: &cx, area, scale, time: MOMENT, mouse: None, audio: 0.35, preview: true };
    // Glass needs the blurred wallpaper first.
    let small = gfx.create_target(width.div_ceil(SHRINK), height.div_ceil(SHRINK))?;
    Painter::offscreen(&gfx, &cx, &small, scale / SHRINK as f32, (0, 0), |p| backdrop(p, area, source.as_deref_mut(), &frame))?;
    gfx.backdrops.set(RectI::new(0, 0, width as i32, height as i32), small);
    let mut parts = crate::components();
    Painter::offscreen(&gfx, &cx, &picture, scale, (0, 0), |p| {
        backdrop(p, area, source.as_deref_mut(), &frame);
        if !(cx.theme.dock.enabled && cx.theme.dock.replace_taskbar) { taskbar(p, &cx.theme, area); }
        for part in parts.iter_mut().filter(|p| start || p.name() != "start") { part.preview(p, area); }
    })?;
    let (w, h, pixels) = gfx.read_pixels(&picture)?;
    image::save_png(&gfx, out, w, h, &pixels)
}

fn backdrop(p: &Painter, area: RectF, source: Option<&mut (dyn wallpaper::Source + 'static)>, frame: &Frame) {
    p.fill_color(&Shape::Rect(area), ColorF { a: 1.0, ..p.theme.color("$bg") });
    if let Some(s) = source { s.paint(frame, p); }
}

/// A stand-in for the taskbar with the theme's own style.
fn taskbar(p: &Painter, t: &Theme, area: RectF) {
    let s = &t.taskbar;
    if s.mode == "hidden" || s.auto_hide == Some(true) { return; }
    let height = if s.styled && s.height > 0.0 { s.height } else { 48.0 };
    let margin = if s.styled && s.mode != "full" { s.margin.max(6.0) } else { 0.0 };
    let bar = RectF::new(margin, area.h - height - margin, area.w - margin * 2.0, height);
    let stock = Fill::Glass { blur: 24.0, tint: if t.windows.dark_system == Some(false) { "#F3F3F3CC" } else { "#202020CC" }.into() };
    let background = if s.styled { &s.background } else { &stock };
    let text = if s.styled { s.text.clone() } else { None }.unwrap_or_else(|| if t.windows.dark_system == Some(false) { "#1A1A1A" } else { "#FFFFFF" }.into());
    let (icon, gap) = (if s.styled && s.icon_size > 0.0 { s.icon_size } else { 24.0 }, 18.0 + if s.styled { s.item_spacing } else { 0.0 });
    const APPS: usize = 6;
    let apps = APPS as f32 * icon + (APPS - 1) as f32 * gap;
    let left = if s.alignment.as_deref() == Some("left") { bar.x + 16.0 } else { bar.x + (bar.w - apps) / 2.0 };
    let clock = RectF::new(bar.right() - 96.0, bar.y, 84.0, bar.h);
    let panel = |r: RectF| p.panel(r, if s.styled { s.radius } else { 0.0 }, background, s.border.as_ref().filter(|_| s.styled), None);
    if s.styled && s.mode == "islands" {
        panel(RectF::new(left - 14.0, bar.y, apps + 28.0, bar.h));
        panel(RectF::new(clock.x - 12.0, bar.y, clock.w + 24.0, bar.h));
    } else { panel(bar); }
    let y = bar.y + (bar.h - icon) / 2.0;
    let accents = [p.theme.color("$accent"), p.theme.color("$accent2")];
    for i in 0..APPS {
        let r = RectF::new(left + i as f32 * (icon + gap), y, icon, icon);
        if i == 0 {
            // Four soft squares for Start.
            let q = icon * 0.44;
            for (dx, dy) in [(0.0, 0.0), (icon - q, 0.0), (0.0, icon - q), (icon - q, icon - q)] { p.fill_color(&Shape::Round(RectF::new(r.x + dx, r.y + dy, q, q), q * 0.22), accents[0]); }
            continue;
        }
        let c = mix(accents[0], accents[1], (i - 1) as f32 / (APPS - 2) as f32);
        if let Some(b) = p.linear(&[c, mix(c, ColorF { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, 0.25)], 180.0, r) { p.fill_brush(&Shape::Round(r, icon * 0.26), &b); }
        if i < 3 && s.indicator != "none" {
            let w = if s.indicator == "dot" { 4.0 } else { 12.0 };
            p.fill_color(&Shape::Round(RectF::new(r.x + (icon - w) / 2.0, bar.bottom() - 6.0, w, 3.0), 2.0), p.theme.color_or(s.indicator_color.as_ref(), "$accent"));
        }
    }
    let style = TextStyle { size: 12.0, align: "right".into(), fill: Fill::Solid { color: text }, ..Default::default() };
    p.text("10:09", RectF { h: bar.h / 2.0, y: bar.y + 4.0, ..clock }, &style);
    p.text("21 May 2026", RectF { h: bar.h / 2.0 - 4.0, y: bar.y + bar.h / 2.0, ..clock }, &style);
}
