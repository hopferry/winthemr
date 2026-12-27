//! How Start looks.
use super::entries::Entries;
use super::scene::{Node, Scene, Style, What};
use crate::apps::Icons;
use crate::dock::view::{draw_art, on_accent, readable_on_accent};
use crate::render::{mix, with_alpha, ColorF, Painter, RectF, Shape};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use winthemr_theme::{Fill, Fit, Shadow, StartMenu, Stroke, TextStyle};

pub struct Look<'a> {
    pub menu: &'a StartMenu,
    pub entries: &'a Entries,
    pub query: &'a str,
    pub show_all: bool,
    pub selected: Option<usize>,
    /// The keyboard chose it, so it gets a clear outline.
    pub keyboard: bool,
    pub page: usize,
    pub user: &'a str,
    pub picture: Option<&'a ID2D1Bitmap1>,
}

pub fn paint(p: &Painter, scene: &Scene, look: &Look, icons: &mut Icons) {
    match scene.panel {
        Some(panel) => {
            let shadow = Shadow { color: "#00000070".into(), blur: 18.0, x: 0.0, y: 5.0 };
            p.panel(panel, look.menu.radius, &ground(p, &look.menu.background), look.menu.border.as_ref(), Some(&shadow));
            if look.menu.border.is_none() { p.stroke_color(&Shape::Round(panel, look.menu.radius), p.faded("$text", 0.12), 1.0); }
        }
        None if scene.page.is_some() => {
            let all = Shape::Rect(RectF::new(0.0, 0.0, 10_000.0, 10_000.0));
            p.fill(&all, &ground(p, &look.menu.background));
            p.fill_color(&all, p.faded("$bg", 0.55));
        }
        None => {}
    }
    let end = scene.dialog.unwrap_or(scene.nodes.len());
    let draw = |p: &Painter, i: usize, icons: &mut Icons| node(p, scene, look, i, icons);
    for i in (0..end).filter(|i| !scene.nodes[*i].scrolls) { draw(p, i, icons); }
    if scene.nodes[..end].iter().any(|n| n.scrolls) {
        p.with_clip(&Shape::Rect(scene.clip), |p| {
            for i in 0..end {
                let n = &scene.nodes[i];
                if n.scrolls && n.rect.right() > 0.0 && n.rect.x < scene.clip.right() && n.rect.bottom() > scene.clip.y && n.rect.y < scene.clip.bottom() { draw(p, i, icons); }
            }
        });
        if scene.page.is_none() && scene.max_scroll > 0.0 { scroll_bar(p, scene); }
    }
    for i in end..scene.nodes.len() { draw(p, i, icons); }
}

fn scroll_bar(p: &Painter, scene: &Scene) {
    let (clip, all) = (scene.clip, scene.clip.h + scene.max_scroll);
    let Some(top) = scene.nodes.iter().filter(|n| n.scrolls).map(|n| n.rect.y).reduce(f32::min) else { return };
    let h = (clip.h * clip.h / all).max(28.0);
    let y = clip.y + (clip.y - top) / scene.max_scroll * (clip.h - h);
    p.fill_color(&Shape::Round(RectF::new(clip.right() - 3.0, y, 3.0, h), 1.5), p.faded("$text", 0.25));
}

fn text_color(look: &Look) -> String { look.menu.text.clone().unwrap_or_else(|| "$text".into()) }

fn style(size: f32, weight: u32, align: &str, color: &str) -> TextStyle {
    TextStyle { font: "Segoe UI Variable Text".into(), size, weight, align: align.into(), fill: Fill::Solid { color: color.into() }, ..Default::default() }
}

