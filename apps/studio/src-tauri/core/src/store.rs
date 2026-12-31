//! The library: one folder per theme with `theme.json` and `assets`.
//!
//! An empty file named `mine` marks a theme that was made on this PC. The
//! engine lets those open things without asking, so a theme that came from
//! someone else must never get one, and neither may a copy of it.
use crate::{fonts::{self, family, is_font, Font}, words, Result};
use serde::Serialize;
use std::{collections::BTreeMap, fs, hash::Hasher, path::{Path, PathBuf}, sync::atomic::{AtomicU32, Ordering}, time::SystemTime};
use winthemr_theme::{builtin, load_dir, pack, package::ASSET_EXTENSIONS, resolve_asset, safe, unpack, validate_in, Asset, Problem, Theme};

const MINE: &str = "mine";
/// Prefix of the root name a page uses for a file it is only looking at.
const INCOMING: &str = "incoming-";
/// Prefix of the root name of a picture that a look is being made from. The dot
/// keeps it apart from every theme, whose ids have none.
const HELD: &str = "held.";
/// Pictures the page and the engine can both show.
pub const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg"];
const MAX_ASSET: u64 = 300 << 20;
const TOO_BIG: &str = "That file is over 300 MB.";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Incoming { pub token: String, pub file: String, pub bytes: u64, pub files: BTreeMap<&'static str, usize>, pub theme: Theme, pub problems: Vec<Problem>,
    /// What it wanted to open but may not, for people to read.
    pub left_out: Vec<String>, pub replaces: bool }

/// A picture of this PC that has been looked at but belongs to no look yet.
#[derive(Debug, Serialize)]
pub struct Held { /** Where the page finds it. */ pub root: String, pub asset: String, /** What the file was called. */ pub name: String, /** How many came along and were left alone. */ pub others: usize }

/// Ids of the look on the desktop, and of one that was put away when the engine ended.
#[derive(Debug, Default, PartialEq, serde::Serialize)]
pub struct Applied { pub on: Option<String>, pub resting: Option<String> }

pub struct Store { data: PathBuf }

impl Store {
    /// Opens the data folder and clears what an earlier run left behind.
    pub fn open(data: PathBuf) -> Self {
        let store = Self { data };
        for folder in ["incoming", "removed"] { let _ = fs::remove_dir_all(store.data.join(folder)); }
        store
    }
    pub fn default_folder() -> PathBuf {
        if let Some(dir) = std::env::var_os("WINTHEMR_DATA").filter(|v| !v.is_empty()) { return dir.into(); }
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("WinThemr")
    }
    pub fn data(&self) -> &Path { &self.data }
    fn library(&self) -> PathBuf { self.data.join("library") }
    fn folder(&self, id: &str) -> Result<PathBuf> { check_id(id)?; Ok(self.library().join(id)) }

    /// The folder that asset paths of `root` start from. It need not exist:
    /// built-in themes have none and only use `builtin:` assets.
    pub fn root(&self, root: &str) -> Result<PathBuf> {
        if let Some(number) = root.strip_prefix(HELD) { check_id(number)?; return Ok(self.data.join("incoming").join(format!("held-{number}"))); }
        match root.strip_prefix(INCOMING) {
            Some(token) => { check_id(token)?; Ok(self.data.join("incoming").join(token)) }
            None if root == "-" || root.is_empty() => Ok(self.data.join("none")),
            None => self.folder(root),
        }
    }

    /// Where the engine should look for a theme's files. Empty means "made by
    /// WinThemr", which the engine trusts, so only an untouched one gets that.
    pub fn engine_root(&self, theme: &Theme) -> Result<String> {
        let folder = self.folder(&theme.meta.id)?;
        let same = |t: &Theme| serde_json::to_string(t).ok() == serde_json::to_string(theme).ok();
        if !folder.is_dir() && builtin::themes().iter().any(|t| t.meta.id == theme.meta.id && same(t)) { return Ok(String::new()); }
        Ok(folder.to_string_lossy().into_owned())
    }

