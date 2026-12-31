//! Runs the dock, Start, mouse effects, hotkeys and window styling without the
//! rest of the engine, for the desktop tests in `scripts/ci/extras.ps1`.
//! Reads commands from standard input: `theme <file>`, `start`, `stats`, `quit`.
#![cfg_attr(not(windows), allow(unused))]
#![allow(dead_code, unused_imports, unused_macros)]

#[cfg(windows)]
#[macro_use]
#[path = "../src/log.rs"]
mod log;
#[cfg(windows)]
#[path = "../src/extras.rs"]
mod extras;
/// No rules here; the dock and Start only tell them what was clicked.
mod rules { pub fn announce(_event: &str, _app: Option<&str>) {} }
/// Pictures of songs, which nothing here plays.
mod sources { pub mod media { pub fn covers() -> std::path::PathBuf { std::path::PathBuf::new() } } }
#[cfg(windows)]
#[path = "../src/trust.rs"]
mod trust;
#[cfg(windows)]
#[path = "../src/render/mod.rs"]
mod render;
#[cfg(windows)]
use extras::*;

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() -> anyhow::Result<()> {
    if run_as_guard() { return Ok(()); }
    unsafe {
        use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    apps::watch::init_com();
    let mut host = render::Host::new(components())?;
    let poster = host.cx.poster.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) { poster.to_controller(line); }
        poster.to_controller(String::from("quit"));
    });
    host.run(&mut Runner)
}

#[cfg(windows)]
struct Runner;

#[cfg(windows)]
impl render::Controller for Runner {
    fn on_command(&mut self, host: &mut render::Host, command: render::Command) {
        println!("command {command:?}");
        if let render::Command::Run { action: winthemr_theme::Action::System { command }, .. } = &command { host.cx.send(render::Command::Arrange(command.clone())); }
        if let render::Command::Run { action: winthemr_theme::Action::Open { target }, .. } = command { apps::launch::open(&target); }
    }
    fn on_message(&mut self, host: &mut render::Host, message: Box<dyn std::any::Any + Send>) {
        let Ok(line) = message.downcast::<String>() else { return };
        match line.trim().split_once(' ').unwrap_or((line.trim(), "")) {
            ("theme", file) => {
                let theme = std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).expect("a theme file");
                let root = std::path::Path::new(file).parent().map(Into::into).unwrap_or_default();
                host.set_theme(render::ThemeCtx { theme, root, trusted: true, turn: Default::default() });
                println!("theme {file}");
            }
            ("stats", _) => println!("  since the last look: {} frames, {} wake-ups, ms {:?}", std::mem::take(&mut host.frames), std::mem::take(&mut host.wakeups), host.take_costs()),
            ("start", _) => host.cx.send(render::Command::ToggleStart),
            _ => host.quit(),
        }
    }
    fn on_system(&mut self, _: &mut render::Host, _: &render::SystemEvent) {}
}
