use super::*;
use std::sync::atomic::{AtomicU32, Ordering};

const THEME: &str = r#"{"meta":{"id":"t","name":"T"}}"#;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

/// A folder that is deleted at the end of the test.
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("winthemr-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self, name: &str) -> PathBuf { self.0.join(name) }
}
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

/// Writes zip bytes by hand, because a proper library refuses to make bad ones.
#[derive(Clone)]
struct Entry { name: Vec<u8>, data: Vec<u8>, mode: u32, claimed_size: Option<u32>, deflate: bool }
fn entry(name: &str, data: &[u8]) -> Entry { Entry { name: name.into(), data: data.into(), mode: 0o100644, claimed_size: None, deflate: false } }

fn archive(entries: &[Entry]) -> Vec<u8> {
    let (mut out, mut central) = (Vec::new(), Vec::new());
    for e in entries {
        let packed = if e.deflate {
            let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
            encoder.write_all(&e.data).unwrap();
            encoder.finish().unwrap()
        } else { e.data.clone() };
        let mut crc = flate2::Crc::new();
        crc.update(&e.data);
        let size = e.claimed_size.unwrap_or(e.data.len() as u32);
        let mut shared = Vec::new();
        shared.extend([20, 0, 0, 8, if e.deflate { 8 } else { 0 }, 0, 0, 0, 0x21, 0]);
        shared.extend(crc.sum().to_le_bytes());
        shared.extend((packed.len() as u32).to_le_bytes());
        shared.extend(size.to_le_bytes());
        shared.extend((e.name.len() as u16).to_le_bytes());
        shared.extend([0, 0]);
        let offset = out.len() as u32;
        out.extend(b"PK\x03\x04");
        out.extend(&shared);
        out.extend(&e.name);
        out.extend(&packed);
        central.extend(b"PK\x01\x02\x14\x03");
        central.extend(&shared);
        central.extend([0; 6]);
        central.extend((e.mode << 16).to_le_bytes());
        central.extend(offset.to_le_bytes());
        central.extend(&e.name);
    }
    let start = out.len() as u32;
    out.extend(&central);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([(entries.len() as u16).to_le_bytes(), (entries.len() as u16).to_le_bytes()].concat());
    out.extend((central.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0, 0]);
    out
}

fn try_unpack(bytes: &[u8], max: u64) -> Result<Theme> {
    let temp = Temp::new();
    let (file, dest) = (temp.path("bad.winthemr"), temp.path("out"));
    fs::write(&file, bytes).unwrap();
    let result = unpack_limited(&file, &dest, max);
    if result.is_err() {
        let left: Vec<_> = fs::read_dir(&temp.0).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, ["bad.winthemr"], "a refused theme must leave nothing behind");
    }
    result
}
/// Unpacks a theme that is fine apart from `extra`.
fn with(extra: &[Entry]) -> Result<Theme> {
    try_unpack(&archive(&[&[entry("theme.json", THEME.as_bytes())], extra].concat()), MAX_BYTES)
}

#[test]
fn pack_then_unpack_gives_the_same_theme() {
    let temp = Temp::new();
    let source = temp.path("src");
    fs::create_dir_all(source.join("assets/Fonts")).unwrap();
    fs::write(source.join("theme.json"), THEME).unwrap();
    fs::write(source.join("assets/bg.png"), PNG).unwrap();
    fs::write(source.join("assets/Fonts/x.hlsl"), "float4 main() {}").unwrap();
    fs::write(source.join("notes.txt"), "stays out").unwrap();
    pack(&source, temp.path("t.winthemr")).unwrap();
    let theme = unpack(temp.path("t.winthemr"), temp.path("deep/out")).unwrap();
    assert_eq!(theme, load_dir(&source).unwrap());
    assert_eq!(fs::read(temp.path("deep/out/assets/bg.png")).unwrap(), PNG);
    assert!(temp.path("deep/out/assets/Fonts/x.hlsl").exists() && !temp.path("deep/out/notes.txt").exists());
    assert!(matches!(unpack(temp.path("t.winthemr"), temp.path("deep/out")), Err(Error::NotEmpty(_))));
}

