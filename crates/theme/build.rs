//! Embeds the data files under `content/` so WinThemr needs no loose files.
//! Only finished content is embedded; READMEs and generator tools are not.
use std::{env, fmt::Write, fs, path::{Path, PathBuf}};

const FOLDERS: [&str; 13] = ["themes", "widgets", "wallpapers", "shaders", "cursors", "docks", "sounds", "music", "rules", "images", "icons", "iconpacks", "fonts"];
const EXTENSIONS: [&str; 10] = ["json", "hlsl", "wav", "ogg", "jpg", "png", "svg", "txt", "ttf", "otf"];

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../content");
    let root = root.canonicalize().expect("the content folder is missing");
    let mut files = Vec::new();
    for folder in FOLDERS {
        println!("cargo:rerun-if-changed={}", root.join(folder).display());
        collect(&root.join(folder), &mut files);
    }
    let mut entries: Vec<(String, PathBuf)> = files.into_iter().map(|path| {
        let name = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        (name, path)
    }).collect();
    entries.sort();
    let mut code = String::from("pub(super) static FILES: &[(&str, &[u8])] = &[\n");
    for (name, path) in entries {
        writeln!(code, "    ({name:?}, include_bytes!({:?})),", path.to_string_lossy()).unwrap();
    }
    code.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("content.rs"), code).unwrap();
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            println!("cargo:rerun-if-changed={}", path.display());
            collect(&path, out);
        } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.contains(&e)) {
            out.push(path);
        }
    }
}
