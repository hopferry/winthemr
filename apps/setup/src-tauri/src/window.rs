//! The setup window.
use crate::{commands, plain};
use std::{borrow::Cow, sync::{atomic::{AtomicBool, Ordering}, Mutex}, time::Duration};
use tauri::{http::Response, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use winthemr_setup_core::{cleanup, cli::Args, error::Code, log};
use winthemr_theme::resolve_asset;

pub struct State {
    pub args: Args,
    /// Files are being changed: the window must stay open.
    pub busy: AtomicBool,
    pub exit_code: Mutex<i32>,
}

/// Pictures and shaders of built-in themes, for the previews.
fn built_in_asset(path: &str) -> Response<Cow<'static, [u8]>> {
    let asset = resolve_asset("", &format!("builtin:{}", path.trim_start_matches('/')));
    let kind = asset.as_ref().map_or("text/plain", |a| match a.extension().as_str() { "jpg" => "image/jpeg", "png" => "image/png", "svg" => "image/svg+xml", _ => "text/plain" });
    let answer = Response::builder().header("Content-Type", kind).header("Access-Control-Allow-Origin", "*");
    match asset.and_then(|a| a.bytes()) {
        Ok(bytes) => answer.body(bytes),
        Err(_) => answer.status(404).body(Cow::Borrowed(&[][..])),
    }.unwrap()
}

pub fn run(args: Args) -> i32 {
    if let Err(e) = tauri::webview_version() {
        log::line(format!("no WebView2: {e}"));
        return plain::run(&args);
    }
    // Closing the window before anything was done is not a success.
    let state = State { args: args.clone(), busy: AtomicBool::new(false), exit_code: Mutex::new(Code::Failed as i32) };
    let port = args.port;
    let app = tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![commands::info, commands::ready, commands::check_folder, commands::pick_folder, commands::install, commands::uninstall, commands::set_autostart, commands::finish])
        .register_uri_scheme_protocol("builtin", |_, request| built_in_asset(request.uri().path()))
        .setup(move |app| {
            let mut window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("WinThemr Setup")
                .inner_size(920.0, 580.0)
                .center().resizable(false).maximizable(false).decorations(false).shadow(true).visible(false)
                .background_color(tauri::window::Color(14, 15, 26, 255))
                // Must not leave anything in the user's profile.
                .data_directory(cleanup::scratch().join("webview"));
            if let Some(port) = port {
                window = window.additional_browser_args(&format!("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}"));
            }
            let window = window.build()?;
            // The page shows the window once it is drawn; don't hide for ever if it can't.
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(8));
                let _ = window.show();
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<State>().busy.load(Ordering::SeqCst) { api.prevent_close(); }
            }
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => {
            let handle = app.handle().clone();
            app.run_return(|_, _| ());
            let code = *handle.state::<State>().exit_code.lock().unwrap();
            code
        }
        Err(e) => {
            log::line(format!("no window: {e}"));
            plain::run(&args)
        }
    }
}
