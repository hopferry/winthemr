//! Build tool: `winthemr-pack <empty setup exe> <payload folder> <version> <arch> <output exe>`
//! puts the program files into the setup exe.
#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{env, fs, path::Path};
    use winthemr_setup_core::{payload, resource};
    let args: Vec<String> = env::args().skip(1).collect();
    let [stub, folder, version, arch, out] = &args[..] else { return Err("expected 5 arguments".into()) };
    let bytes = payload::pack(Path::new(folder), version, arch)?;
    let header = payload::Payload::parse(&bytes)?.header;
    fs::copy(stub, out)?;
    resource::write(Path::new(out), Some(&bytes))?;
    println!("{} files, {:.1} MB, packed to {:.1} MB", header.files.len(), header.total_size() as f64 / 1e6, bytes.len() as f64 / 1e6);
    Ok(())
}

#[cfg(not(windows))]
fn main() { eprintln!("This tool only works on Windows."); }
