//! What a look from somebody else may do. Everything a look can open, and every
//! other look it can switch to, is decided here and nowhere else: when a
//! `.winthemr` file is added, when the engine shows a look, and once more when
//! something is about to be opened. Lists say what is fine; the rest is not.
use crate::{package::check_name, scene::{Do, Look, Rule}, Action, Content, LaunchItem, Layer, Theme, Wallpaper};

/// Apps that open with nothing but their name. Whatever could follow the colon
/// is up to each app, and some of them run what they are given.
const APP_LINKS: &[&str] = &["browser:", "mailto:", "ms-settings:", "ms-photos:", "ms-windows-store:", "ms-phone:", "ms-clock:", "ms-calculator:", "calculator:", "ms-paint:", "mspaint:",
    "ms-screenclip:", "microsoft.windows.camera:", "outlookcal:", "outlookmail:", "bingmaps:", "bingweather:", "mswindowsmusic:", "mswindowsvideo:", "xbox:", "spotify:", "steam:", "discord:", "slack:",
    "msteams:", "whatsapp:", "com.epicgames.launcher:"];
/// Folders every PC has.
const FOLDERS: &[&str] = &["personal", "desktop", "downloads", "my music", "my pictures", "my video", "3d objects", "favorites", "links", "recent", "screenshots", "camera roll", "savedgames",
    "recyclebinfolder", "mycomputerfolder", "networkplacesfolder", "appsfolder", "onedrive"];
/// Programs that end the session as soon as they start.
const ENDS_SESSION: &[&str] = &["logoff.exe", "shutdown.exe", "tsdiscon.exe", "bootim.exe"];
/// Files that run something. Only asked about files the person chose themselves.
const RUNS: &[&str] = &["bat", "cmd", "com", "pif", "scr", "ps1", "psm1", "psc1", "vbs", "vbe", "vb", "js", "jse", "ws", "wsf", "wsh", "hta", "msc", "msi", "msp", "mst", "cpl", "chm", "hlp", "reg", "inf", "lnk", "url",
    "website", "jar", "jnlp", "scf", "sct", "gadget", "application", "appref-ms", "appinstaller", "appx", "msix", "settingcontent-ms", "library-ms", "searchconnector-ms", "search-ms", "theme", "themepack",
    "deskthemepack", "msstyles", "diagcab", "iso", "img", "vhd", "vhdx", "dll", "ocx", "sys", "drv", "py", "pyw", "rdp", "xll"];