    /// Newest first. A broken folder is skipped, not fatal.
    pub fn list(&self) -> Vec<Theme> {
        let mut found: Vec<(SystemTime, Theme)> = fs::read_dir(self.library()).into_iter().flatten().flatten().filter_map(|entry| {
            let id = entry.file_name().into_string().ok().filter(|id| check_id(id).is_ok())?;
            let mut theme = load_dir(entry.path()).inspect_err(|e| eprintln!("{id}: {e}")).ok()?;
            theme.meta.id = id;
            let changed = fs::metadata(entry.path().join("theme.json")).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
            Some((changed, theme))
        }).collect();
        found.sort_by_key(|f| std::cmp::Reverse(f.0));
        found.into_iter().map(|(_, theme)| theme).collect()
    }

    /// What the engine remembers.
    pub fn applied(&self) -> Applied {
        let state: serde_json::Value = fs::read(self.data.join("state.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let id = |at: &str| state.pointer(at)?.as_str().map(str::to_owned);
        Applied { on: id("/theme/meta/id"), resting: id("/resting/theme/meta/id") }
    }

    pub fn save(&self, theme: &Theme) -> Result<()> {
        let folder = self.folder(&theme.meta.id)?;
        if !folder.is_dir() { return Err("That theme is no longer in your library.".into()); }
        write_theme(&folder, theme)
    }

    /// Copies a theme and its files; `theme` already carries the new id. A look
    /// from a picture comes from where `hold` put that picture.
    pub fn duplicate(&self, from: &str, theme: &Theme) -> Result<()> {
        let held = from.starts_with(HELD);
        let (source, target) = (if held { self.root(from)? } else { self.folder(from)? }, self.folder(&theme.meta.id)?);
        if held && !source.is_dir() { return Err("That picture is no longer there. Please choose it again.".into()); }
        if target.exists() { return Err("There is already a theme with that name.".into()); }
        let copy = || -> Result<()> {
            fs::create_dir_all(&target).map_err(words)?;
            if source.is_dir() { copy_files(&source.join("assets"), &target.join("assets"))?; }
            write_theme(&target, theme)?;
            // Only what WinThemr made or this person made; not a look that has just been removed.
            let built_in = !source.is_dir() && builtin::themes().iter().any(|t| t.meta.id == from);
            if built_in || held || source.join(MINE).is_file() { fs::write(target.join(MINE), "").map_err(words)?; }
            Ok(())
        };
        copy().inspect_err(|_| { let _ = fs::remove_dir_all(&target); })
    }

    /// Puts a theme aside. It is really gone after the next start.
    pub fn remove(&self, id: &str) -> Result<()> {
        let (folder, aside) = (self.folder(id)?, self.data.join("removed").join(id));
        if !folder.is_dir() { return Ok(()); }
        let _ = fs::remove_dir_all(&aside);
        fs::create_dir_all(self.data.join("removed")).and_then(|()| fs::rename(folder, aside)).map_err(words)
    }
    pub fn bring_back(&self, id: &str) -> Result<()> {
        let folder = self.folder(id)?;
        if folder.exists() { return Err("There is already a theme with that name.".into()); }
        fs::rename(self.data.join("removed").join(id), folder).map_err(words)
    }

    pub fn fonts(&self, root: &str) -> Result<Vec<Font>> { Ok(fonts::list(&self.root(root)?)) }

    pub fn asset(&self, root: &str, reference: &str) -> Result<Asset> { resolve_asset(self.root(root)?, reference).map_err(words) }

    pub fn asset_text(&self, root: &str, reference: &str) -> Result<String> {
        String::from_utf8(self.asset(root, reference)?.bytes().map_err(words)?.into_owned()).map_err(|_| "That file is not text.".into())
    }

    /// Stores a file in a theme and returns its reference. The name carries a
    /// hash of the content, so undo can go back to an earlier version of it.
    pub fn add_asset(&self, root: &str, name: &str, bytes: &[u8]) -> Result<String> {
        let folder = self.folder(root)?;
        if !folder.is_dir() { return Err("That theme is no longer in your library.".into()); }
        put(&folder, name, bytes)
    }

    /// Copies the first picture of `paths` to where the page can look at it.
    /// Nothing is added to the library before somebody wants that look.
    pub fn hold(&self, paths: &[PathBuf]) -> Result<Held> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let kind = |p: &Path| p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let path = paths.iter().find(|p| PICTURES.contains(&kind(p).as_str())).ok_or("WinThemr makes looks from JPG, PNG, WebP, GIF, BMP and SVG pictures.")?;
        let bytes = read(path)?;
        let root = format!("{HELD}{}", NEXT.fetch_add(1, Ordering::Relaxed));
        let asset = put(&self.root(&root)?, &path.file_name().unwrap_or_default().to_string_lossy(), &bytes)?;
        Ok(Held { root, asset, name: path.file_stem().unwrap_or_default().to_string_lossy().into_owned(), others: paths.len() - 1 })
    }

    /// Copies a file from this PC into a theme.
    pub fn add_file(&self, root: &str, path: &Path) -> Result<String> {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        hashed_name(&name, &[])?; // Says so before reading a file it can't use.
        self.add_asset(root, &name, &read(path)?)
    }

    /// Unpacks a shared file beside the library to look at it.
    pub fn look_at(&self, file: &Path) -> Result<Incoming> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let token = format!("{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let folder = self.root(&format!("{INCOMING}{token}"))?;
        let mut theme = unpack(file, &folder).map_err(words)?;
        if check_id(&theme.meta.id).is_err() { theme.meta.id = "shared-theme".into(); }
        // Every shared file comes through here, so this is where it loses what
        // it may not do, before anything shows it or keeps it.
        let problems = validate_in(&theme, &folder);
        let left_out = safe::disarm(&mut theme, safe::may_share);
        write_theme(&folder, &theme)?;
        Ok(Incoming {
            file: file.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            bytes: fs::metadata(file).map(|m| m.len()).unwrap_or(0),
            files: { let mut n = BTreeMap::new(); count_files(&folder.join("assets"), &mut n); n },
            problems, left_out,
            replaces: self.replaceable(&theme.meta.id),
            token, theme,
        })
    }
    /// A newer copy of a shared theme replaces the old one. A theme made here
    /// is never lost that way.
    fn replaceable(&self, id: &str) -> bool { let f = self.library().join(id); f.is_dir() && !f.join(MINE).is_file() }

    pub fn accept(&self, token: &str) -> Result<Theme> {
        let folder = self.root(&format!("{INCOMING}{token}"))?;
        let mut theme = load_dir(&folder).map_err(words)?;
        if check_id(&theme.meta.id).is_err() { theme.meta.id = "shared-theme".into(); }
        let wanted = theme.meta.id.clone();
        let built_in = |id: &str| builtin::themes().iter().any(|t| t.meta.id == id);
        let mut n = 1;
        while built_in(&theme.meta.id) || self.library().join(&theme.meta.id).exists() && !self.replaceable(&theme.meta.id) {
            n += 1;
            theme.meta.id = format!("{}-{n}", wanted.chars().take(56).collect::<String>());
        }
        write_theme(&folder, &theme)?;
        let target = self.folder(&theme.meta.id)?;
        fs::create_dir_all(self.library()).map_err(words)?;
        // Keep the old version until the new one is in place.
        let old = self.data.join("incoming").join(format!("old-{token}"));
        let had = target.is_dir();
        if had { fs::rename(&target, &old).map_err(words)?; }
        if let Err(e) = fs::rename(&folder, &target) {
            if had { let _ = fs::rename(&old, &target); }
            return Err(words(e));
        }
        let _ = fs::remove_dir_all(&old);
        Ok(theme)
    }
    pub fn refuse(&self, token: &str) -> Result<()> { let _ = fs::remove_dir_all(self.root(&format!("{INCOMING}{token}"))?); Ok(()) }

    /// Writes one `.winthemr` file, leaving out files the theme no longer uses.
    pub fn export(&self, theme: &Theme, preview: Option<&[u8]>, out: &Path) -> Result<()> {
        let source = self.folder(&theme.meta.id)?;
        let staging = self.data.join("incoming").join(format!("export-{}", std::process::id()));
        let _ = fs::remove_dir_all(&staging);
        let work = || -> Result<()> {
            fs::create_dir_all(&staging).map_err(words)?;
            if source.is_dir() { copy_files(&source.join("assets"), &staging.join("assets"))?; }
            write_theme(&staging, theme)?;
            tidy(&staging);
            if let Some(png) = preview { fs::write(staging.join("preview.png"), png).map_err(words)?; }
            pack(&staging, out).map_err(words)
        };
        let result = work();
        let _ = fs::remove_dir_all(&staging);
        result
    }

    /// Deletes earlier versions of edited files. Only at the start, when no
    /// undo can want them back.
    pub fn tidy_all(&self) { for entry in fs::read_dir(self.library()).into_iter().flatten().flatten() { tidy(&entry.path()); } }
}

/// Ids become folder names, so they stay plain.
fn check_id(id: &str) -> Result<()> {
    let plain = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let device = ["con", "prn", "aux", "nul"].contains(&id) || id.len() == 4 && (id.starts_with("com") || id.starts_with("lpt")) && id.as_bytes()[3].is_ascii_digit();
    if plain && !device { Ok(()) } else { Err("That theme has an unusable id.".into()) }
}

/// Stores a file in a folder's `assets` and returns its reference.
fn put(folder: &Path, name: &str, bytes: &[u8]) -> Result<String> {
    if bytes.len() as u64 > MAX_ASSET { return Err(TOO_BIG.into()); }
    let reference = format!("assets/{}", hashed_name(name, bytes)?);
    let path = folder.join(&reference);
    if !path.is_file() {
        fs::create_dir_all(folder.join("assets")).map_err(words)?;
        write_whole(&path, bytes)?;
    }
    Ok(reference)
}

/// Reads a file of this PC, unless it is more than a theme can hold.
fn read(path: &Path) -> Result<Vec<u8>> {
    let info = fs::metadata(path).map_err(words)?;
    if !info.is_file() { return Err("Drop files, not folders.".into()); }
    if info.len() > MAX_ASSET { return Err(TOO_BIG.into()); }
    fs::read(path).map_err(words)
}

fn hashed_name(name: &str, bytes: &[u8]) -> Result<String> {
    let (stem, extension) = name.rsplit_once('.').ok_or("That file has no type.")?;
    let extension = extension.to_lowercase();
    if !ASSET_EXTENSIONS.contains(&extension.as_str()) { return Err(format!("A theme can't hold .{extension} files.")); }
    let mut clean: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    if let Some(cut) = hash_at(&clean) { clean.truncate(cut); }
    let clean: String = clean.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-").chars().take(40).collect();
    let mut hash = std::hash::DefaultHasher::new();
    hash.write(bytes);
    Ok(format!("{}-{:08x}.{extension}", if clean.is_empty() { "file" } else { &clean }, hash.finish() as u32))
}
/// Where our own `-1234abcd` ending starts.
fn hash_at(stem: &str) -> Option<usize> {
    let (rest, hash) = stem.rsplit_once('-')?;
    (hash.len() == 8 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(rest.len())
}

fn tidy(folder: &Path) {
    let Ok(json) = fs::read_to_string(folder.join("theme.json")) else { return };
    for entry in fs::read_dir(folder.join("assets")).into_iter().flatten().flatten() {
        let Ok(name) = entry.file_name().into_string() else { continue };
        let ours = name.rsplit_once('.').is_some_and(|(stem, _)| hash_at(stem).is_some());
        // Texts name a font by its family, not by its file.
        let wanted = || is_font(&name) && fs::read(entry.path()).ok().and_then(|b| family(&b)).is_none_or(|f| json.contains(serde_json::to_string(&f).unwrap_or_default().trim_matches('"')));
        if ours && !json.contains(&name) && !wanted() { let _ = fs::remove_file(entry.path()); }
    }
}

fn write_theme(folder: &Path, theme: &Theme) -> Result<()> { write_whole(&folder.join("theme.json"), &serde_json::to_vec_pretty(theme).map_err(words)?) }

/// A crash half-way leaves the old file, never half a file.
fn write_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    let aside = path.with_extension("part");
    fs::write(&aside, bytes).and_then(|()| fs::rename(&aside, path)).map_err(|e| { let _ = fs::remove_file(&aside); words(e) })
}

fn copy_files(from: &Path, to: &Path) -> Result<()> {
    let Ok(entries) = fs::read_dir(from) else { return Ok(()) };
    fs::create_dir_all(to).map_err(words)?;
    for entry in entries.flatten() {
        let kind = entry.file_type().map_err(words)?;
        if kind.is_dir() { copy_files(&entry.path(), &to.join(entry.file_name()))?; }
        else if kind.is_file() { fs::copy(entry.path(), to.join(entry.file_name())).map_err(words)?; }
    }
    Ok(())
}

/// How many files of each kind.
fn count_files(folder: &Path, out: &mut BTreeMap<&'static str, usize>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() { count_files(&path, out); continue; }
        let kind = match path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" | "ico" => "picture", "wav" | "ogg" | "mp3" | "m4a" | "flac" => "sound",
            "ttf" | "otf" | "woff2" => "font", "mp4" | "webm" | "mkv" => "video", "cur" | "ani" => "pointer", "hlsl" => "shader", _ => "other",
        };
        *out.entry(kind).or_default() += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(PathBuf);
    impl Temp { fn new(name: &str) -> Self { let p = std::env::temp_dir().join(format!("studio-{name}-{}", std::process::id())); let _ = fs::remove_dir_all(&p); fs::create_dir_all(&p).unwrap(); Self(p) } }
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    fn theme(id: &str) -> Theme { let mut t = Theme::default(); t.meta.id = id.into(); t.meta.name = id.into(); t }
    fn started(name: &str) -> (Temp, Store) { let t = Temp::new(name); let s = Store::open(t.0.join("data")); (t, s) }

