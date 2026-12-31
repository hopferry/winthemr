//! Every built-in must load, be free of problems, and be complete.
use std::collections::HashSet;
use winthemr_theme::{builtin, cursor::{self, Inks}, resolve_asset, resolve_color, validate, Anchor, Content, Fill, Rgba, Theme, WallpaperSlot, Widget};

fn unique<'a>(ids: impl Iterator<Item = &'a str>) -> usize {
    let mut seen = HashSet::new();
    let mut count = 0;
    for id in ids {
        assert!(!id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "bad id {id:?}");
        assert!(seen.insert(id.to_string()), "{id} appears twice");
        count += 1;
    }
    count
}

#[test]
fn cursor_sets_draw_every_role() {
    let sets = builtin::cursor_sets();
    assert!(unique(sets.iter().map(|s| s.id.as_str())) >= 15);
    for set in sets {
        assert!(!set.name.is_empty() && !set.description.is_empty());
        for role in cursor::ROLES {
            let name = format!("{} {role}", set.id);
            let art = &set.roles.get(role).unwrap_or_else(|| panic!("{name} is missing"));
            let drawing = set.draw(role, Inks::default()).unwrap();
            assert!(drawing.hotspot.iter().all(|n| (0.0..cursor::CANVAS).contains(n)), "{name} hotspot");
            for frame in &drawing.frames {
                assert_eq!(frame.len(), art.shapes.len(), "{name} has a shape that cannot be drawn");
                assert!(frame.iter().all(|p| p.fill.is_some() || p.stroke.is_some()), "{name} has an invisible shape");
                for painted in frame {
                    let edge = painted.stroke.map_or(0.0, |s| s.1 / 2.0);
                    for p in painted.path.iter().flat_map(|s| match *s {
                        cursor::Segment::Move(p) | cursor::Segment::Line(p) | cursor::Segment::Cubic(_, _, p) => Some(p), cursor::Segment::Close => None }) {
                        assert!(p.iter().all(|n| n - edge >= -1.0 && n + edge <= 33.0), "{name} is cut off at {p:?}");
                    }
                }
            }
        }
        assert!(set.draw("Wait", Inks::default()).unwrap().frames.len() > 4, "{} should have a moving Wait cursor", set.id);
    }
}

/// Where a widget sits, as the engine and the studio place it: the anchored
/// corner, then the offset. Rotation grows the box.
fn bounds(w: &Widget, screen: (f32, f32)) -> [f32; 4] {
    use Anchor::*;
    let across = match w.anchor { TopLeft | Left | BottomLeft => 0.0, Top | Center | Bottom => 0.5, _ => 1.0 };
    let down = match w.anchor { TopLeft | Top | TopRight => 0.0, Left | Center | Right => 0.5, _ => 1.0 };
    let (width, height) = (w.width * w.scale, w.height * w.scale);
    let (cx, cy) = ((screen.0 - width) * across + w.x + width / 2.0, (screen.1 - height) * down + w.y + height / 2.0);
    let (sin, cos) = w.rotation.to_radians().sin_cos();
    let (hw, hh) = ((width * cos.abs() + height * sin.abs()) / 2.0, (width * sin.abs() + height * cos.abs()) / 2.0);
    [cx - hw, cy - hh, cx + hw, cy + hh]
}
fn overlap(a: [f32; 4], b: [f32; 4]) -> bool { a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] }

/// The parts of the screen that belong to the taskbar and the dock.
fn reserved(t: &Theme, (sw, sh): (f32, f32)) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    let bar = &t.taskbar;
    let hidden = bar.auto_hide == Some(true) || (bar.styled && bar.mode == "hidden") || (t.dock.enabled && t.dock.replace_taskbar);
    if !hidden {
        let height = if bar.styled && bar.height > 0.0 { bar.height } else { 48.0 };
        let margin = if bar.styled && bar.mode != "full" { bar.margin } else { 0.0 };
        out.push([0.0, sh - height - margin, sw, sh]);
    }
    let d = &t.dock;
    if d.enabled && !d.auto_hide {
        let count = d.items.len() as f32;
        let along = count * d.icon_size + (count - 1.0) * d.spacing + d.padding * 2.0;
        let deep = d.icon_size + d.padding * 2.0 + d.margin;
        let (side, start) = (d.edge == "left" || d.edge == "right", |full: f32| (full - along) / 2.0);
        assert!(along < if side { sh } else { sw }, "the dock of {} does not fit", t.meta.id);
        out.push(match d.edge.as_str() {
            "left" => [0.0, start(sh), deep, start(sh) + along],
            "right" => [sw - deep, start(sh), sw, start(sh) + along],
            "top" => [start(sw), 0.0, start(sw) + along, deep],
            _ => [start(sw), sh - deep, start(sw) + along, sh],
        });
    }
    out
}

