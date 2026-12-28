//! Lists the built-in sounds by id, such as `wood/ask`.
use std::{env, fs, path::{Path, PathBuf}};

fn walk(folder: &Path, root: &Path, out: &mut Vec<String>) {
    println!("cargo:rerun-if-changed={}", folder.display());
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() { walk(&path, root, out); continue; }
        if path.extension().is_none_or(|e| e != "wav") { continue; }
        if let Ok(name) = path.with_extension("").strip_prefix(root) { out.push(name.to_string_lossy().replace('\\', "/")); }
    }
}

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../../../content/sounds");
    let mut all = vec![];
    walk(&root, &root, &mut all);
    all.sort();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("sounds.rs"), format!("&{all:?}")).unwrap();
}