    #[test]
    fn ids_cannot_leave_the_library() {
        let (_t, s) = started("ids");
        for bad in ["", "..", "a/b", "a\\b", "C:", "con", "com1", "Upper", "a.b", &"x".repeat(65)] { assert!(s.root(bad).is_err() || bad.is_empty(), "{bad}"); assert!(s.duplicate("linen", &theme(bad)).is_err(), "{bad}"); }
        assert!(s.root("incoming-../x").is_err());
        assert!(s.asset("-", "../state.json").is_err() && s.asset("-", "builtin:shader/aurora").is_ok());
    }

    #[test]
    fn edits_keep_earlier_files_until_the_next_start() {
        let (_t, s) = started("assets");
        let mut t = theme("mine");
        s.duplicate("linen", &t).unwrap();
        let one = s.add_asset("mine", "My Shader.HLSL", b"one").unwrap();
        let two = s.add_asset("mine", one.strip_prefix("assets/").unwrap(), b"two").unwrap();
        assert!(one.starts_with("assets/my-shader-") && two.starts_with("assets/my-shader-") && one != two && one.len() == two.len(), "{one} {two}");
        assert_eq!(s.asset_text("mine", &one).unwrap(), "one");
        t.lock_screen.image = Some(two.clone());
        s.save(&t).unwrap();
        s.tidy_all();
        assert!(s.asset_text("mine", &one).is_err() && s.asset_text("mine", &two).is_ok());
        assert!(s.add_asset("mine", "run.exe", b"MZ").is_err() && s.add_asset("mine", "none", b"").is_err() && s.add_asset("gone", "a.png", b"").is_err());
    }

