//! Installed apps, read from the shell's own list (`shell:AppsFolder`), which
//! holds desktop and Store apps alike.
use std::collections::HashMap;
use windows::core::{Result, PWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2,
    SHGetKnownFolderItem, KF_FLAG_DEFAULT, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};
use windows::core::{Interface, GUID};

/// System.Link.Arguments of a desktop app.
const LINK_ARGUMENTS: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x436f2667_14e2_4feb_b30a_146c53b5b674),
    pid: 100,
};
/// System.Link.TargetParsingPath: the program behind a desktop app.
const LINK_TARGET: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25),
    pid: 2,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    /// AppUserModelID, which is also the name inside `shell:AppsFolder`.
    pub id: String,
    pub name: String,
    /// Lowercase path of the program, for desktop apps. Shortcuts that pass it
    /// something only have it when no other app does: a developer prompt is not
    /// *the* Command Prompt.
    pub exe: Option<String>,
}

/// Every app a person could want to open, sorted by name. COM must be ready.
pub fn list() -> Result<Vec<App>> {
    let mut found = Vec::with_capacity(128);
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            let mut got = 0;
            if items.Next(&mut next, Some(&mut got)).is_err() || got == 0 {
                break;
            }
            if let Some(app) = next[0].take().and_then(|item| describe(&item)) {
                found.push(app);
            }
        }
    }
    let mut apps = owners(found);
    apps.retain(|a| !is_clutter(a));
    apps.sort_by_cached_key(|a| a.name.to_lowercase());
    apps.dedup_by(|a, b| a.name == b.name && a.exe.is_some() && a.exe == b.exe);
    Ok(apps)
}

/// Reads the list on its own thread and sends it as an `InstalledApps`.
pub fn list_for(poster: &crate::render::Poster, component: &'static str) {
    let poster = poster.clone();
    std::thread::spawn(move || {
        super::watch::init_com();
        match list() {
            Ok(apps) => {
                crate::log!("{component}: {} apps", apps.len());
                poster.to(component, InstalledApps(apps));
            }
            Err(e) => crate::log!("could not list apps: {e}"),
        }
    });
}
pub struct InstalledApps(pub Vec<App>);

/// Finds the app a theme or shortcut means: an id, a path, a file name such as
/// `notepad.exe`, or simply the app's name.
pub fn find<'a>(apps: &'a [App], target: &str) -> Option<&'a App> {
    let wanted = if target.eq_ignore_ascii_case(super::launch::BROWSER) { super::launch::browser()?.to_lowercase() } else { target.to_lowercase() };
    let wanted = wanted.strip_prefix("shell:appsfolder\\").unwrap_or(&wanted);
    // Many shortcuts lead through Explorer; only one of them is Explorer.
    let wanted = if wanted == "explorer.exe" { "microsoft.windows.explorer" } else { wanted };
    let store = super::alias::app_id(wanted).map(|id| id.to_lowercase());
    let wanted = store.as_deref().filter(|id| apps.iter().any(|a| a.id.to_lowercase() == *id)).unwrap_or(wanted);
    let exe_is = |a: &App, name: &str| a.exe.as_deref().is_some_and(|e| e == name || (!name.contains('\\') && e.rsplit('\\').next() == Some(name)));
    apps.iter()
        .find(|a| a.id.to_lowercase() == wanted)
        .or_else(|| apps.iter().find(|a| exe_is(a, wanted)))
        .or_else(|| apps.iter().find(|a| a.name.to_lowercase() == wanted))
}

/// Decides who a program belongs to when several shortcuts start it. The flag
/// says whether a shortcut passes the program something.
fn owners(found: Vec<(App, bool)>) -> Vec<App> {
    let mut starts: HashMap<String, usize> = HashMap::new();
    for exe in found.iter().filter_map(|(a, _)| a.exe.clone()) { *starts.entry(exe).or_default() += 1; }
    found.into_iter().map(|(mut app, passes)| {
        if passes && app.exe.as_ref().is_some_and(|e| starts[e] > 1) { app.exe = None; }
        app
    }).collect()
}