/// Whether a look may bring this target along: an app every PC may have, a
/// known folder, a settings page or a web address. Nothing with a path.
pub fn may_share(target: &str) -> bool {
    if target.is_empty() || target.len() > 1024 || target != target.trim() || !target.chars().all(plain) { return false; }
    let lower = target.to_ascii_lowercase();
    if APP_LINKS.contains(&lower.as_str()) { return true; }
    if let Some(rest) = lower.strip_prefix("https://").or(lower.strip_prefix("http://")) { return web(rest); }
    if let Some(page) = lower.strip_prefix("ms-settings:") { return page.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'); }
    if let Some(address) = lower.strip_prefix("mailto:") { return address.split_once('@').is_some_and(|(name, host)| word(name, "._+-") && web_host(host)); }
    if let Some(game) = lower.strip_prefix("steam://rungameid/") { return !game.is_empty() && game.bytes().all(|b| b.is_ascii_digit()); }
    if let Some(place) = lower.strip_prefix("steam://open/") { return word(place, ""); }
    if let Some(game) = lower.strip_prefix("com.epicgames.launcher://apps/") { return word(game.strip_suffix("?action=launch&silent=true").unwrap_or(game), "%"); }
    if let Some(app) = lower.strip_prefix("shell:appsfolder\\") { return app_id(app); }
    if let Some(folder) = lower.strip_prefix("shell:") { return FOLDERS.contains(&folder); }
    // `Family_publisher!App`, or a program by its bare name.
    if lower.contains('!') { return !lower.contains(['\\', '{']) && app_id(&lower); }
    lower.ends_with(".exe") && word(&lower, " ._+-()") && lower.starts_with(char::is_alphanumeric) && !ENDS_SESSION.contains(&lower.as_str())
}

/// Whether the person may be asked about it. They can add a file of this PC to
/// a look they got from somebody, and that has to keep working.
pub fn may_ask(target: &str) -> bool {
    if may_share(target) { return true; }
    let b = target.as_bytes();
    let on_drive = b.len() > 3 && b[0].is_ascii_alphabetic() && &b[1..3] == b":\\" && target.len() <= 1024;
    let Some(path) = target.get(3..).filter(|_| on_drive) else { return false };
    let name = path.rsplit('\\').next().unwrap_or("").to_lowercase();
    let runs = name.rsplit_once('.').is_some_and(|(_, e)| RUNS.contains(&e)) || ENDS_SESSION.contains(&name.as_str());
    !runs && !path.starts_with('\\') && !path.ends_with(['.', ' ']) && !path.chars().any(|c| hidden(c) || matches!(c, '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '%'))
}

/// Whether a look may switch to this one: a look of the library or a built-in
/// one by its id, never a folder somewhere.
pub fn theme_id(id: &str) -> bool { slug(id.strip_prefix("builtin:").unwrap_or(id)) }

pub(crate) fn slug(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && check_name(id).is_ok() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A server on the internet by its name. Numbers and names without a dot are
/// things at home or at work, which no stranger's look has any business with.
pub fn web_host(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    let good = |l: &&str| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let last = labels.last().copied().unwrap_or("").to_lowercase();
    host.len() <= 253 && labels.len() > 1 && labels.iter().all(good) && last.starts_with(|c: char| c.is_ascii_lowercase())
        && !["local", "localhost", "internal", "intranet", "lan", "home", "corp", "arpa"].contains(&last.as_str())
}

/// What comes after `https://`. A name before an `@` would hide the real host.
fn web(rest: &str) -> bool {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, port) = rest[..end].split_once(':').unwrap_or((&rest[..end], "443"));
    web_host(host) && port.parse::<u16>().is_ok_and(|p| p > 0) && !rest.contains(['\\', ' '])
}

/// A name inside `shell:AppsFolder`, which only holds installed apps.
fn app_id(id: &str) -> bool {
    let name = id.rsplit('\\').next().unwrap_or("");
    !name.is_empty() && !id.starts_with('\\') && !id.contains("..") && !id.contains("\\\\") && word(id, " ._!+-()&,'{}\\") && !ENDS_SESSION.contains(&name)
}

fn word(text: &str, also: &str) -> bool { !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || also.contains(c)) }
fn plain(c: char) -> bool { !hidden(c) && (c.is_alphanumeric() || c.is_ascii_graphic() || c == ' ') && !matches!(c, '"' | '<' | '>' | '|' | '^' | '`') }

/// Characters nobody sees, or that turn the text around them the other way.
fn hidden(c: char) -> bool {
    c.is_control() || matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}')
}

/// A name from a look, for a question to the person: one line, no more than
/// `most` characters, and no quotes or hidden signs to fake more text with.
pub fn one_line(text: &str, most: usize) -> String {
    let clean: String = text.chars().take(4096).map(|c| if hidden(c) || c.is_whitespace() { ' ' } else if matches!(c, '"' | '“' | '”' | '„') { '\'' } else { c }).collect();
    let words = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= most { return words; }
    words.chars().take(most.saturating_sub(1)).chain(['…']).collect()
}

/// Takes away everything `may_open` does not allow, and switches to looks that
/// are not named by an id. The rest of the look stays as it is. Returns what
/// was taken away, each once.
pub fn disarm(theme: &mut Theme, may_open: fn(&str) -> bool) -> Vec<String> {
    let mut gone: Vec<String> = vec![];
    for action in actions(theme) {
        let bad = match action { Action::Open { target } if !may_open(target) => target, Action::ApplyTheme { id } if !theme_id(id) => id, _ => continue };
        // An empty one is only unfinished.
        let name = one_line(bad, 80);
        if !name.is_empty() && !gone.contains(&name) { gone.push(name); }
        *action = Action::None;
    }
    gone
}

/// Every place in a look that can hold an action.
fn actions(theme: &mut Theme) -> Vec<&mut Action> {
    let mut all: Vec<&mut Action> = vec![];
    for widget in &mut theme.widgets { in_layers(&mut widget.layers, &mut all); }
    // Both sides of a look that changes with the day.
    for slot in theme.wallpapers.iter_mut().chain(theme.day_night.iter_mut().flat_map(|d| &mut d.other.wallpapers)) {
        let Wallpaper::Scene(scene) = &mut slot.source else { continue };
        let scene = &mut **scene;
        for actor in &mut scene.actors { if let Look::Layers { layers } = &mut actor.look { in_layers(layers, &mut all); } }
        in_rules(&mut scene.rules, &mut all);
    }
    in_rules(&mut theme.rules, &mut all);
    in_items(&mut theme.dock.items, &mut all);
    in_items(&mut theme.start.pinned, &mut all);
    all.extend(theme.hotkeys.iter_mut().map(|h| &mut h.action));
    all
}
fn in_layers<'a>(layers: &'a mut [Layer], all: &mut Vec<&'a mut Action>) {
    for layer in layers {
        all.extend(&mut layer.on_click);
        if let Content::Launcher { items, .. } = &mut layer.content { in_items(items, all); }
    }
}
fn in_items<'a>(items: &'a mut [LaunchItem], all: &mut Vec<&'a mut Action>) { all.extend(items.iter_mut().map(|i| &mut i.action)); }
fn in_rules<'a>(rules: &'a mut [Rule], all: &mut Vec<&'a mut Action>) {
    for step in rules.iter_mut().flat_map(|r| &mut r.run) { if let Do::Act { action } = &mut step.what { all.push(action); } }
}

