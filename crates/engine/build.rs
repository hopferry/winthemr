//! Gives the program its manifest, icon and version text.
//!
//! Without the manifest Windows treats the engine like a program for Windows 7:
//! no see-through child windows (the wallpaper is one) and old-fashioned
//! dialogs. The resource file is written by hand, so building needs no resource
//! compiler; its format is a list of small blocks.
use std::{env, fs, path::Path};

const ICON: &str = "../../assets/brand/winthemr.ico";
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=engine.manifest");
    println!("cargo:rerun-if-changed={ICON}");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return; }
    let manifest = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("engine.manifest");
    for kind in ["bins", "examples"] {
        println!("cargo:rustc-link-arg-{kind}=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-{kind}=/MANIFESTINPUT:{}", manifest.display());
    }
    let file = Path::new(&env::var("OUT_DIR").unwrap()).join("engine.res");
    // An empty first block marks the 32-bit format.
    let mut out = block(0, 0, &[]);
    out.extend(icon(&fs::read(ICON).unwrap()));
    out.extend(block(RT_VERSION, 1, &version()));
    fs::write(&file, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", file.display());
}

fn block(kind: u16, id: u16, data: &[u8]) -> Vec<u8> {
    const HEADER: u32 = 32;
    let mut out = [(data.len() as u32).to_le_bytes(), HEADER.to_le_bytes()].concat();
    let language: u16 = if kind == 0 { 0 } else { 0x0409 };
    for word in [0xFFFF, kind, 0xFFFF, id, 0, 0, 0, language, 0, 0, 0, 0] { out.extend(word.to_le_bytes()); }
    out.extend(data);
    pad(&mut out);
    out
}
fn pad(out: &mut Vec<u8>) { while out.len() % 4 != 0 { out.push(0); } }

/// Every picture of the .ico file is a block, and one more lists them.
fn icon(ico: &[u8]) -> Vec<u8> {
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let (mut out, mut list) = (vec![], ico[..6].to_vec());
    for id in 1..=count {
        let entry = &ico[6 + 16 * (id as usize - 1)..][..16];
        let number = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
        out.extend(block(RT_ICON, id, &ico[number(12)..][..number(8)]));
        list.extend(&entry[..12]);
        list.extend(id.to_le_bytes());
    }
    out.extend(block(RT_GROUP_ICON, 1, &list));
    out
}

/// What Task Manager and the file's properties show.
fn version() -> Vec<u8> {
    let full = env::var("CARGO_PKG_VERSION").unwrap();
    let part = |name: &str| env::var(name).unwrap().parse::<u32>().unwrap();
    let number = [part("CARGO_PKG_VERSION_MAJOR") << 16 | part("CARGO_PKG_VERSION_MINOR"), part("CARGO_PKG_VERSION_PATCH") << 16];
    // VS_FIXEDFILEINFO: signature, layout version, file and product version,
    // flags, "Windows NT", "application".
    let fixed: Vec<u8> = [0xFEEF_04BD, 0x0001_0000, number[0], number[1], number[0], number[1], 0x3F, 0, 0x0004_0004, 1, 0, 0, 0].iter().flat_map(|n: &u32| n.to_le_bytes()).collect();
    let texts = [("CompanyName", "WinThemr"), ("FileDescription", "WinThemr"), ("ProductName", "WinThemr"), ("OriginalFilename", "winthemr-engine.exe"),
        ("LegalCopyright", "WinThemr contributors, GPL-3.0"), ("FileVersion", &full), ("ProductVersion", &full)]
        .map(|(key, text)| { let value = wide(text); node(key, &value, value.len() / 2, true, &[]) });
    // US English, Unicode.
    let strings = node("StringFileInfo", &[], 0, true, &[node("040904B0", &[], 0, true, &texts)]);
    let language = node("VarFileInfo", &[], 0, true, &[node("Translation", &[0x09, 0x04, 0xB0, 0x04], 4, false, &[])]);
    node("VS_VERSION_INFO", &fixed, fixed.len(), false, &[strings, language])
}
fn wide(text: &str) -> Vec<u8> { text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect() }

fn node(key: &str, value: &[u8], value_length: usize, is_text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = [[0; 2], (value_length as u16).to_le_bytes(), u16::from(is_text).to_le_bytes()].concat();
    out.extend(wide(key));
    pad(&mut out);
    out.extend(value);
    for child in children { pad(&mut out); out.extend(child); }
    let length = (out.len() as u16).to_le_bytes();
    out[..2].copy_from_slice(&length);
    out
}
