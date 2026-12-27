//! Colours: `#RGB`, `#RRGGBB`, `#RRGGBBAA`, or `$name` from the theme palette.
use crate::{Error, Result, Theme};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Rgba { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }

impl Rgba {
    pub const TRANSPARENT: Rgba = Rgba { r: 0, g: 0, b: 0, a: 0 };

    pub fn parse(text: &str) -> Option<Rgba> {
        let hex = text.strip_prefix('#')?;
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        let long: String = match hex.len() {
            3 => hex.chars().flat_map(|c| [c, c]).collect(),
            6 | 8 => hex.to_string(),
            _ => return None,
        };
        let byte = |i: usize| u8::from_str_radix(&long[i..i + 2], 16).ok();
        Some(Rgba { r: byte(0)?, g: byte(2)?, b: byte(4)?, a: if long.len() == 8 { byte(6)? } else { 255 } })
    }

    /// Always `#RRGGBBAA`, the form the shell hook expects.
    pub fn to_hex(self) -> String { format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a) }

    /// 0..1 per channel, not premultiplied.
    pub fn to_f32(self) -> [f32; 4] { [self.r, self.g, self.b, self.a].map(|c| f32::from(c) / 255.0) }

    /// This colour painted on top of `below`.
    pub fn over(self, below: Rgba) -> Rgba {
        let a = f32::from(self.a) / 255.0;
        let mix = |top: u8, under: u8| (f32::from(top) * a + f32::from(under) * (1.0 - a)).round() as u8;
        let alpha = a + f32::from(below.a) / 255.0 * (1.0 - a);
        Rgba { r: mix(self.r, below.r), g: mix(self.g, below.g), b: mix(self.b, below.b), a: (alpha * 255.0).round() as u8 }
    }

    /// WCAG relative luminance, ignoring alpha.
    pub fn luminance(self) -> f32 {
        let linear = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// WCAG contrast ratio, 1..21.
    pub fn contrast(self, other: Rgba) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

/// Follows palette references (`$surface` may itself point at `$bg`).
pub fn try_resolve_color(theme: &Theme, color: &str) -> Result<Rgba> {
    let mut current = color.trim();
    // A palette can point at itself; a short limit ends such loops.
    for _ in 0..8 {
        match current.strip_prefix('$') {
            Some(name) => match theme.palette.get(name) {
                Some(next) => current = next.trim(),
                None => break,
            },
            None => return Rgba::parse(current).ok_or_else(|| Error::BadColor(color.into())),
        }
    }
    Err(Error::BadColor(color.into()))
}

/// Never fails: anything unreadable becomes transparent, so one bad colour
/// cannot stop a theme from showing. An empty string is transparent too.
pub fn resolve_color(theme: &Theme, color: &str) -> Rgba {
    try_resolve_color(theme, color).unwrap_or(Rgba::TRANSPARENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(pairs: &[(&str, &str)]) -> Theme {
        Theme { palette: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() }
    }
    #[test]
    fn hex_forms() {
        assert_eq!(Rgba::parse("#fff"), Some(Rgba { r: 255, g: 255, b: 255, a: 255 }));
        assert_eq!(Rgba::parse("#10203080"), Some(Rgba { r: 16, g: 32, b: 48, a: 128 }));
        for bad in ["", "#", "#12", "#12345", "#GGGGGG", "red", "#é1234", "#+12345"] { assert_eq!(Rgba::parse(bad), None, "{bad}"); }
        assert_eq!(Rgba::parse("#1b1d2ecc").unwrap().to_hex(), "#1B1D2ECC");
    }
    #[test]
    fn palette_references_chain_and_loops_end() {
        let t = theme(&[("a", "$b"), ("b", "#112233"), ("x", "$y"), ("y", "$x")]);
        assert_eq!(resolve_color(&t, "$a").to_hex(), "#112233FF");
        assert!(try_resolve_color(&t, "$x").is_err());
        assert_eq!(resolve_color(&t, "$missing"), Rgba::TRANSPARENT);
    }
    #[test]
    fn contrast_matches_wcag() {
        let (black, white) = (Rgba::parse("#000").unwrap(), Rgba::parse("#fff").unwrap());
        assert!((black.contrast(white) - 21.0).abs() < 0.01);
        assert_eq!(Rgba::parse("#ffffff80").unwrap().over(black).r, 128);
    }
}
