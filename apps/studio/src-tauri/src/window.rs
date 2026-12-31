use crate::{commands, files};
use std::{path::PathBuf, sync::Mutex, time::Duration};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use winthemr_studio_core::{engine::Engine, store::Store, update::{self, Source}};

/// Files that opened the app, until the page is ready for them.
#[derive(Default)]
pub struct Waiting(pub Mutex<Option<Vec<PathBuf>>>);

/// The last files let go over the window. The page may take them into a theme
/// once; it never sees a path.
#[derive(Default)]
pub struct Dropped(pub Mutex<Vec<PathBuf>>);

pub fn run() {
    let store = Store::open(Store::default_folder());
    let mut given: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let start = std::env::current_dir().unwrap_or_default();
    // `--test-port 9333` lets tests/windows drive the page, on this PC only.
    let mut port = None;
    // `--test-updates <folder>` after it stands in for the releases on GitHub.
    let mut updates = Source::GitHub;
    if given.first().is_some_and(|a| a.as_os_str() == "--test-port") {
        port = given.get(1).and_then(|p| p.to_str()?.parse::<u16>().ok());
        if given.get(2).is_some_and(|a| a.as_os_str() == "--test-updates") { if let Some(folder) = given.get(3) { updates = Source::Folder(folder.clone()); } }
        given.clear();
    }
    tauri::Builder::default()
        // Must come first: a second start hands over its file and ends.
        .plugin(tauri_plugin_single_instance::init(|app, args, folder| {
            if let Some(window) = app.get_webview_window("main") { let _ = window.unminimize(); let _ = window.show(); let _ = window.set_focus(); }
            open(app, args.iter().skip(1).map(|a| PathBuf::from(&folder).join(a)).collect());
        }))
        .manage(store)
        .manage(updates)
        .manage(Dropped::default())
        .manage(Waiting(Mutex::new(Some(given.iter().map(|g| start.join(g)).collect()))))
        .register_asynchronous_uri_scheme_protocol("wt", |context, request, respond| {
            let app = context.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || respond.respond(files::serve(&app.state::<Store>(), &request)));
        })
        .invoke_handler(tauri::generate_handler![
            commands::content, commands::library, commands::applied, commands::save, commands::duplicate, commands::remove, commands::bring_back, commands::asset_text, commands::add_asset, commands::pick_asset, commands::keep_dropped, commands::hold_picture, commands::theme_fonts,
            commands::export_theme, commands::pick_import, commands::accept_import, commands::drop_import, commands::take_launch_files,
            commands::autostart, commands::set_autostart, commands::version, commands::check_update, commands::install_update, commands::repair_shell, commands::installed_apps, commands::engine_state, commands::engine_wake, commands::engine_preview, commands::engine_cancel_preview, commands::engine_apply, commands::engine_restore, commands::engine_edit_mode, commands::engine_sun, commands::engine_pause, commands::engine_stats
        ])
        .setup(move |app| {
            let exe = commands::engine_path();
            // Not the folder a shared file was opened from: Windows would look
            // there too for programs and libraries, here and in the engine.
            if let Some(windows) = std::env::var_os("SystemRoot") { let _ = std::env::set_current_dir(PathBuf::from(windows).join("System32")); }
            let handle = app.handle().clone();
            app.manage(Engine::new(exe, move |event| { let _ = handle.emit("engine-event", event); })?);
            let store = app.state::<Store>();
            store.tidy_all();
            // After an update, setup itself still runs from that folder for a moment.
            let updates = commands::updates_folder(&store);
            std::thread::spawn(move || for _ in 0..12 {
                update::tidy(&updates);
                if !updates.exists() { break; }
                std::thread::sleep(std::time::Duration::from_secs(5));
            });
            let mut window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("WinThemr")
                .inner_size(1280.0, 800.0).min_inner_size(1000.0, 640.0).prevent_overflow()
                .center().decorations(false).shadow(true).visible(false)
                .data_directory(store.data().join("webview"))
                .on_navigation(|url| url.host_str() == Some("tauri.localhost") || cfg!(debug_assertions) && url.host_str() == Some("localhost"));
            // The first part is what Tauri passes by itself.
            if let Some(port) = port { window = window.additional_browser_args(&format!("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}")); }
            let window = window.build()?;
            fit(&window);
            // The page shows the window once it is drawn; don't hide for ever if it can't.
            std::thread::spawn(move || { std::thread::sleep(Duration::from_secs(8)); let _ = window.show(); });
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::DragDrop(DragDropEvent::Enter { .. }) => { let _ = window.emit("dragging", true); }
            WindowEvent::DragDrop(DragDropEvent::Leave) => { let _ = window.emit("dragging", false); }
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, position }) => {
                let _ = window.emit("dragging", false);
                if paths.iter().any(|p| is_theme(p)) { open(window.app_handle(), paths.clone()); return; }
                *window.state::<Dropped>().0.lock().unwrap() = paths.clone();
                let at = position.to_logical::<f64>(window.scale_factor().unwrap_or(1.0));
                let _ = window.emit("dropped", (at.x, at.y));
            }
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

/// Keeps the window on the part of the screen that is free: small laptops have
/// less than the usual minimum, and a previewed dock can take a side away.
pub fn fit(window: &tauri::WebviewWindow) {
    if window.is_maximized().unwrap_or(true) || window.is_minimized().unwrap_or(true) { return; }
    let (Ok(Some(monitor)), Ok(at), Ok(outer), Ok(inner)) = (window.current_monitor(), window.outer_position(), window.outer_size(), window.inner_size()) else { return };
    let free = monitor.work_area();
    // Only when the free area itself is in the way; people may park a window half off the screen.
    static LAST: Mutex<Option<(i32, i32, u32, u32)>> = Mutex::new(None);
    let area = (free.position.x, free.position.y, free.size.width, free.size.height);
    if LAST.lock().unwrap().replace(area) == Some(area) { return; }
    // A resizable window has an invisible border around what is seen.
    let edge = (outer.width.saturating_sub(inner.width), outer.height.saturating_sub(inner.height));
    let scale = monitor.scale_factor();
    let least = tauri::PhysicalSize::new(((1000.0 * scale) as u32).min(area.2), ((640.0 * scale) as u32).min(area.3));
    let _ = window.set_min_size(Some(least));
    let size = tauri::PhysicalSize::new(inner.width.min(area.2), inner.height.min(area.3));
    if size != inner { let _ = window.set_size(size); }
    let (w, h) = ((size.width + edge.0) as i32, (size.height + edge.1) as i32);
    let half = (edge.0 / 2) as i32;
    let x = at.x.min(area.0 + area.2 as i32 - w + half).max(area.0 - half);
    let y = at.y.min(area.1 + area.3 as i32 - h + edge.1 as i32).max(area.1);
    if (x, y) != (at.x, at.y) { let _ = window.set_position(tauri::PhysicalPosition::new(x, y)); }
}

fn is_theme(path: &std::path::Path) -> bool { path.extension().is_some_and(|e| e.eq_ignore_ascii_case("winthemr")) }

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
        let Some(path) = paths.iter().find(|p| is_theme(p)) else {
            let _ = app.emit("incoming-failed", "That isn’t a .winthemr file.");
            return;
        };
        let _ = match app.state::<Store>().look_at(path) { Ok(theme) => app.emit("incoming", theme), Err(e) => app.emit("incoming-failed", e) };
    });
}
