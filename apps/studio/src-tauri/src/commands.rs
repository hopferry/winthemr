//! What the page may ask for. Paths never go to the page: it names a theme by
//! its library id and a file by its reference inside that theme.
use crate::window::{self, Dropped, Waiting};
use percent_encoding::percent_decode_str;
use rfd::AsyncFileDialog;
use std::path::Path;
use tauri::{command, ipc::{Channel, InvokeBody, Request as Raw}, AppHandle, State, WebviewWindow};
use winthemr_studio_core::{autostart, content::{self, Content}, engine::{self, Engine}, fonts::Font, store::{Applied, Held, Incoming, Store, PICTURES}, update::{self, Source, Update}, Result};
use winthemr_theme::{ipc::{Request, Response, Stats, SunTimes}, Theme};

#[command(async)]
pub fn content() -> Content { content::all() }
#[command(async)]
pub fn library(store: State<'_, Store>) -> Vec<Theme> { store.list() }
#[command(async)]
pub fn applied(store: State<'_, Store>) -> Applied { store.applied() }
#[command(async)]
pub fn save(store: State<'_, Store>, theme: Theme) -> Result<()> { store.save(&theme) }
#[command(async)]
pub fn duplicate(store: State<'_, Store>, from: String, theme: Theme) -> Result<()> { store.duplicate(&from, &theme) }
#[command(async)]
pub fn remove(store: State<'_, Store>, id: String) -> Result<()> { store.remove(&id) }
#[command(async)]
pub fn bring_back(store: State<'_, Store>, id: String) -> Result<()> { store.bring_back(&id) }
#[command(async)]
pub fn asset_text(store: State<'_, Store>, reference: String, root: String) -> Result<String> { store.asset_text(&root, &reference) }

#[command(async)]
pub fn theme_fonts(store: State<'_, Store>, root: String) -> Result<Vec<Font>> { store.fonts(&root) }

/// The file travels as the raw body, its name and theme as headers.
#[command(async)]
pub fn add_asset(store: State<'_, Store>, request: Raw<'_>) -> Result<String> {
    let InvokeBody::Raw(bytes) = request.body() else { return Err("No file arrived.".into()) };
    let header = |name: &str| request.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let name = percent_decode_str(header("name")).decode_utf8_lossy();
    store.add_asset(header("root"), &name, bytes)
}

#[command]
pub async fn pick_asset(store: State<'_, Store>, window: WebviewWindow, root: String, kind: String) -> Result<Option<String>> {
    let (title, types): (&str, &[&str]) = match kind.as_str() {
        "image" => ("Pictures", PICTURES), "video" => ("Videos", &["mp4", "webm", "mkv"]), "shader" => ("Shaders", &["hlsl"]),
        // What one app looks like: programs often come with an .ico.
        "tile" => ("Pictures", &["png", "ico", "jpg", "jpeg", "webp", "gif", "bmp", "svg"]),
        "cursor" => ("Pointers", &["cur", "ani"]), "icon" => ("Icons", &["ico"]), "sound" => ("Sounds", &["wav", "ogg", "mp3", "m4a", "flac"]), "font" => ("Fonts", &["ttf", "otf"]), _ => return Err("Unknown kind of file.".into()),
    };
    let Some(file) = AsyncFileDialog::new().set_parent(&window).add_filter(title, types).pick_file().await else { return Ok(None) };
    store.add_file(&root, file.path()).map(Some)
}

/// Copies what was just dropped on the window into a theme.
#[command(async)]
pub fn keep_dropped(store: State<'_, Store>, dropped: State<'_, Dropped>, root: String) -> Result<Vec<String>> {
    let paths = std::mem::take(&mut *dropped.0.lock().unwrap());
    if paths.len() > 100 { return Err("That is more than 100 files at once.".into()); }
    paths.iter().map(|p| store.add_file(&root, p)).collect()
}

/// A picture to make a look from: what was just dropped, or one the person picks.
#[command]
pub async fn hold_picture(store: State<'_, Store>, dropped: State<'_, Dropped>, window: WebviewWindow, pick: bool) -> Result<Option<Held>> {
    let paths = if pick {
        let Some(file) = AsyncFileDialog::new().set_parent(&window).add_filter("Pictures", PICTURES).pick_file().await else { return Ok(None) };
        vec![file.path().to_path_buf()]
    } else { std::mem::take(&mut *dropped.0.lock().unwrap()) };
    store.hold(&paths).map(Some)
}

#[command]
pub async fn export_theme(store: State<'_, Store>, window: WebviewWindow, theme: Theme, preview: Option<Vec<u8>>) -> Result<Option<String>> {
    let Some(file) = AsyncFileDialog::new().set_parent(&window).add_filter("WinThemr theme", &["winthemr"]).set_file_name(format!("{}.winthemr", theme.meta.id)).save_file().await else { return Ok(None) };
    let mut out = file.path().to_path_buf();
    if out.extension().is_none_or(|e| !e.eq_ignore_ascii_case("winthemr")) { out.as_mut_os_string().push(".winthemr"); }
    store.export(&theme, preview.as_deref(), &out)?;
    Ok(Some(out.to_string_lossy().into_owned()))
}

#[command]
pub async fn pick_import(store: State<'_, Store>, window: WebviewWindow) -> Result<Option<Incoming>> {
    let Some(file) = AsyncFileDialog::new().set_parent(&window).add_filter("WinThemr theme", &["winthemr"]).pick_file().await else { return Ok(None) };
    store.look_at(Path::new(file.path())).map(Some)
}
#[command(async)]
pub fn accept_import(store: State<'_, Store>, token: String) -> Result<Theme> { store.accept(&token) }
#[command(async)]
pub fn drop_import(store: State<'_, Store>, token: String) -> Result<()> { store.refuse(&token) }

/// The page is drawn and listening.
#[command(async)]
pub fn take_launch_files(app: AppHandle, window: WebviewWindow, waiting: State<'_, Waiting>) {
    let files = waiting.0.lock().unwrap().take().unwrap_or_default();
    let _ = window.show();
    let _ = window.set_focus();
    window::open(&app, files);
}

/// Next to this program, where setup puts it.
pub fn engine_path() -> std::path::PathBuf { std::env::current_exe().unwrap_or_default().with_file_name("winthemr-engine.exe") }
#[command(async)]
pub fn autostart() -> bool { autostart::is_on(autostart::NAME, &engine_path()) }
#[command(async)]
pub fn set_autostart(on: bool) -> Result<()> { autostart::set(autostart::NAME, &engine_path(), on) }

#[command]
pub fn version() -> &'static str { update::VERSION }
pub fn updates_folder(store: &Store) -> std::path::PathBuf { store.data().join("updates") }
#[command(async)]
pub fn check_update(source: State<'_, Source>) -> Result<Option<Update>> { source.check() }
/// Fetches the newest version and hands over to its setup, which closes this
/// window like a click on its X would and opens the new one.
#[command(async)]
pub fn install_update(store: State<'_, Store>, source: State<'_, Source>, progress: Channel<u32>) -> Result<()> {
    let update = source.check()?.ok_or("You already have the newest version.")?;
    let mut told = u32::MAX;
    let setup = source.fetch(&update, &updates_folder(&store), &mut |part| { let percent = (part * 100.0) as u32; if percent != told { told = percent; let _ = progress.send(percent); } })?;
    update::install(&setup, &store.data().join("logs").join("update.log"))
}

#[command]
pub async fn repair_shell() -> Result<()> { winthemr_studio_core::engine::repair(&engine_path()).await }

/// Every app on this PC with its icon, for the list of icons.
#[command]
pub async fn installed_apps() -> Result<serde_json::Value> { winthemr_studio_core::engine::installed_apps(&engine_path()).await }

/// A look is on, but its other half, the engine, is not. Starting it makes the look whole.
#[command]
pub async fn engine_wake(engine: State<'_, Engine>) -> Result<()> { engine.ask(&Request::Ping, true).await.map(drop) }
#[command]
pub async fn engine_state(engine: State<'_, Engine>) -> Result<engine::State> { Ok(engine.state().await) }
#[command]
pub async fn engine_preview(store: State<'_, Store>, engine: State<'_, Engine>, window: WebviewWindow, theme: Theme, night: Option<bool>) -> Result<()> {
    let root = store.engine_root(&theme)?;
    engine.preview(&Request::Preview { theme: Box::new(theme), root, while_connected: true, night }).await?;
    make_room(window);
    Ok(())
}
/// Windows tells everyone about a new dock a moment later.
fn make_room(window: WebviewWindow) { tauri::async_runtime::spawn(async move { tokio::time::sleep(std::time::Duration::from_millis(700)).await; window::fit(&window); }); }
#[command]
pub async fn engine_cancel_preview(engine: State<'_, Engine>) -> Result<()> { engine.cancel_preview().await }
#[command]
pub async fn engine_apply(store: State<'_, Store>, engine: State<'_, Engine>, window: WebviewWindow, theme: Theme) -> Result<Vec<String>> {
    let root = store.engine_root(&theme)?;
    let done = engine.ask(&Request::Apply { theme: Box::new(theme), root }, true).await.map(engine::warnings);
    make_room(window);
    // The page asks afterwards whether it worked, and says so if not.
    if done.is_ok() { if let Err(e) = autostart::follow_look(autostart::NAME, &engine_path()) { eprintln!("start with Windows: {e}"); } }
    done
}
#[command]
pub async fn engine_restore(engine: State<'_, Engine>) -> Result<Vec<String>> {
    let done = engine.restore().await;
    if done.is_ok() { if let Err(e) = autostart::look_gone(autostart::NAME, &engine_path()) { eprintln!("start with Windows: {e}"); } }
    done
}
#[command]
pub async fn engine_edit_mode(engine: State<'_, Engine>, on: bool) -> Result<()> { engine.ask(&Request::EditMode { on }, true).await.map(drop) }
#[command]
pub async fn engine_pause(engine: State<'_, Engine>, on: bool) -> Result<()> { engine.ask(&Request::Pause { on }, false).await.map(drop) }
#[command]
pub async fn engine_sun(engine: State<'_, Engine>, city: Option<String>) -> Result<SunTimes> {
    match engine.ask(&Request::Sun { city }, true).await? { Response::Sun(sun) => Ok(sun), _ => Err("The engine did not understand that.".into()) }
}
#[command]
pub async fn engine_stats(engine: State<'_, Engine>) -> Result<Option<Stats>> {
    Ok(match engine.ask(&Request::Stats, false).await { Ok(Response::Stats(stats)) => Some(stats), _ => None })
}