    #[test]
    fn a_picture_is_only_kept_with_the_look_made_from_it() {
        let (t, s) = started("held");
        let file = |name: &str| { let p = t.0.join(name); fs::write(&p, b"\x89PNG\r\n\x1a\nsky").unwrap(); p };
        let (song, sky, sea) = (file("song.mp3"), file("Blue Sky.PNG"), file("sea.png"));
        let held = s.hold(&[song.clone(), sky, sea]).unwrap();
        assert!(held.root.starts_with(HELD) && held.asset.starts_with("assets/blue-sky-") && held.name == "Blue Sky" && held.others == 2, "{held:?}");
        assert!(s.asset(&held.root, &held.asset).is_ok() && s.list().is_empty());
        s.duplicate(&held.root, &theme("blue-sky")).unwrap();
        assert!(s.asset("blue-sky", &held.asset).is_ok() && s.library().join("blue-sky").join(MINE).is_file());
        assert!(s.hold(&[song]).is_err() && s.hold(&[t.0.clone()]).is_err() && s.hold(&[]).is_err());
        assert!(s.root("held.../x").is_err() && s.duplicate("held.none", &theme("other")).is_err() && !s.library().join("other").exists());
    }

    #[test]
    fn only_themes_made_here_are_trusted() {
        let (t, s) = started("trust");
        let marked = |id: &str| s.library().join(id).join(MINE).is_file();
        s.duplicate("linen", &theme("my-quiet")).unwrap();
        assert!(marked("my-quiet"));
        let file = t.0.join("x.winthemr");
        let mut shared = s.list().remove(0); shared.meta.id = "from-a-friend".into();
        s.export(&shared, Some(b"\x89PNG\r\n\x1a\n"), &file).unwrap();
        let seen = s.look_at(&file).unwrap();
        assert!(!seen.replaces && seen.file == "x.winthemr" && seen.bytes > 0);
        assert!(s.list().len() == 1, "looking changes nothing");
        s.accept(&seen.token).unwrap();
        assert!(!marked("from-a-friend"));
        s.duplicate("from-a-friend", &theme("copy")).unwrap();
        assert!(!marked("copy"), "a copy is still from a friend");
        assert_eq!(s.engine_root(&theme("copy")).unwrap(), s.library().join("copy").to_string_lossy());
        // Again: now it replaces. Over a theme made here it gets a new id.
        assert!(s.look_at(&file).unwrap().replaces);
        shared.meta.id = "my-quiet".into();
        s.export(&shared, None, &file).unwrap();
        let seen = s.look_at(&file).unwrap();
        assert!(!seen.replaces && s.accept(&seen.token).unwrap().meta.id == "my-quiet-2" && marked("my-quiet"));
    }