/// Keeps a look from asking until somebody says yes just to make it stop.
#[derive(Debug, Default)]
pub struct Patience { refused: u32 }
impl Patience {
    const MOST: u32 = 3;
    /// After three times no in a row the answer to everything else is no.
    pub fn is_over(&self) -> bool { self.refused >= Self::MOST }
    pub fn answered(&mut self, yes: bool) { self.refused = if yes { 0 } else { self.refused.saturating_add(1) }; }
}

/// More than any real pointer or icon needs.
pub const MOST_POINTER_BYTES: u64 = 32 << 20;

/// Pointers and icons go to Windows' own readers, some of them deep inside
/// Windows, which have had holes before. Only files whose every part is where it
/// says get that far. Other kinds of files are not looked at.
pub fn sound_picture(extension: &str, bytes: &[u8]) -> bool {
    match extension { "cur" => pictures(bytes, 2), "ico" => pictures(bytes, 1), "ani" => animation(bytes).unwrap_or(false), _ => true }
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> { Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?).into()) }
fn u32_at(b: &[u8], at: usize) -> Option<usize> { usize::try_from(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?)).ok() }
/// The largest side a picture may have, and the most pictures or frames.
const SIDE: usize = 1024;
const COUNT: usize = 1000;

/// A `.cur` (2) or `.ico` (1) file: a list, then the pictures it points at.
fn pictures(b: &[u8], kind: usize) -> bool {
    let count = u16_at(b, 4).unwrap_or(0);
    let head = 6 + 16 * count;
    (u16_at(b, 0), u16_at(b, 2)) == (Some(0), Some(kind)) && (1..=COUNT).contains(&count) && (0..count).all(|i| {
        let at = 6 + 16 * i;
        let (Some(size), Some(from)) = (u32_at(b, at + 8), u32_at(b, at + 12)) else { return false };
        from >= head && from.checked_add(size).and_then(|end| b.get(from..end)).is_some_and(|p| picture(p).unwrap_or(false))
    })
}

