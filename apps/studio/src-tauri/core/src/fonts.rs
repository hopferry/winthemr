//! Reads the family name out of a font file, the name texts use for it.
use serde::Serialize;
use std::{fs, path::Path};

#[derive(Serialize)]
pub struct Font { pub family: String, /** Such as `assets/mine-1a2b3c4d.ttf`. */ pub asset: String }

pub fn is_font(name: &str) -> bool { name.rsplit_once('.').is_some_and(|(_, e)| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "otf")) }

/// The fonts inside a theme's folder.
pub fn list(folder: &Path) -> Vec<Font> {
    let mut all: Vec<Font> = fs::read_dir(folder.join("assets")).into_iter().flatten().flatten().filter_map(|e| {
        let name = e.file_name().into_string().ok().filter(|n| is_font(n))?;
        Some(Font { family: family(&fs::read(e.path()).ok()?)?, asset: format!("assets/{name}") })
    }).collect();
    all.sort_by(|a, b| a.family.cmp(&b.family).then_with(|| a.asset.cmp(&b.asset)));
    all
}

pub fn family(file: &[u8]) -> Option<String> {
    let short = |at: usize| Some(u16::from_be_bytes(file.get(at..at + 2)?.try_into().ok()?) as usize);
    let long = |at: usize| Some(u32::from_be_bytes(file.get(at..at + 4)?.try_into().ok()?) as usize);
    let table = (0..short(4)?).map(|i| 12 + i * 16).find(|&at| file.get(at..at + 4) == Some(b"name"))?;
    let start = long(table + 8)?;
    let texts = start + short(start + 4)?;
    let mut best: Option<(u8, String)> = None;
    for i in 0..short(start + 2)? {
        let at = start + 6 + i * 12;
        let (platform, language, id, length, offset) = (short(at)?, short(at + 4)?, short(at + 6)?, short(at + 8)?, short(at + 10)?);
        // 16 is the whole family, 1 the family of four older programs know.
        let rank = match (platform, id) { (3, 16) => 4, (3, 1) => 2, (1, 16) => 1, (1, 1) => 0, _ => continue } + u8::from(platform == 3 && language == 0x409);
        let Some(raw) = file.get(texts + offset..texts + offset + length) else { continue };
        let text = if platform == 3 { String::from_utf16_lossy(&raw.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect::<Vec<_>>()) } else { raw.iter().map(|&b| if b.is_ascii() { b as char } else { '?' }).collect() };
        if !text.trim().is_empty() && best.as_ref().is_none_or(|(r, _)| rank > *r) { best = Some((rank, text.trim().chars().take(80).collect())); }
    }
    best.map(|(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_our_own_fonts() {
        let find = |part: &str| winthemr_theme::builtin::fonts().find(|(n, _)| n.contains(part)).and_then(|(_, b)| family(b));
        assert_eq!(find("Federo-Regular").as_deref(), Some("Federo"));
        assert_eq!(find("ZillaSlab-Bold").as_deref(), Some("Zilla Slab"));
        for broken in [&b""[..], b"\0\x01\0\0", &[255; 64]] { assert_eq!(family(broken), None); }
    }
}