fn node(p: &Painter, scene: &Scene, look: &Look, index: usize, icons: &mut Icons) {
    let Node { rect, what, style: shape, .. } = &scene.nodes[index];
    let rect = *rect;
    let ink = text_color(look);
    let selected = look.selected == Some(index);
    let round = |r: f32| Shape::Round(rect.inflate(-2.0), r);
    let highlight = |p: &Painter, shape: &Shape| if selected {
        p.fill_color(shape, with_alpha(p.theme.color(&ink), 0.12));
        if look.keyboard { p.stroke_color(shape, p.theme.color("$accent"), 2.0); }
    };
    match what {
        What::Entry(i) => {
            let Some(entry) = look.entries.list.get(*i) else { return };
            match shape {
                Style::Icon => {
                    highlight(p, &round(12.0));
                    let icon = (rect.h - 46.0).min(rect.w - 12.0).max(16.0).min(if scene.page.is_some() { look.menu.icon_size * 1.6 } else { look.menu.icon_size });
                    let top = rect.y + (rect.h - icon - 32.0) / 2.0;
                    draw_art(p, &entry.art, &entry.name, RectF::new(rect.center().0 - icon / 2.0, top, icon, icon), icons);
                    p.text(&entry.name, RectF::new(rect.x + 6.0, top + icon + 6.0, rect.w - 12.0, 20.0), &style(12.5, 400, "center", &ink));
                }
                Style::Tile(n) => tile(p, look, entry, rect, *n, selected, icons),
                Style::Orb => orb(p, look, entry, rect, selected, icons),
                _ => {
                    highlight(p, &round(10.0));
                    let icon = (rect.h * 0.62).min(38.0);
                    draw_art(p, &entry.art, &entry.name, RectF::new(rect.x + 10.0, rect.center().1 - icon / 2.0, icon, icon), icons);
                    let x = rect.x + 22.0 + icon;
                    let show_kind = entry.kind != "App" && rect.w > 260.0;
                    let width = rect.right() - x - if show_kind { 70.0 } else { 8.0 };
                    p.text(&entry.name, RectF::new(x, rect.y, width, rect.h), &style(13.5, 400, "left", &ink));
                    if show_kind { p.text(entry.kind, RectF::new(rect.right() - 70.0, rect.y, 60.0, rect.h), &style(12.0, 400, "right", "$muted")); }
                }
            }
        }
        What::Heading(text) => p.text(text, rect, &style(13.5, 600, "left", &ink)),
        What::Note(text) if rect.h < 50.0 => p.text_wrapped(text, rect, &TextStyle { valign: "top".into(), ..style(13.0, 400, "left", "$muted") }),
        What::Note(text) => p.text(text, rect, &style(14.0, 400, "center", "$muted")),
        What::Search => search(p, look, rect, &ink),
        What::User => {
            highlight(p, &round(10.0));
            let face = RectF::new(rect.x + 6.0, rect.center().1 - 16.0, 32.0, 32.0);
            match look.picture {
                Some(picture) => p.bitmap(picture, face, Fit::Cover, 16.0, 1.0),
                None => {
                    p.fill(&Shape::Ellipse(face), &accent_fill());
                    let initial: String = look.user.chars().next().into_iter().flat_map(char::to_uppercase).collect();
                    p.text(&initial, face, &style(15.0, 600, "center", readable_on_accent(p.theme)));
                }
            }
            p.text(look.user, RectF::new(face.right() + 10.0, rect.y, rect.right() - face.right() - 14.0, rect.h), &style(13.5, 500, "left", &ink));
        }
        What::PowerButton => {
            highlight(p, &round(10.0));
            p.icon("E7E8", rect.inflate(-rect.h * 0.3), p.theme.color(&ink));
        }
        What::ToggleAll => {
            p.fill_color(&Shape::Round(rect, 8.0), with_alpha(p.theme.color(&ink), if selected { 0.16 } else { 0.08 }));
            if selected && look.keyboard { p.stroke_color(&Shape::Round(rect, 8.0), p.theme.color("$accent"), 2.0); }
            p.text(if look.show_all { "Back" } else { "All apps" }, rect, &style(12.5, 500, "center", &ink));
        }
        What::Page(page) => {
            let size = if *page == look.page { 9.0 } else { 6.0 };
            let (x, y) = rect.center();
            p.fill_color(&Shape::Ellipse(RectF::new(x - size / 2.0, y - size / 2.0, size, size)), with_alpha(p.theme.color(&ink), if *page == look.page { 1.0 } else { 0.4 }));
        }
        What::Card => card(p, rect),
        What::Power(power) => {
            highlight(p, &round(8.0));
            p.icon(power.glyph(), RectF::new(rect.x + 12.0, rect.center().1 - 8.0, 16.0, 16.0), p.theme.color("$text"));
            p.text(power.label(), RectF::new(rect.x + 40.0, rect.y, rect.w - 48.0, rect.h), &style(13.5, 400, "left", "$text"));
        }
        What::Cancel => button(p, "Cancel", rect, None, selected, look.keyboard),
        What::Confirm(power) => button(p, power.label(), rect, Some(p.theme.color("$accent")), selected, look.keyboard),
        What::Hub => hub(p, scene, look, rect, &ink),
    }
}

