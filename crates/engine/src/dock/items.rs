//! What is on the dock: pinned things first, then running apps.
use crate::apps::{installed, launch, App, Window};
use winthemr_theme::{iconpack, Action, AssetRef, IconPack, LaunchItem};

#[derive(Debug, Clone, PartialEq)]
pub enum Art {
    /// The icon Windows has for an app id or path.
    Shell(String),
    Asset(AssetRef),
    /// Segoe Fluent Icons, as hex.
    Glyph(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Stays the same while windows open and close, so animations can follow.
    pub key: String,
    pub name: String,
    pub art: Art,
    pub action: Action,
    /// The pin this came from; `None` for apps that are only running.
    pub pin: Option<LaunchItem>,
    /// Oldest first.
    pub windows: Vec<isize>,
}

/// `windows` are oldest first, so running apps keep their order.
/// `pack` replaces the pictures of the apps it knows.
pub fn build(pins: &[LaunchItem], windows: &[Window], apps: &[App], show_running: bool, pack: Option<&IconPack>) -> Vec<Item> {
    let mut items: Vec<(Item, Option<&App>)> = pins.iter().enumerate().map(|(i, pin)| {
        let app = target(&pin.action).and_then(|t| installed::find(apps, t));
        let name = name_of(pin, app);
        let item = Item { key: format!("{}#{i}", target(&pin.action).unwrap_or(&name)), art: art(pin, app, pack), action: pin.action.clone(), pin: Some(pin.clone()), windows: vec![], name };
        (item, app)
    }).collect();
    // Two pins for one app must not share a key; the same pin must keep it.
    let mut seen = std::collections::HashMap::new();
    for (item, _) in &mut items {
        let base = item.key.rsplit_once('#').map_or("", |k| k.0).to_string();
        let n = seen.entry(base.clone()).and_modify(|n| *n += 1).or_insert(0);
        item.key = if *n == 0 { base } else { format!("{base}#{n}") };
    }
    for window in windows {
        let owner = items.iter_mut().find(|(item, app)| match app {
            Some(app) => window.belongs_to(&app.id, app.exe.as_deref()),
            None => target(&item.action).is_some_and(|t| window.app.eq_ignore_ascii_case(t) || is_program(&window.exe, t)),
        });
        if let Some((item, _)) = owner {
            item.windows.push(window.hwnd);
        } else if show_running {
            let app = window.app_of(apps);
            let id = app.map_or(&window.app, |a| &a.id);
            let action = if id.is_empty() { Action::None } else { Action::Open { target: app.map_or_else(|| window.exe.clone(), |a| launch::app_target(&a.id)) } };
            let item = Item { key: id.clone(), name: app.map_or_else(|| window.title.clone(), |a| a.name.clone()), art: from_pack(pack, &[id, &window.exe]).unwrap_or_else(|| Art::Shell(app.map_or(&window.exe, |a| &a.id).clone())),
                action, pin: None, windows: vec![window.hwnd] };
            items.push((item, app));
        }
    }
    items.into_iter().map(|(item, _)| item).collect()
}

fn target(action: &Action) -> Option<&str> {
    match action { Action::Open { target } => Some(target), _ => None }
}

fn is_program(exe: &str, target: &str) -> bool {
    let target = target.to_lowercase();
    !exe.is_empty() && (exe == target || exe.rsplit('\\').next() == Some(&target))
}

pub fn name_of(pin: &LaunchItem, app: Option<&App>) -> String {
    if !pin.name.is_empty() { return pin.name.clone(); }
    app.map_or_else(|| plain_name(&pin.action), |a| a.name.clone())
}

fn plain_name(action: &Action) -> String {
    match action {
        Action::Open { target } => {
            let tail = target.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(target);
            tail.trim_end_matches(".lnk").trim_end_matches(".exe").to_string()
        }
        Action::System { command } => match command.as_str() {
            "startMenu" => "Start", "showDesktop" => "Show desktop", "settings" => "Settings", "lock" => "Lock", "search" => "Search",
            "taskView" => "Task view", "studio" => "WinThemr", _ => command,
        }.to_string(),
        Action::Media { command } => match command.as_str() {
            "playPause" => "Play or pause", "next" => "Next", "previous" => "Previous", "mute" => "Mute", "volumeUp" => "Louder", "volumeDown" => "Quieter", _ => command,
        }.to_string(),
        Action::ApplyTheme { id } => format!("Theme: {id}"),
        Action::ToggleWidget { id } => format!("Widget: {id}"),
        Action::None => String::new(),
    }
}

/// The theme's own choice, then the icon pack, then the picture Windows has.
/// Built-in launcher icons give way to a pack, so one set covers everything.
pub fn art(pin: &LaunchItem, app: Option<&App>, pack: Option<&IconPack>) -> Art {
    let stock = pin.icon.as_deref().and_then(|i| i.strip_prefix("builtin:icon/"));
    if let (Some(icon), None) = (&pin.icon, stock) { return Art::Asset(icon.clone()); }
    let role = stock.map_or("", |s| s.trim_end_matches("-light").trim_end_matches("-dark"));
    let command = match &pin.action {
        Action::System { command } => match command.as_str() { "startMenu" => "start", "showDesktop" => "computer", "lock" => "security", c @ ("settings" | "search" | "taskView") => c, _ => "" },
        _ => "",
    };
    let names = [target(&pin.action).unwrap_or(command), app.map_or("", |a| &a.id), app.and_then(|a| a.exe.as_deref()).unwrap_or(""), role];
    if let Some(art) = from_pack(pack, &names) { return art; }
    if let Some(icon) = &pin.icon { return Art::Asset(icon.clone()); }
    match &pin.action {
        Action::Open { target } => match (app, target.to_lowercase()) {
            (Some(app), _) => Art::Shell(app.id.clone()),
            (_, t) if t.starts_with("ms-settings:") => Art::Glyph("E713"),
            (_, t) if t.starts_with("http") => Art::Glyph("E774"),
            _ => Art::Shell(target.clone()),
        },
        Action::System { command } => Art::Glyph(match command.as_str() {
            "startMenu" => "E80A", "showDesktop" => "E977", "settings" => "E713", "lock" => "E72E", "search" => "E721", "taskView" => "E7C4", _ => "E790",
        }),
        Action::Media { command } => Art::Glyph(match command.as_str() {
            "next" => "E893", "previous" => "E892", "mute" => "E74F", "volumeUp" => "E995", "volumeDown" => "E993", _ => "E768",
        }),
        Action::ApplyTheme { .. } => Art::Glyph("E790"),
        Action::ToggleWidget { .. } => Art::Glyph("E71D"),
        Action::None => Art::Glyph("E734"),
    }
}

/// The pack's picture for an app under any of its names.
pub fn from_pack(pack: Option<&IconPack>, names: &[&str]) -> Option<Art> {
    iconpack::find(pack?, names).map(Art::Asset)
}

/// The theme's icon pack, when our own dock and Start should use it.
pub fn pack_of(theme: &winthemr_theme::Theme) -> Option<&IconPack> {
    theme.icons.pack.as_ref().filter(|p| p.dock)
}

/// A dock is never empty: these are pinned until the theme or user says more.
pub fn defaults(apps: &[App]) -> Vec<LaunchItem> {
    ["Microsoft.Windows.Explorer", "MSEdge", "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
        "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "notepad.exe", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "calc.exe", "Microsoft.WindowsStore_8wekyb3d8bbwe!App"]
        .iter()
        .filter_map(|id| installed::find(apps, id))
        .fold(vec![], |mut found: Vec<&App>, app| {
            if !found.iter().any(|f| f.name == app.name) { found.push(app); }
            found
        })
        .into_iter()
        .take(6)
        .map(pin_for)
        .collect()
}

pub fn pin_for(app: &App) -> LaunchItem {
    LaunchItem { name: app.name.clone(), icon: None, action: Action::Open { target: launch::app_target(&app.id) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str, target: &str) -> LaunchItem {
        LaunchItem { name: name.into(), icon: None, action: Action::Open { target: target.into() } }
    }
    fn window(hwnd: isize, app: &str, exe: &str) -> Window {
        Window { hwnd, title: format!("Window {hwnd}"), app: app.into(), exe: exe.into() }
    }

    #[test]
    fn groups_windows_under_their_pin() {
        let apps = [App { id: "Notes!App".into(), name: "Notes".into(), exe: None }, App { id: "Ed".into(), name: "Ed".into(), exe: Some("c:\\ed.exe".into()) }];
        let pins = [open("", "shell:AppsFolder\\Notes!App"), open("Web", "https://example.com"), open("", "tool.exe")];
        let windows = [window(1, "Notes!App", "c:\\host.exe"), window(2, "c:\\ed.exe", "c:\\ed.exe"), window(3, "Notes!App", ""), window(4, "c:\\x\\tool.exe", "c:\\x\\tool.exe"), window(5, "c:\\ed.exe", "c:\\ed.exe")];
        let items = build(&pins, &windows, &apps, true, None);
        let got: Vec<_> = items.iter().map(|i| (i.name.as_str(), i.windows.clone())).collect();
        assert_eq!(got, [("Notes", vec![1, 3]), ("Web", vec![]), ("tool", vec![4]), ("Ed", vec![2, 5])]);
        assert_eq!(items[1].art, Art::Glyph("E774"));
        assert_eq!(build(&pins, &windows, &apps, false, None).len(), 3);
    }

    #[test]
    fn a_pack_replaces_everything_but_the_themes_own_pictures() {
        let files = ["browser", "music", "start"].map(|r| (r.to_string(), format!("{r}.png"))).into();
        let pack = IconPack { files, ..Default::default() };
        let picture = |icon: Option<&str>, action: Action| art(&LaunchItem { name: "x".into(), icon: icon.map(Into::into), action }, None, Some(&pack));
        let open = |target: &str| Action::Open { target: target.into() };
        assert_eq!(picture(Some("builtin:icon/browser-dark"), open("https://example.org")), Art::Asset("browser.png".into()));
        assert_eq!(picture(Some("builtin:icon/music"), open("jukebox.exe")), Art::Asset("music.png".into()));
        assert_eq!(picture(Some("mine.png"), open("chrome.exe")), Art::Asset("mine.png".into()));
        assert_eq!(picture(Some("builtin:icon/book"), open("books.exe")), Art::Asset("builtin:icon/book".into()));
        assert_eq!(picture(None, Action::System { command: "startMenu".into() }), Art::Asset("start.png".into()));
        assert_eq!(picture(None, Action::System { command: "lock".into() }), Art::Glyph("E72E"));
        let running = build(&[], &[window(1, "Spotify", "c:\\spotify.exe")], &[], true, Some(&pack));
        assert_eq!(running[0].art, Art::Asset("music.png".into()));
    }

    #[test]
    fn keys_are_unique_and_stable() {
        let pins = [open("A", "a.exe"), open("A", "a.exe"), open("B", "b.exe")];
        let keys = |pins: &[LaunchItem]| build(pins, &[], &[], true, None).into_iter().map(|i| i.key).collect::<Vec<_>>();
        assert_eq!(keys(&pins), ["a.exe", "a.exe#1", "b.exe"]);
        assert_eq!(keys(&pins[1..]), ["a.exe", "b.exe"]);
    }
}
