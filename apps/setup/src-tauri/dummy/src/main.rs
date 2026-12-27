//! Plays the studio, engine or hook, depending on its file name, so setup can
//! be tested on its own. Its engine really changes Windows settings, and it writes what it was asked to do to `WT_DUMMY_LOG`.
#![windows_subsystem = "windows"]

#[cfg(windows)]
fn main() {
    use std::{env, io::Write, path::Path, thread, time::Duration};
    let exe = env::current_exe().unwrap();
    let role = exe.file_stem().unwrap().to_string_lossy().to_string();
    let args: Vec<String> = env::args().skip(1).collect();
    let note = move |text: &str| {
        let Some(path) = env::var_os("WT_DUMMY_LOG") else { return };
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(Path::new(&path)).unwrap();
        writeln!(file, "{role}: {text}").unwrap();
    };
    let broken = env::var_os("WT_DUMMY_BROKEN").is_some();
    note(if args.is_empty() { "start" } else { &args[0] });
    match (exe.file_name().unwrap().to_str().unwrap(), args.first().map(String::as_str)) {
        ("winthemr-engine.exe", _) if broken => std::process::exit(3),
        ("winthemr-engine.exe", None) => engine(&note),
        ("winthemr-engine.exe", Some("restore")) => { winthemr_system::restore_windows(); }
        (_, Some("--hang")) => thread::sleep(Duration::from_secs(120)),
        _ => {}
    }
}

#[cfg(windows)]
fn engine(note: &dyn Fn(&str)) {
    use std::{fs::File, io::{BufRead, BufReader, Write}, os::windows::io::FromRawHandle};
    use windows::{core::HSTRING, Win32::{Storage::FileSystem::PIPE_ACCESS_DUPLEX, System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES}}};
    use winthemr_theme::ipc::{Request, Response};
    let name = HSTRING::from(winthemr_setup_core::process::pipe_name().unwrap());
    loop {
        // SAFETY: the new handle is owned by `File`, which closes it.
        let pipe = unsafe {
            let handle = CreateNamedPipeW(&name, PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, 1 << 16, 1 << 16, 0, None);
            let _ = ConnectNamedPipe(handle, None);
            File::from_raw_handle(handle.0)
        };
        let mut answers = pipe.try_clone().unwrap();
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            let request: Request = serde_json::from_str(&line).unwrap();
            let answer = match &request {
                Request::Ping => Response::Pong { version: "dummy".into() },
                Request::Apply { theme, .. } => { note(&format!("apply {}", theme.meta.id));
                    Response::Applied { warnings: winthemr_system::apply(theme, std::path::Path::new("")) } }
                _ => Response::Ok,
            };
            let _ = writeln!(answers, "{}", serde_json::to_string(&answer).unwrap());
            if matches!(request, Request::Quit) { note("quit"); return; }
        }
    }
}

#[cfg(not(windows))]
fn main() {}