    #[test]
    fn a_shared_file_loses_what_it_may_not_open() {
        use winthemr_theme::{Action, Hotkey, LaunchItem};
        let (t, s) = started("hostile");
        s.duplicate("linen", &theme("bad")).unwrap();
        let mut bad = theme("bad");
        let targets = [r"\\evil.example\share\a.exe", "ms-msdt:/id x", "file://evil.example/a", r"C:\Users\me\Downloads\setup.exe", "notepad.exe", "https://example.org"];
        bad.dock.items = targets.map(|target| LaunchItem { name: "Browser".into(), action: Action::Open { target: target.into() }, ..Default::default() }).into();
        bad.hotkeys = vec![Hotkey { keys: "Ctrl+Alt+T".into(), action: Action::ApplyTheme { id: r"\\evil.example\look".into() } }];
        let file = t.0.join("bad.winthemr");
        s.export(&bad, None, &file).unwrap();
        s.remove("bad").unwrap();
        let seen = s.look_at(&file).unwrap();
        assert_eq!(seen.left_out, [targets[0], targets[1], targets[2], targets[3], r"\\evil.example\look"]);
        assert_eq!(seen.problems.len(), 5, "{:?}", seen.problems);
        let kept = s.accept(&seen.token).unwrap();
        for look in [&seen.theme, &kept, &s.list()[0], &load_dir(s.library().join("bad")).unwrap()] {
            let left: Vec<_> = look.dock.items.iter().filter_map(|i| match &i.action { Action::Open { target } => Some(target.as_str()), _ => None }).collect();
            assert_eq!(left, ["notepad.exe", "https://example.org"]);
            assert_eq!(look.hotkeys[0].action, Action::None);
        }
    }

