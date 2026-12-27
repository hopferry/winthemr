use crate::{commands, files};
use std::{path::PathBuf, sync::Mutex, time::Duration};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use winthemr_studio_core::{engine::Engine, store::Store};

/// Files that opened the app, until the page is ready for them.
#[derive(Default)]
pub struct Waiting(pub Mutex<Option<Vec<PathBuf>>>);

pub fn run() {
    let store = Store::open(Store::default_folder());
    let mut given: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    // `--test-port 9333` lets tests/windows drive the page, on this PC only.
    let mut port = None;
    if given.first().is_some_and(|a| a.as_os_str() == "--test-port") { port = given.get(1).and_then(|p| p.to_str()?.parse::<u16>().ok()); given.clear(); }
    tauri::Builder::default()
        // Must come first: a second start hands over its file and ends.
        .plugin(tauri_plugin_single_instance::init(|app, args, folder| {
            if let Some(window) = app.get_webview_window("main") { let _ = window.unminimize(); let _ = window.show(); let _ = window.set_focus(); }
            open(app, args.iter().skip(1).map(|a| PathBuf::from(&folder).join(a)).collect());
        }))
        .manage(store)
        .manage(Waiting(Mutex::new(Some(given))))
        .register_asynchronous_uri_scheme_protocol("wt", |context, request, respond| {
            let app = context.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || respond.respond(files::serve(&app.state::<Store>(), &request)));
        })
        .invoke_handler(tauri::generate_handler![
            commands::content, commands::library, commands::applied, commands::save, commands::duplicate, commands::remove, commands::bring_back, commands::asset_text, commands::add_asset, commands::pick_asset,
            commands::export_theme, commands::pick_import, commands::accept_import, commands::drop_import, commands::take_launch_files,
            commands::autostart, commands::set_autostart, commands::engine_state, commands::engine_preview, commands::engine_cancel_preview, commands::engine_apply, commands::engine_restore, commands::engine_edit_mode, commands::engine_pause, commands::engine_stats
        ])
        .setup(move |app| {
            let exe = commands::engine_path();
            let handle = app.handle().clone();
            app.manage(Engine::new(exe, move |event| { let _ = handle.emit("engine-event", event); })?);
            let store = app.state::<Store>();
            store.tidy_all();
            let mut window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("WinThemr")
                .inner_size(1280.0, 800.0).min_inner_size(1000.0, 640.0)
                .center().decorations(false).shadow(true).visible(false)
                .data_directory(store.data().join("webview"))
                .on_navigation(|url| url.host_str() == Some("tauri.localhost") || cfg!(debug_assertions) && url.host_str() == Some("localhost"));
            // The first part is what Tauri passes by itself.
            if let Some(port) = port { window = window.additional_browser_args(&format!("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}")); }
            let window = window.build()?;
            // The page shows the window once it is drawn; don't hide for ever if it can't.
            std::thread::spawn(move || { std::thread::sleep(Duration::from_secs(8)); let _ = window.show(); });
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::DragDrop(DragDropEvent::Enter { .. }) => { let _ = window.emit("dragging", true); }
            WindowEvent::DragDrop(DragDropEvent::Leave) => { let _ = window.emit("dragging", false); }
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => { let _ = window.emit("dragging", false); open(window.app_handle(), paths.clone()); }
            // The page saves and then closes. If it hangs, close anyway: setup
            // waits ten seconds for this before it gives up on an upgrade.
            WindowEvent::CloseRequested { .. } => {
                let window = window.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(5)); let _ = window.destroy();
                    std::thread::sleep(Duration::from_secs(2)); std::process::exit(0);
                });
            }
            // Nothing may stay behind in the background.
            WindowEvent::Destroyed => { std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(2)); std::process::exit(0); }); }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("the WinThemr window could not open");
}

/// Shows the first theme file in the page, now or as soon as it is ready.
pub fn open(app: &AppHandle, paths: Vec<PathBuf>) {
    {
        let waiting = app.state::<Waiting>();
        let mut waiting = waiting.0.lock().unwrap();
        if let Some(list) = waiting.as_mut() { list.extend(paths); return; }
    }
    if paths.is_empty() { return; }
    let app = app.clone();
    // Unpacking a big file must not freeze the window.
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = paths.iter().find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("winthemr"))) else {
            let _ = app.emit("incoming-failed", "That isn’t a .winthemr file.");
            return;
        };
        let _ = match app.state::<Store>().look_at(path) { Ok(theme) => app.emit("incoming", theme), Err(e) => app.emit("incoming-failed", e) };
    });
}
