//! The theme that is showing now, with its folder.
use std::{borrow::Cow, path::PathBuf};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use winthemr_theme::{resolve_asset, resolve_color, Rgba, Theme};

#[derive(Default, Clone)]
pub struct ThemeCtx {
    pub theme: Theme,
    pub root: PathBuf,
    /// Made or already trusted by this user, so `Open` actions need no question.
    pub trusted: bool,
    pub turn: Turn,
}

/// Where a look with a day and a night side is.
#[derive(Default, Clone, Copy, PartialEq)]
pub struct Turn {
    /// Its wallpapers are the other side's own. They remember for themselves.
    pub other_walls: bool,
    /// It got here because of the time, so it comes in softly and quietly.
    pub soft: bool,
}

impl ThemeCtx {
    pub fn rgba(&self, color: &str) -> Rgba { resolve_color(&self.theme, color) }
    pub fn color(&self, color: &str) -> D2D1_COLOR_F { to_d2d(self.rgba(color)) }
    pub fn color_or(&self, color: Option<&String>, fallback: &str) -> D2D1_COLOR_F { self.color(color.map_or(fallback, |c| c.as_str())) }
    /// The bytes of an asset and its lowercase extension.
    pub fn asset(&self, reference: &str) -> anyhow::Result<(Cow<'static, [u8]>, String)> {
        if let Some(bytes) = self.local_picture(reference) { return Ok((bytes?.into(), String::new())); }
        let asset = resolve_asset(&self.root, reference)?;
        Ok((asset.bytes()?, asset.extension()))
    }

    /// A binding may name a picture by its full path, such as a song's cover.
    /// Covers are all that a theme from someone else gets to see. Only drives of
    /// this PC: a network path would make Windows sign in to that server.
    fn local_picture(&self, reference: &str) -> Option<std::io::Result<Vec<u8>>> {
        let (b, path) = (reference.as_bytes(), std::path::Path::new(reference));
        let on_drive = b.len() > 3 && b[0].is_ascii_alphabetic() && &b[1..3] == b":\\";
        (on_drive && (self.trusted || path.parent() == Some(&crate::sources::media::covers()))).then(|| std::fs::read(path))
    }
}

pub fn to_d2d(c: Rgba) -> D2D1_COLOR_F {
    let [r, g, b, a] = c.to_f32();
    D2D1_COLOR_F { r, g, b, a }
}
pub fn with_alpha(c: D2D1_COLOR_F, k: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { a: c.a * k, ..c } }
pub fn mix(a: D2D1_COLOR_F, b: D2D1_COLOR_F, t: f32) -> D2D1_COLOR_F {
    let f = |x: f32, y: f32| x + (y - x) * t;
    D2D1_COLOR_F { r: f(a.r, b.r), g: f(a.g, b.g), b: f(a.b, b.b), a: f(a.a, b.a) }
}