/// Glass without one of our wallpapers behind it has nothing to blur, and
/// sharp windows shining through make text hard to read.
fn ground(p: &Painter, fill: &Fill) -> Fill {
    match fill {
        Fill::Glass { blur, tint } if p.gfx.backdrops.blurred(p.gfx, p.origin, *blur).is_none() => {
            let c = p.theme.color(tint);
            let part = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            Fill::Solid { color: format!("#{:02X}{:02X}{:02X}{:02X}", part(c.r), part(c.g), part(c.b), part(c.a.max(0.97))) }
        }
        _ => fill.clone(),
    }
}

fn accent_fill() -> Fill { Fill::Linear { stops: vec!["$accent".into(), "$accent2".into()], angle: 145.0 } }

fn card(p: &Painter, rect: RectF) {
    let shape = Shape::Round(rect, 12.0);
    let back = with_alpha(mix(p.theme.color("$bg"), p.theme.color("$surface"), 0.5), 1.0);
    p.with_shadow(Some(&Shadow { color: "#00000080".into(), blur: 16.0, x: 0.0, y: 4.0 }), |p| p.fill_color(&shape, back));
    p.stroke_color(&shape, p.faded("$text", 0.16), 1.0);
}

fn button(p: &Painter, text: &str, rect: RectF, fill: Option<ColorF>, selected: bool, keyboard: bool) {
    let shape = Shape::Round(rect, 8.0);
    p.fill_color(&shape, fill.unwrap_or(p.faded("$text", if selected { 0.18 } else { 0.1 })));
    if fill.is_some() && selected { p.fill_color(&shape, with_alpha(on_accent(p.theme), 0.15)); }
    if selected && keyboard { p.stroke_color(&shape.clone(), p.theme.color("$text"), 2.0); }
    p.text(text, rect, &style(13.5, 600, "center", if fill.is_some() { readable_on_accent(p.theme) } else { "$text" }));
}

fn search(p: &Painter, look: &Look, rect: RectF, ink: &str) {
    let big = rect.h > 48.0;
    let radius = if big { 14.0 } else { rect.h / 2.0 };
    p.fill_color(&Shape::Round(rect, radius), with_alpha(p.theme.color(ink), 0.08));
    p.stroke_color(&Shape::Round(rect, radius), if look.query.is_empty() { p.faded("$text", 0.14) } else { p.theme.color("$accent") }, if look.query.is_empty() { 1.0 } else { 2.0 });
    let icon = if big { 20.0 } else { 16.0 };
    p.icon("E721", RectF::new(rect.x + 16.0, rect.center().1 - icon / 2.0, icon, icon), p.theme.color("$muted"));
    let area = RectF::new(rect.x + 28.0 + icon, rect.y, rect.w - 44.0 - icon, rect.h);
    let size = if big { 20.0 } else { 14.5 };
    if look.query.is_empty() {
        p.text("Type to search", area, &style(size, 400, "left", "$muted"));
    } else {
        p.text(look.query, area, &style(size, 400, "left", ink));
        let width = p.text_size(look.query, &style(size, 400, "left", ink), None).0.min(area.w - 2.0);
        p.fill_color(&Shape::Rect(RectF::new(area.x + width + 1.0, area.center().1 - size * 0.65, 1.5, size * 1.3)), p.theme.color("$accent"));
    }
}