#[test]
fn themes_are_complete_and_free_of_problems() {
    assert!(unique(builtin::themes().iter().map(|t| t.meta.id.as_str())) >= 12);
    for t in builtin::themes() {
        assert_eq!(validate(t), [], "{}", t.meta.id);
        assert!(!t.wallpapers.is_empty() && t.terminal.is_some() && t.sounds.pack.is_some(), "{} is unfinished", t.meta.id);
        assert!(t.meta.description.len() > 10 && t.mouse.cursors.is_some(), "{} is unfinished", t.meta.id);
    }
    // Distinct on purpose: no two themes have the same cursors in the same colours.
    let sets: HashSet<_> = builtin::themes().iter().map(|t| { let c = t.mouse.cursors.as_ref().unwrap(); (c.builtin.clone(), c.fill.clone(), c.outline.clone()) }).collect();
    assert_eq!(sets.len(), builtin::themes().len());
}

#[test]
fn widgets_fit_on_common_screens_without_touching() {
    for t in builtin::themes() {
        for screen in [(1920.0, 1080.0), (1366.0, 768.0), (1536.0, 864.0), (2560.0, 1440.0)] {
            let boxes: Vec<_> = t.widgets.iter().map(|w| (w.id.as_str(), bounds(w, screen))).collect();
            for (i, (id, b)) in boxes.iter().enumerate() {
                assert!(b[0] >= 0.0 && b[1] >= 0.0 && b[2] <= screen.0 && b[3] <= screen.1, "{} {id} is off screen at {screen:?}: {b:?}", t.meta.id);
                for (other, o) in &boxes[i + 1..] { assert!(!overlap(*b, *o), "{}: {id} touches {other} at {screen:?}", t.meta.id); }
                for r in reserved(t, screen) { assert!(!overlap(*b, r), "{}: {id} is under the taskbar or dock at {screen:?}", t.meta.id); }
            }
        }
    }
}

/// The colours a fill can show, painted over `below`.
fn shades(t: &Theme, fill: &Fill, below: &[Rgba]) -> Vec<Rgba> {
    let inks: Vec<Rgba> = match fill {
        Fill::None | Fill::Image { .. } => return below.to_vec(),
        Fill::Solid { color } | Fill::Glass { tint: color, .. } => vec![resolve_color(t, color)],
        Fill::Linear { stops, .. } | Fill::Radial { stops } => stops.iter().map(|c| resolve_color(t, c)).collect(),
    };
    inks.iter().flat_map(|ink| below.iter().map(|b| ink.over(*b))).collect()
}

/// Checks each text against the shapes under it, or `$bg` where there are none.
/// Text on a painted picture is left to the eye: look at the previews.
fn check_contrast(name: &str, t: &Theme, w: &Widget, weak: &mut Vec<String>) {
    let bg = vec![resolve_color(t, "$bg")];
    for (i, layer) in w.layers.iter().enumerate() {
        let Content::Text { text, style } = &layer.content else { continue };
        if style.font.contains("Emoji") { continue; }
        let (x, y) = match style.align.as_str() { "center" => (layer.x + layer.width / 2.0, layer.y + layer.height / 2.0), "right" => (layer.x + layer.width - 8.0, layer.y + layer.height / 2.0),
            _ => (layer.x + 8.0, layer.y + layer.height / 2.0) };
        let on_picture = w.layers[..i].iter().any(|l| matches!(&l.content, Content::Image { .. } | Content::Shape { fill: Fill::Image { .. }, .. }) && l.x <= x && x <= l.x + l.width && l.y <= y && y <= l.y + l.height);
        if on_picture { continue; }
        let under = w.layers[..i].iter().fold(bg.clone(), |below, l| match &l.content {
            Content::Shape { fill, .. } if l.x <= x && x <= l.x + l.width && l.y <= y && y <= l.y + l.height => shades(t, fill, &below),
            _ => below,
        });
        let large = style.size >= 24.0 || (style.size >= 18.0 && style.weight >= 600);
        let needed = if large { 3.0 } else { 4.5 };
        for back in &under {
            for ink in shades(t, &style.fill, &[*back]) {
                let got = ink.contrast(*back);
                if got < needed { weak.push(format!("{name}/{}: \"{text}\" has contrast {got:.1} ({} on {}), needs {needed}", w.id, ink.to_hex(), back.to_hex())); }
            }
        }
    }
}

