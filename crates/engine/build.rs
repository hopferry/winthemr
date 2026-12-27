//! Puts the application manifest into the program. Without it Windows treats
//! the engine like a program for Windows 7: no see-through child windows (the
//! wallpaper is one) and old-fashioned dialogs.
fn main() {
    println!("cargo:rerun-if-changed=engine.manifest");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return; }
    let manifest = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("engine.manifest");
    for kind in ["bins", "examples"] {
        println!("cargo:rustc-link-arg-{kind}=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-{kind}=/MANIFESTINPUT:{}", manifest.display());
    }
}