#[test]
fn names_that_escape_or_confuse_windows_are_refused() {
    for name in ["../evil.png", "assets/../../evil.png", "/assets/a.png", "C:/a.png", "assets/C:a.png", "assets\\a.png", "..\\a.png",
        "\\\\server\\a.png", "assets//a.png", "assets/./a.png", "assets/con.png", "assets/NUL", "assets/Com1.tar.png", "assets/lpt¹.png",
        "assets/aux/a.png", "assets/a.png.", "assets/a.png ", "assets/a.png:hidden", "assets/a\0.png", "assets/a\n.png", "assets/a?.png", "assets/conin$.png"] {
        assert!(matches!(with(&[entry(name, PNG)]), Err(Error::UnsafeName(_))), "{name:?}: {:?}", with(&[entry(name, PNG)]));
    }
    let mut not_utf8 = entry("x", PNG);
    not_utf8.name = b"assets/\xff.png".to_vec();
    assert!(matches!(with(&[not_utf8]), Err(Error::UnsafeName(_))));
    assert!(matches!(with(&[entry(&format!("assets/{}.png", "a".repeat(300)), PNG)]), Err(Error::UnsafeName(_))));
}

#[test]
fn only_media_is_allowed() {
    for name in ["assets/a.exe", "assets/a.dll", "assets/a.png.lnk", "assets/a", "assets/a.html", "readme.png", "other/a.png", "Theme.json", "assets/theme.json",
        "mine", "assets/mine", "desktop.ini", "assets/desktop.ini", "assets/a.lnk", "assets/a.url", "assets/a.scr", "assets/a.theme", "assets/a.msstyles", "assets/a.png.bat", "assets/a.wasm", "assets/a.rhai", "assets/a.js", "autorun.inf"] {
        assert!(matches!(with(&[entry(name, PNG)]), Err(Error::ForbiddenFile(_))), "{name}");
    }
    assert!(matches!(with(&[entry("assets/a.png", b"MZ\x90\0 program")]), Err(Error::ForbiddenFile(_))));
    assert!(matches!(with(&[entry("assets/a.hlsl", b"MZ\x90 program")]), Err(Error::ForbiddenFile(_))));
    assert!(with(&[entry("assets/A.PNG", PNG), entry("preview.png", PNG)]).is_ok());
}

#[test]
fn pointers_and_icons_have_to_be_whole() {
    // The right start, but the picture it promises is not in the file.
    for (name, start) in [("assets/a.cur", [0, 0, 2, 0]), ("assets/a.ICO", [0, 0, 1, 0])] {
        let mut file = start.to_vec();
        file.extend([1, 0, 32, 32, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0xff, 0x7f, 22, 0, 0, 0]);
        assert!(matches!(with(&[entry(name, &file)]), Err(Error::ForbiddenFile(_))), "{name}");
    }
    // An `anih` longer than it can be, as in CVE-2007-0038.
    let mut long = b"RIFF\x5c\0\0\0ACONanih\x50\0\0\0".to_vec();
    long.extend([0x41; 80]);
    assert!(matches!(with(&[entry("assets/a.ani", &long)]), Err(Error::ForbiddenFile(_))));
    let icon = fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/brand/theme-file.ico")).unwrap();
    assert!(with(&[entry("assets/a.ico", &icon)]).is_ok());
}

#[test]
fn links_are_refused() {
    for mode in [0o120777, 0o020666, 0o010644] {
        let link = Entry { mode, ..entry("assets/a.png", b"/etc/passwd") };
        assert!(matches!(with(&[link]), Err(Error::Link(_))));
    }
}

#[test]
fn duplicates_are_refused() {
    let two = |a: &str, b: &str| with(&[entry(a, PNG), entry(b, PNG)]);
    for (a, b) in [("assets/a.png", "assets/a.png"), ("assets/a.png", "assets/A.PNG"), ("assets/É.png", "assets/é.png"),
        ("assets/a.png", "assets/a.png/b.png"), ("assets/a.png/b.png", "assets/a.png"), ("assets/x/a.png", "ASSETS/x.png")] {
        assert!(matches!(two(a, b), Err(Error::Duplicate(_) | Error::ForbiddenFile(_))), "{a} {b}: {:?}", two(a, b));
    }
    assert!(matches!(with(&[entry("theme.json", b"{}")]), Err(Error::Duplicate(_))));
}