fn tile(p: &Painter, look: &Look, entry: &super::entries::Entry, rect: RectF, n: usize, selected: bool, icons: &mut Icons) {
    let shape = Shape::Round(rect, (look.menu.radius * 0.6).min(rect.h * 0.22));
    // Neighbouring tiles differ a little, all within the theme's two accents.
    let t = [0.0, 0.7, 0.35, 1.0, 0.15, 0.55, 0.85][n % 7];
    let base = mix(p.theme.color("$accent"), p.theme.color("$accent2"), t);
    let deep = mix(base, p.theme.color("$bg"), 0.35);
    if let Some(brush) = p.linear(&[base, deep], 160.0, rect) { p.fill_brush(&shape, &brush); }
    if selected { p.stroke(&shape, &Stroke { color: "$text".into(), width: 2.5 }); }
    let named = rect.h > 90.0 || rect.w > rect.h * 1.5;
    let icon = if rect.h > 120.0 { rect.h * 0.4 } else { rect.h * 0.46 };
    let center = rect.center();
    let at = if named { RectF::new(center.0 - icon / 2.0, rect.y + (rect.h - icon) / 2.0 - 8.0, icon, icon) } else { RectF::new(center.0 - icon / 2.0, center.1 - icon / 2.0, icon, icon) };
    draw_art(p, &entry.art, &entry.name, at, icons);
    if named {
        let ink = if (0.2126 * deep.r + 0.7152 * deep.g + 0.0722 * deep.b) > 0.6 { "#101018" } else { "#FFFFFF" };
        p.text(&entry.name, RectF::new(rect.x + 10.0, rect.bottom() - 26.0, rect.w - 20.0, 20.0), &style(12.5, 500, "left", ink));
    }
}

fn orb(p: &Painter, look: &Look, entry: &super::entries::Entry, rect: RectF, selected: bool, icons: &mut Icons) {
    let area = if selected { rect.inflate(5.0) } else { rect.inflate(-2.0) };
    let shape = Shape::Ellipse(area);
    p.with_shadow(Some(&Shadow { color: "#00000066".into(), blur: 10.0, x: 0.0, y: 2.0 }), |p| p.fill(&shape, &look.menu.background));
    if selected { p.stroke_color(&shape, p.theme.color("$accent"), 3.0); } else { p.stroke_color(&shape, p.faded("$text", 0.16), 1.0); }
    let icon = area.w * 0.54;
    let (x, y) = area.center();
    draw_art(p, &entry.art, &entry.name, RectF::new(x - icon / 2.0, y - icon / 2.0, icon, icon), icons);
}

fn hub(p: &Painter, scene: &Scene, look: &Look, rect: RectF, ink: &str) {
    let shape = Shape::Ellipse(rect);
    p.with_shadow(Some(&Shadow { color: "#00000066".into(), blur: 14.0, x: 0.0, y: 3.0 }), |p| p.fill(&shape, &look.menu.background));
    p.stroke_color(&shape, p.faded("$text", 0.14), 1.0);
    let chosen = look.selected.and_then(|i| match scene.nodes.get(i)?.what { What::Entry(e) => look.entries.list.get(e), _ => None });
    let middle = RectF::new(rect.x + 24.0, rect.center().1 - 34.0, rect.w - 48.0, 34.0);
    let below = middle.offset(0.0, 36.0);
    let title = chosen.map_or(if look.query.is_empty() { "Start" } else { "Nothing found" }, |e| &e.name);
    p.text(title, middle, &style(22.0, 600, "center", ink));
    p.text(if look.query.is_empty() { "Type to search" } else { look.query }, RectF::new(below.x, below.y, below.w, 24.0), &style(14.0, 400, "center", if look.query.is_empty() { "$muted" } else { "$accent" }));
}
