//! Every installed app with its picture, for the studio's list of icons.
use super::{icon, installed};
use serde::Serialize;
use winthemr_theme::iconpack;

/// Large enough for the studio's tiles on a sharp screen.
const SIZE: u32 = 48;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// What a theme's icon pack calls it, see `iconpack::key`.
    pub key: String,
    pub name: String,
    /// The kind of app whose picture it gets from a pack.
    pub role: Option<&'static str>,
    /// The icon Windows shows, as a `data:` address.
    pub icon: Option<String>,
}

/// Sorted by name. COM must be ready.
pub fn list() -> windows::core::Result<Vec<Entry>> {
    let mut entries: Vec<Entry> = vec![];
    for app in installed::list()? {
        let Some(key) = iconpack::key(&app.id, app.exe.as_deref()) else { continue };
        // Several shortcuts to one program share its picture.
        if entries.iter().any(|e| e.key == key) { continue; }
        let role = iconpack::role(&app.id).or_else(|| iconpack::role(app.exe.as_deref()?));
        let png = icon::load(&app.id, SIZE).ok().and_then(|i| winthemr_system::to_png(i.width, i.height, &i.bgra).ok());
        entries.push(Entry { key, name: app.name, role, icon: png.map(|p| format!("data:image/png;base64,{}", base64(&p))) });
    }
    Ok(entries)
}

fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = part.iter().chain(&[0, 0]).take(3).fold(0u32, |n, b| n << 8 | u32::from(*b));
        for i in 0..4 { out.push(if i <= part.len() { SIGNS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_base64() {
        for (text, code) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")] { assert_eq!(base64(text.as_bytes()), code); }
    }

    #[test]
    fn real_apps_have_pictures() {
        super::super::watch::init_com();
        let all = list().unwrap();
        let with = all.iter().filter(|e| e.icon.is_some()).count();
        assert!(all.len() > 5 && with * 10 >= all.len() * 9, "{with} of {} apps have a picture", all.len());
        assert!(all.iter().any(|e| e.role == Some("files")), "File Explorer is there");
    }
}