/// The app, and whether its shortcut passes the program something.
unsafe fn describe(item: &IShellItem) -> Option<(App, bool)> {
    let id = take_string(item.GetDisplayName(SIGDN_PARENTRELATIVEPARSING).ok()?);
    let name = take_string(item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?);
    let link = item.cast::<IShellItem2>().ok();
    let read = |key| link.as_ref().and_then(|l| l.GetString(key).ok()).map(|s| take_string(s)).filter(|s| !s.trim().is_empty());
    let exe = read(&LINK_TARGET).map(|s| s.to_lowercase());
    let passes = read(&LINK_ARGUMENTS).is_some();
    (!id.is_empty() && !name.is_empty()).then_some((App { id, name, exe }, passes))
}

/// Copies and frees a string the shell allocated.
pub(super) unsafe fn take_string(s: PWSTR) -> String {
    let text = s.to_string().unwrap_or_default();
    CoTaskMemFree(Some(s.0 as *const _));
    text
}

/// Start menu folders are full of uninstallers, manuals and web links.
fn is_clutter(app: &App) -> bool {
    let name = app.name.to_lowercase();
    let id = app.id.to_lowercase();
    let file = app.exe.as_deref().unwrap_or(&id);
    id.starts_with("http://")
        || id.starts_with("https://")
        || name.starts_with("uninstall ")
        || name == "uninstall"
        || [".txt", ".url", ".chm", ".html", ".htm", ".pdf", ".rtf"].iter().any(|e| file.ends_with(e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str) -> App {
        App { id: id.into(), name: name.into(), exe: None }
    }

    #[test]
    fn hides_uninstallers_and_links() {
        assert!(is_clutter(&app("x", "Uninstall Paint")));
        assert!(is_clutter(&app("https://example.com/", "Help")));
        assert!(is_clutter(&app(r"{GUID}\Tool\readme.txt", "Read me")));
        assert!(!is_clutter(&app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint")));
    }

    #[test]
    fn finds_apps_however_they_are_written() {
        let apps = [
            App { id: "{G}\\Paint.exe".into(), name: "Paint".into(), exe: Some("c:\\windows\\paint.exe".into()) },
            app("Contoso.Notes!App", "Notes"),
        ];
        for (target, name) in [("shell:AppsFolder\\Contoso.Notes!App", "Notes"), ("notes", "Notes"), ("paint.exe", "Paint"),
            ("C:\\Windows\\Paint.exe", "Paint"), ("{g}\\paint.exe", "Paint")] {
            assert_eq!(find(&apps, target).map(|a| a.name.as_str()), Some(name), "{target}");
        }
        assert!(find(&apps, "other.exe").is_none());
    }

    #[test]
    fn a_shortcut_with_arguments_only_owns_what_nobody_else_does() {
        let link = |name: &str, exe: &str, passes| (App { id: name.into(), name: name.into(), exe: Some(exe.into()) }, passes);
        let apps = owners(vec![link("Command Prompt", "c:\\cmd.exe", false), link("Tools Prompt", "c:\\cmd.exe", true), link("Task Manager", "c:\\taskmgr.exe", true)]);
        assert_eq!(find(&apps, "cmd.exe").unwrap().name, "Command Prompt");
        assert_eq!(apps[1].exe, None);
        assert_eq!(find(&apps, "taskmgr.exe").unwrap().name, "Task Manager");
    }

    #[test]
    fn lists_real_apps() {
        super::super::watch::init_com();
        let apps = list().unwrap();
        assert!(apps.len() > 5, "only {} apps", apps.len());
        assert!(apps.iter().any(|a| a.exe.is_some()), "no desktop app has a program path");
        assert!(apps.windows(2).all(|w| w[0].name.to_lowercase() <= w[1].name.to_lowercase()));
    }
}