#[test]
fn text_is_easy_to_read() {
    let mut weak = Vec::new();
    for t in builtin::themes() {
        for w in &t.widgets { check_contrast(&t.meta.id, t, w, &mut weak); }
        let terminal = t.terminal.as_ref().unwrap();
        let back = resolve_color(t, &terminal.background);
        assert!(resolve_color(t, &terminal.foreground).contrast(back) >= 7.0, "{} terminal", t.meta.id);
        for (i, c) in terminal.ansi.iter().enumerate().filter(|(i, _)| ![0, 8].contains(i)) {
            let got = resolve_color(t, c).contrast(back);
            if got < 4.0 { weak.push(format!("{} terminal colour {i} has contrast {got:.1}", t.meta.id)); }
        }
    }
    assert!(weak.is_empty(), "{weak:#?}");
    // Presets must be readable with the palette a new theme starts with.
    for p in builtin::widgets() { check_contrast("preset", &Theme::default(), &p.widget, &mut weak); }
    assert!(weak.is_empty(), "{weak:#?}");
}

/// Puts a piece into an otherwise default theme, to validate it alone.
fn alone(change: impl FnOnce(&mut Theme)) -> Vec<winthemr_theme::Problem> {
    let mut t = Theme::default();
    (t.meta.id, t.meta.name) = ("test".into(), "Test".into());
    change(&mut t);
    validate(&t)
}

#[test]
fn widget_presets_are_valid_and_stay_inside_their_box() {
    assert!(unique(builtin::widgets().iter().map(|w| w.id.as_str())) >= 20);
    for p in builtin::widgets() {
        assert_eq!(alone(|t| t.widgets.push(p.widget.clone())), [], "{}", p.id);
        assert!(["clock", "system", "media", "weather", "productivity", "fun", "decor"].contains(&p.category.as_str()), "{}", p.id);
        assert!(!p.description.is_empty() && p.widget.id == p.id && !p.widget.layers.is_empty(), "{}", p.id);
    }
    for w in builtin::themes().iter().flat_map(|t| &t.widgets).chain(builtin::widgets().iter().map(|p| &p.widget)) {
        for l in &w.layers {
            let room = 12.0; // tape, offset paper shadows
            assert!(l.x >= -room && l.y >= -room && l.x + l.width <= w.width + room && l.y + l.height <= w.height + room, "a layer of {} sticks out", w.id);
        }
    }
}

#[test]
fn wallpapers_shaders_docks_and_sounds_are_valid() {
    assert!(unique(builtin::wallpapers().iter().map(|w| w.id.as_str())) >= 25);
    for w in builtin::wallpapers() {
        assert_eq!(alone(|t| t.wallpapers.push(WallpaperSlot { source: w.wallpaper.clone(), ..Default::default() })), [], "{}", w.id);
        assert!(!w.name.is_empty() && !w.description.is_empty() && !w.tags.is_empty(), "{}", w.id);
    }
    for s in builtin::shaders() {
        assert!(s.source.contains("float4 main(float2 uv : TEXCOORD0) : SV_Target"), "{}", s.id);
        assert_eq!(s.params.len(), s.source.matches("@param").count(), "{} has a broken @param line", s.id);
        assert!(s.params.iter().all(|p| p.min <= p.default && p.default <= p.max), "{}", s.id);
    }
    assert!(unique(builtin::docks().iter().map(|d| d.id.as_str())) >= 10);
    for d in builtin::docks() {
        assert!(d.taskbar.is_some() || d.start.is_some() || d.dock.is_some(), "{}", d.id);
        assert_eq!(alone(|t| {
            if let Some(b) = &d.taskbar { t.taskbar = b.clone(); }
            if let Some(s) = &d.start { t.start = s.clone(); }
            if let Some(k) = &d.dock { t.dock = k.clone(); }
        }), [], "{}", d.id);
    }
    assert!(unique(builtin::sounds().iter().map(|s| s.id.as_str())) >= 5);
    for pack in builtin::sounds() {
        assert_eq!(pack.silent, pack.events.is_empty(), "{}", pack.id);
        for (event, sound) in &pack.events {
            let bytes = resolve_asset(".", sound).unwrap_or_else(|e| panic!("{} {event}: {e}", pack.id)).bytes().unwrap();
            assert!(bytes.starts_with(b"RIFF") && bytes.len() < 140_000, "{} {event}", pack.id);
            let samples: Vec<i32> = bytes[44..].chunks_exact(2).map(|b| i32::from(i16::from_le_bytes([b[0], b[1]]))).collect();
            let peak = samples.iter().map(|s| s.abs()).max().unwrap();
            assert!((8_000..=24_000).contains(&peak) && samples.last().unwrap().abs() < 400, "{} {event} is too quiet, too loud, or ends with a click", pack.id);
        }
    }
}

#[test]
fn a_built_in_theme_survives_packing() {
    let dir = std::env::temp_dir().join(format!("winthemr-builtin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("in")).unwrap();
    for t in builtin::themes() {
        std::fs::write(dir.join("in/theme.json"), serde_json::to_vec(t).unwrap()).unwrap();
        winthemr_theme::pack(dir.join("in"), dir.join("t.winthemr")).unwrap();
        assert_eq!(&winthemr_theme::unpack(dir.join("t.winthemr"), dir.join(&t.meta.id)).unwrap(), t);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