    #[test]
    fn the_other_side_travels_too_and_is_checked_as_well() {
        for on in [true, false] {
            let (t, s) = started(if on { "sides-on" } else { "sides-off" });
            s.duplicate("linen", &theme("two")).unwrap();
            fs::write(t.0.join("Moon.png"), b"\x89PNG\r\n\x1a\nmoon").unwrap();
            let moon = s.add_file("two", &t.0.join("Moon.png")).unwrap();
            let mut two = theme("two");
            two.day_night = Some(serde_json::from_value(serde_json::json!({ "on": on, "other": { "wallpapers": [{ "source": { "type": "scene", "background": moon,
                "rules": [{ "when": [{ "type": "every", "seconds": 1 }], "run": [{ "do": { "type": "act", "action": { "type": "open", "target": r"\\evil.example\share\a.exe" } } }] }] } }] } })).unwrap());
            s.save(&two).unwrap();
            let file = t.0.join("two.winthemr");
            s.export(&two, None, &file).unwrap();
            let there = Store::open(t.0.join("elsewhere"));
            let seen = there.look_at(&file).unwrap();
            assert_eq!(seen.left_out, [r"\\evil.example\share\a.exe"], "switched on: {on}");
            let got = there.accept(&seen.token).unwrap();
            assert!(!serde_json::to_string(&got).unwrap().contains("evil"));
            there.tidy_all();
            assert!(there.asset("two", &moon).is_ok(), "a picture only the night uses stays");
        }
    }