/// One picture: a whole PNG, or a bitmap with all of its pixels.
fn picture(p: &[u8]) -> Option<bool> {
    let side = |n: usize| (1..=SIDE).contains(&n);
    if p.starts_with(b"\x89PNG\r\n\x1a\n") {
        let number = |at: usize| Some(u32::from_be_bytes(p.get(at..at + 4)?.try_into().ok()?) as usize);
        return Some(p.get(12..16)? == b"IHDR" && side(number(16)?) && side(number(20)?));
    }
    // The height counts the picture and the mask below it.
    let (width, height, bits, colors) = (u32_at(p, 4)?, u32_at(p, 8)?, u16_at(p, 14)?, u32_at(p, 32)?);
    if u32_at(p, 0)? != 40 || !side(width) || height % 2 != 0 || !side(height / 2) || u32_at(p, 16)? != 0 { return Some(false); }
    let palette = match bits { 1 | 4 | 8 if colors <= 1 << bits => if colors == 0 { 1 << bits } else { colors }, 16 | 24 | 32 if colors <= 256 => colors, _ => return Some(false) };
    let row = |bits: usize| (width * bits).div_ceil(32) * 4;
    // Some programs leave the mask out when the colours have their own alpha.
    let mask = if bits == 32 { 0 } else { row(1) };
    Some(p.len() >= 40 + palette * 4 + (row(bits) + mask) * (height / 2))
}

/// An `.ani` file: chunks inside chunks. A header chunk longer than its 36
/// bytes once was a way into Windows (CVE-2007-0038).
fn animation(b: &[u8]) -> Option<bool> {
    let inside = b.get(8..8 + u32_at(b, 4)?.min(b.len().checked_sub(8)?))?;
    if !b.starts_with(b"RIFF") || !inside.starts_with(b"ACON") { return Some(false); }
    let (mut head, mut frames) = (None, 0);
    let mut lists = vec![];
    for (name, data) in chunks(&inside[4..])? {
        match name {
            b"anih" => {
                // Frames, steps and flags; the first flag says the frames are pointers.
                if data.len() != 36 || head.is_some() { return Some(false); }
                head = Some((u32_at(data, 4)?, u32_at(data, 8)?, u32_at(data, 32)? & 1 == 1));
            }
            b"rate" | b"seq " => lists.push((name == b"seq ", data)),
            b"LIST" if data.starts_with(b"fram") => for (name, icon) in chunks(&data[4..])? {
                if name != b"icon" || !(pictures(icon, 2) || pictures(icon, 1)) { return Some(false); }
                frames += 1;
            },
            _ => {}
        }
    }
    let Some((count, steps, are_pointers)) = head else { return Some(false) };
    let fits = |(order, data): &(bool, &[u8])| data.len() == steps * 4 && (!order || (0..steps).all(|i| u32_at(data, i * 4).is_some_and(|f| f < count)));
    Some(are_pointers && (1..=COUNT).contains(&count) && count == frames && (1..=COUNT).contains(&steps) && lists.iter().all(fits))
}

/// The parts of a RIFF file by name. `None` when one is longer than its place.
fn chunks(mut b: &[u8]) -> Option<Vec<(&[u8], &[u8])>> {
    let mut all = vec![];
    while b.len() >= 8 {
        let size = u32_at(b, 4)?;
        all.push((&b[..4], b.get(8..size.checked_add(8)?)?));
        // Parts start at even places.
        b = b.get(8 + size + size % 2..).unwrap_or(&[]);
    }
    Some(all)
}

#[cfg(test)]
#[path = "safe_tests.rs"]
mod tests;