#[test]
fn bombs_are_stopped_by_counting_real_bytes() {
    let zeros = [PNG, &vec![0; 3 << 20]].concat();
    let bomb = Entry { deflate: true, ..entry("assets/a.png", &zeros) };
    let theme = entry("theme.json", THEME.as_bytes());
    let run = |bomb: Entry| try_unpack(&archive(&[theme.clone(), bomb]), 1 << 20);
    assert!(matches!(run(bomb.clone()), Err(Error::TooBig(_))));
    // The archive claims the file is tiny.
    let liar = Entry { claimed_size: Some(10), ..bomb.clone() };
    assert!(run(liar).is_err());
    // Many files that only break the limit together.
    let third = Entry { deflate: true, ..entry("assets/a.png", &zeros[..500_000]) };
    let many: Vec<_> = (0..3).map(|i| Entry { name: format!("assets/{i}.png").into(), ..third.clone() }).collect();
    assert!(matches!(try_unpack(&archive(&[&[theme.clone()], many.as_slice()].concat()), 1 << 20), Err(Error::TooBig(_))));
    let huge_json = Entry { deflate: true, ..entry("theme.json", &vec![b' '; MAX_THEME_JSON as usize + 1]) };
    assert!(matches!(try_unpack(&archive(&[huge_json]), MAX_BYTES), Err(Error::TooBig(_))));
}

#[test]
fn too_many_files() {
    let files: Vec<_> = (0..MAX_FILES).map(|i| entry(&format!("assets/{i}.png"), PNG)).collect();
    assert!(matches!(with(&files), Err(Error::TooBig(_))));
    assert!(with(&files[1..]).is_ok());
}

#[test]
fn damaged_and_foreign_files() {
    assert!(matches!(try_unpack(b"hello", MAX_BYTES), Err(Error::NotATheme(_))));
    assert!(matches!(try_unpack(&[0; 5000], MAX_BYTES), Err(Error::NotATheme(_))));
    assert!(matches!(try_unpack(&archive(&[entry("assets/a.png", PNG)]), MAX_BYTES), Err(Error::NotATheme(_))));
    assert!(matches!(try_unpack(&archive(&[entry("theme.json", b"{oops")]), MAX_BYTES), Err(Error::BadJson(_))));
    assert!(matches!(try_unpack(&archive(&[entry("theme.json", br#"{"format":99,"mouse":7}"#)]), MAX_BYTES), Err(Error::TooNew)));
    let good = archive(&[entry("theme.json", THEME.as_bytes()), entry("assets/a.png", PNG)]);
    // Any single damaged byte gives a theme or an error, never a panic.
    for at in 0..good.len() {
        for flip in [0xff, 0x01] {
            let mut bad = good.clone();
            bad[at] ^= flip;
            let _ = try_unpack(&bad, MAX_BYTES);
        }
        let _ = try_unpack(&good[..at], MAX_BYTES);
    }
}

#[test]
fn assets_stay_inside_the_theme() {
    let temp = Temp::new();
    let root = temp.path("theme");
    fs::create_dir_all(root.join("assets")).unwrap();
    fs::write(root.join("assets/a.png"), PNG).unwrap();
    fs::write(temp.path("secret.png"), PNG).unwrap();
    let find = |name: &str| crate::resolve_asset(&root, name);
    assert_eq!(find("assets/a.png").unwrap().bytes().unwrap(), PNG);
    assert!(find("../secret.png").is_err() && find("assets").is_err() && find("assets/b.png").is_err() && find("builtin:image/nope").is_err());
    #[cfg(unix)] {
        std::os::unix::fs::symlink(temp.path("secret.png"), root.join("assets/link.png")).unwrap();
        assert!(matches!(find("assets/link.png"), Err(Error::UnsafeName(_))));
        fs::write(root.join("theme.json"), THEME).unwrap();
        assert!(matches!(pack(&root, temp.path("x.winthemr")), Err(Error::Link(_))));
        assert!(!temp.path("x.winthemr").exists() && !temp.path("x.winthemr.part").exists());
    }
}