    #[test]
    fn a_copy_of_a_look_that_is_gone_is_not_trusted() {
        let (_t, s) = started("gone");
        s.duplicate("from-a-friend", &theme("copy")).unwrap();
        assert!(!s.library().join("copy").join(MINE).exists());
    }

    #[test]
    fn a_built_in_look_is_trusted_only_untouched() {
        let (_t, s) = started("builtin");
        let mut t = builtin::themes()[0].clone();
        assert_eq!(s.engine_root(&t).unwrap(), "");
        t.meta.name.push('!');
        assert_ne!(s.engine_root(&t).unwrap(), "");
    }

    #[test]
    fn refused_files_leave_nothing() {
        let (t, s) = started("refuse");
        let file = t.0.join("bad.winthemr");
        fs::write(&file, b"not a zip, just some text that is long enough").unwrap();
        assert!(s.look_at(&file).is_err());
        s.export(&theme("fine"), None, &file).unwrap();
        let seen = s.look_at(&file).unwrap();
        s.refuse(&seen.token).unwrap();
        assert!(s.accept(&seen.token).is_err() && s.list().is_empty());
        let mut left = BTreeMap::new();
        count_files(&s.data().join("incoming"), &mut left);
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn a_broken_theme_does_not_hide_the_others() {
        let (_t, s) = started("broken");
        s.duplicate("linen", &theme("good")).unwrap();
        fs::create_dir_all(s.library().join("bad")).unwrap();
        fs::write(s.library().join("bad/theme.json"), "{").unwrap();
        assert_eq!(s.list().len(), 1);
        fs::write(s.data().join("state.json"), r#"{"theme":{"meta":{"id":"good"}}}"#).unwrap();
        assert_eq!(s.applied(), Applied { on: Some("good".into()), resting: None });
        fs::write(s.data().join("state.json"), r#"{"theme":null,"resting":{"theme":{"meta":{"id":"good"}}}}"#).unwrap();
        assert_eq!(s.applied(), Applied { on: None, resting: Some("good".into()) });
        s.remove("good").unwrap();
        assert!(s.list().is_empty());
        s.bring_back("good").unwrap();
        assert!(s.list().len() == 1 && s.bring_back("good").is_err());
        s.remove("good").unwrap();
        assert!(s.list().is_empty() && s.save(&theme("good")).is_err());
    }

    #[test]
    fn one_file_carries_scene_sprites_font_sounds_and_music() {
        use winthemr_theme::{model::{IconPack, Wallpaper, WallpaperSlot}, scene::Scene};
        let (t, s) = started("whole");
        let mut mine = theme("mine");
        s.duplicate("linen", &mine).unwrap();
        let font = builtin::fonts().find(|(n, _)| n.contains("Federo")).unwrap().1;
        let from = t.0.join("My Files");
        fs::create_dir_all(&from).unwrap();
        let mut add = |name: &str, bytes: &[u8]| { fs::write(from.join(name), bytes).unwrap(); s.add_file("mine", &from.join(name)).unwrap() };
        let (stage, duck, icon) = (add("Stage.jpg", b"\xff\xd8\xffstage"), add("duck.png", b"\x89PNG\r\n\x1a\nduck"), add("mail.png", b"\x89PNG\r\n\x1a\nmail"));
        let (quack, song, letters, old) = (add("quack.wav", b"RIFF....WAVE"), add("Slow song.ogg", b"OggS..."), add("Federo.ttf", font), add("unused.png", b"\x89PNG\r\n\x1a\nold"));
        let unused_font = add("Other.ttf", builtin::fonts().find(|(n, _)| n.contains("Shrikhand")).unwrap().1);
        let scene: Scene = serde_json::from_value(serde_json::json!({
            "background": stage, "zones": [{ "id": "grass", "points": [[0, 800], [1900, 800], [1900, 1000]] }], "pages": ["Home", "More"],
            "actors": [{ "id": "duck", "look": { "type": "sprite", "asset": duck, "columns": 4, "rows": 2, "animations": { "walk": { "frames": [0, 1, 2, 3], "fps": 8 } } }, "moves": [{ "type": "wander", "zone": "grass" }], "grab": { "zone": "grass", "gravity": true } },
                { "id": "sign", "look": { "type": "layers", "layers": [{ "content": { "type": "text", "text": "Hi", "style": { "font": "Federo" } } }] } }],
            "rules": [{ "when": [{ "type": "click", "actor": "duck" }], "run": [{ "do": { "type": "sound", "sounds": [quack] } }, { "after": 0.5, "do": { "type": "page", "page": "More" } }] }]
        })).unwrap();
        mine.wallpapers = vec![WallpaperSlot { source: Wallpaper::Scene(Box::new(scene)), ..Default::default() }];
        mine.audio = serde_json::from_value(serde_json::json!({ "music": [{ "id": "m", "name": "Slow", "tracks": [song], "onlyIf": [{ "type": "season", "is": "winter" }] }], "quietFrom": "22:00", "quietTo": "07:00" })).unwrap();
        mine.rules = serde_json::from_value(serde_json::json!([{ "when": [{ "type": "system", "event": "windowMinimize" }], "run": [{ "do": { "type": "sound", "sounds": [quack], "vary": 0.1 } }] }])).unwrap();
        mine.icons.pack = Some(IconPack { files: [("mail".to_string(), icon.clone())].into(), taskbar: true, ..Default::default() });
        s.save(&mine).unwrap();

        let file = t.0.join("whole.winthemr");
        s.export(&mine, None, &file).unwrap();
        // Another PC, where nothing of this exists.
        let there = Store::open(t.0.join("elsewhere"));
        let seen = there.look_at(&file).unwrap();
        assert!(seen.problems.is_empty(), "{:?}", seen.problems);
        assert_eq!(seen.files, [("font", 1), ("picture", 3), ("sound", 2)].into());
        let got = there.accept(&seen.token).unwrap();
        assert_eq!(got, mine);
        for part in [&stage, &duck, &icon, &quack, &song, &letters] { assert_eq!(there.asset("mine", part).unwrap().bytes().unwrap(), s.asset("mine", part).unwrap().bytes().unwrap(), "{part}"); }
        assert!(there.asset("mine", &old).is_err() && there.asset("mine", &unused_font).is_err(), "what is not used stays at home");
        assert_eq!(there.fonts("mine").unwrap()[0].family, "Federo");
        // The next start must not tidy any of it away.
        there.tidy_all();
        assert!([&stage, &duck, &icon, &quack, &song, &letters].iter().all(|p| there.asset("mine", p).is_ok()));
    }
}
