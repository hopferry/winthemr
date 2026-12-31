//! Everything Start can open or do.
use super::session::Power;
use crate::apps::{installed, launch, recent::Recent, search, App};
use crate::dock::items::{self, Art};
use std::ops::Range;
use winthemr_theme::{Action, IconPack, LaunchItem};

#[derive(Debug, Clone, PartialEq)]
pub enum Run {
    /// `from_theme`: a shared theme asked for it, so the user confirms once.
    Action { action: Action, from_theme: bool },
    Power(Power),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    /// What it is, in one word: "App", "File", "Setting".
    pub kind: &'static str,
    pub art: Art,
    pub run: Run,
    /// The installed app behind it, so nothing is listed twice.
    pub app: Option<String>,
}

/// All entries in one list, so a plain number can name any of them.
#[derive(Debug, Clone, Default)]
pub struct Entries {
    pub list: Vec<Entry>,
    pub pinned: Range<usize>,
    pub apps: Range<usize>,
    pub recent: Range<usize>,
}

impl Entries {
    pub fn new(pins: &[LaunchItem], theme_pins: &[LaunchItem], apps: &[App], recent: &[Recent], pack: Option<&IconPack>) -> Self {
        let mut list: Vec<Entry> = pins.iter().map(|pin| {
            let app = match &pin.action { Action::Open { target } => installed::find(apps, target), _ => None };
            Entry { name: items::name_of(pin, app), kind: "App", art: items::art(pin, app, pack), run: Run::Action { action: pin.action.clone(), from_theme: theme_pins.contains(pin) }, app: app.map(|a| a.id.clone()) }
        }).collect();
        let pinned = 0..list.len();
        list.extend(apps.iter().map(|app| {
            let art = items::from_pack(pack, &[&app.id, app.exe.as_deref().unwrap_or("")]).unwrap_or_else(|| Art::Shell(app.id.clone()));
            Entry { name: app.name.clone(), kind: "App", art, run: open(&launch::app_target(&app.id)), app: Some(app.id.clone()) }
        }));
        let apps = pinned.end..list.len();
        list.extend(recent.iter().map(|r| Entry { name: r.name.clone(), kind: "File", art: Art::Shell(r.target.clone()), run: open(&r.target), app: None }));
        let recent = apps.end..list.len();
        list.extend(Power::ALL.into_iter().filter(|p| p.is_available()).map(|p| Entry { name: p.label().into(), kind: "Power", art: Art::Glyph(p.glyph()), run: Run::Power(p), app: None }));
        list.extend(SETTINGS.iter().map(|(name, page)| Entry { name: (*name).into(), kind: "Setting", art: items::from_pack(pack, &["settings"]).unwrap_or(Art::Glyph("E713")), run: open(&format!("ms-settings:{page}")), app: None }));
        Self { list, pinned, apps, recent }
    }

    /// Best matches first. Pins are left out: the app itself is in the list.
    pub fn search(&self, query: &str, max: usize) -> Vec<usize> {
        let from = if self.apps.is_empty() { 0 } else { self.pinned.end };
        let mut found: Vec<usize> = search::rank(query, self.list[from..].iter().map(|e| e.name.as_str())).into_iter().map(|i| i + from).take(max * 2).collect();
        // Apps before files before settings, but only among similar matches.
        let best = found.first().copied();
        found.sort_by_key(|i| (Some(*i) != best, match self.list[*i].kind { "App" => 0, "File" => 1, _ => 2 }));
        found.truncate(max);
        found
    }

    /// Pinned things, then every other app.
    pub fn pinned_first(&self) -> Vec<usize> {
        let rest = self.apps.clone().filter(|i| !self.pinned.clone().any(|p| self.list[p].app == self.list[*i].app));
        self.pinned.clone().chain(rest).collect()
    }
}

fn open(target: &str) -> Run {
    Run::Action { action: Action::Open { target: target.into() }, from_theme: false }
}

/// What people keep in Start, in the order most would expect.
pub fn default_pins(apps: &[App]) -> Vec<LaunchItem> {
    const FIRST: [&str; 16] = ["msedge", "Microsoft.Windows.Explorer", "settings", "microsoft store", "photos", "mail", "calendar", "notepad", "calculator",
        "paint", "terminal", "clock", "spotify", "firefox", "google chrome", "windows powershell"];
    let mut pins: Vec<&App> = vec![];
    for app in FIRST.iter().filter_map(|n| installed::find(apps, n)).chain(apps) {
        if pins.len() >= 12 { break; }
        if !pins.iter().any(|p| p.id == app.id) { pins.push(app); }
    }
    pins.into_iter().map(items::pin_for).collect()
}

/// Settings pages under the words people look for.
const SETTINGS: &[(&str, &str)] = &[
    ("Display settings", "display"), ("Night light", "nightlight"), ("Sound settings", "sound"), ("Notifications", "notifications"),
    ("Power and battery", "powersleep"), ("Storage", "storagesense"), ("Bluetooth and devices", "bluetooth"), ("Printers", "printers"),
    ("Mouse settings", "mousetouchpad"), ("Touchpad", "devices-touchpad"), ("Network and internet", "network"), ("Wi-Fi", "network-wifi"),
    ("VPN", "network-vpn"), ("Background and wallpaper", "personalization-background"), ("Colours", "colors"), ("Lock screen settings", "lockscreen"),
    ("Taskbar settings", "taskbar"), ("Installed apps", "appsfeatures"), ("Default apps", "defaultapps"), ("Startup apps", "startupapps"),
    ("Your account", "yourinfo"), ("Sign-in options", "signinoptions"), ("Date and time", "dateandtime"), ("Language and region", "regionlanguage"),
    ("Accessibility", "easeofaccess"), ("Privacy and security", "privacy"), ("Windows Update", "windowsupdate"), ("About this PC", "about"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Entries {
        let app = |id: &str, name: &str| App { id: id.into(), name: name.into(), exe: None };
        let apps = [app("a", "Calculator"), app("b", "Notepad"), app("c", "Sound Recorder")];
        let pins = [items::pin_for(&apps[1])];
        let recent = [Recent { name: "notes.txt".into(), target: "C:\\notes.lnk".into() }];
        Entries::new(&pins, &[], &apps, &recent, None)
    }

    #[test]
    fn search_covers_apps_files_settings_and_power() {
        let e = sample();
        let first = |q: &str| e.search(q, 8).first().map(|i| (e.list[*i].name.as_str(), e.list[*i].kind));
        assert_eq!(first("note"), Some(("Notepad", "App")));
        assert_eq!(first("notes"), Some(("notes.txt", "File")));
        assert_eq!(first("restart"), Some(("Restart", "Power")));
        assert_eq!(first("wifi").or(first("wi-fi")), Some(("Wi-Fi", "Setting")));
        assert_eq!(first("sound rec"), Some(("Sound Recorder", "App")));
        assert_eq!(e.search("note", 8).len(), 2, "a pinned app is listed once");
    }

    #[test]
    fn pinned_apps_are_not_repeated() {
        let e = sample();
        let names: Vec<_> = e.pinned_first().into_iter().map(|i| e.list[i].name.as_str()).collect();
        assert_eq!(names, ["Notepad", "Calculator", "Sound Recorder"]);
    }
}
