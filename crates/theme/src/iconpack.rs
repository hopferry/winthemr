//! Which picture of an icon pack belongs to which app.
//!
//! Apps are known by program ("chrome.exe", with or without its folder), by
//! AppUserModelID, by link ("ms-settings:") or by role ("browser").
use crate::{builtin, resolve_asset, Asset, AssetRef, IconPack, Theme};
use std::path::Path;

pub const ROLES: [&str; 27] = ["files", "browser", "mail", "music", "photos", "video", "notes", "terminal", "settings", "store",
    "games", "chat", "code", "calendar", "calculator", "camera", "documents", "downloads", "folder", "trash", "trashFull", "map",
    "clock", "paint", "weather", "start", "other"];

/// Names per role, in lower case: programs with their `.exe`, everything else
/// is the start of an AppUserModelID, up to the publisher's code.
pub const APPS: &[(&str, &[&str])] = &[
    ("files", &["explorer.exe", "microsoft.windows.explorer", "files.exe", "49306atecsolution.filesuwp", "totalcmd.exe", "totalcmd64.exe",
        "dopus.exe", "doublecmd.exe", "freecommander.exe", "onecommander.exe", "7zfm.exe", "winrar.exe", "peazip.exe", "bandizip.exe",
        "dropbox.exe", "onedrive.exe", "googledrivefs.exe"]),
    ("browser", &["chrome.exe", "chrome", "msedge.exe", "msedge", "microsoft.microsoftedge", "firefox.exe", "308046b0af4a39cb",
        "mozilla.firefox", "brave.exe", "brave", "opera.exe", "operastable", "opera_gx.exe", "launcher_opera.exe", "vivaldi.exe",
        "vivaldi", "arc.exe", "thebrowsercompany.arc", "zen.exe", "librewolf.exe", "waterfox.exe", "floorp.exe", "chromium.exe",
        "chromium", "tor.exe", "iexplore.exe", "duckduckgo.exe", "duckduckgo.desktopbrowser", "comet.exe", "dia.exe", "http:", "https:",
        "browser:"]),
    ("mail", &["outlook.exe", "olk.exe", "microsoft.office.outlook.exe", "microsoft.outlookforwindows", "hxoutlook.exe",
        "microsoft.windowscommunicationsapps", "thunderbird.exe", "mozilla.thunderbird", "mailspring.exe", "em client.exe",
        "mailclient.exe", "betterbird.exe", "protonmail.exe", "proton mail.exe", "mailto:"]),
    ("music", &["spotify.exe", "spotify", "spotifyab.spotifymusic", "itunes.exe", "appleinc.itunes", "applemusic.exe",
        "appleinc.applemusicwin", "tidal.exe", "deezer.exe", "deezer.62021768415af", "foobar2000.exe", "winamp.exe", "musicbee.exe",
        "aimp.exe", "microsoft.zunemusic", "wmplayer.exe", "microsoft.windows.mediaplayer32", "youtube music.exe", "youtube-music.exe",
        "amazon music.exe", "amazonmobilellc.amazonmusic", "audacity.exe", "fl64.exe", "ableton live.exe", "plexamp.exe",
        "shell:my music", "mswindowsmusic:", "spotify:"]),
    ("photos", &["microsoft.windows.photos", "photos.exe", "i_view64.exe", "i_view32.exe", "xnview.exe", "xnviewmp.exe", "imageglass.exe",
        "nomacs.exe", "lightroom.exe", "lightroomclassic.exe", "darktable.exe", "digikam.exe", "picasa3.exe", "icloudphotos.exe",
        "faststone.exe", "fsviewer.exe", "shell:my pictures", "ms-photos:"]),
    ("video", &["vlc.exe", "videolan.vlc", "mpc-hc64.exe", "mpc-be64.exe", "mpv.exe", "potplayermini64.exe", "kmplayer.exe",
        "netflix.exe", "4df9e0f8.netflix", "disney.37853fc22b2ce", "primevideo.exe", "amazonvideo.primevideo", "plex.exe", "kodi.exe",
        "video.ui.exe", "microsoft.zunevideo", "adobe premiere pro.exe", "afterfx.exe", "resolve.exe", "obs64.exe", "obs32.exe",
        "clipchamp.clipchamp", "handbrake.exe", "capcut.exe", "shotcut.exe", "kdenlive.exe", "streamlabs obs.exe", "stremio.exe",
        "jellyfinmediaplayer.exe", "freetube.exe", "shell:my video", "mswindowsvideo:"]),
    ("notes", &["notepad.exe", "microsoft.windowsnotepad", "notepad++.exe", "onenote.exe", "microsoft.office.onenote.exe",
        "onenoteim.exe", "microsoft.office.onenote", "obsidian.exe", "md.obsidian", "notion.exe", "notion.id", "evernote.exe",
        "joplin.exe", "simplenote.exe", "logseq.exe", "standard notes.exe", "microsoft.microsoftstickynotes", "microsoft.notes.exe",
        "todoist.exe", "microsoft.todos", "ticktick.exe", "typora.exe", "anytype.exe", "bear.exe", "wordpad.exe"]),
    ("terminal", &["windowsterminal.exe", "wt.exe", "microsoft.windowsterminal", "microsoft.windowsterminalpreview", "cmd.exe",
        "powershell.exe", "powershell_ise.exe", "pwsh.exe", "microsoft.powershell", "conhost.exe", "openconsole.exe", "wsl.exe",
        "ubuntu.exe", "canonicalgrouplimited.ubuntu", "git-bash.exe", "mintty.exe", "alacritty.exe", "wezterm-gui.exe", "kitty.exe",
        "putty.exe", "hyper.exe", "tabby.exe", "warp.exe", "conemu64.exe", "ghostty.exe"]),
    ("settings", &["systemsettings.exe", "windows.immersivecontrolpanel", "control.exe", "microsoft.windows.controlpanel", "ms-settings:",
        "taskmgr.exe", "mmc.exe", "regedit.exe", "powertoys.exe", "microsoft.powertoys.settingsui", "nvidia app.exe", "nvcplui.exe",
        "nvidiacorp.nvidiacontrolpanel", "radeonsoftware.exe", "ghub.exe", "lghub.exe", "lghub_agent.exe", "msinfo32.exe", "winthemr.exe"]),
    ("store", &["winstore.app.exe", "microsoft.windowsstore", "ms-windows-store:"]),
    ("games", &["steam.exe", "steamwebhelper.exe", "valve.steam", "valve.steam.client", "steam:", "epicgameslauncher.exe",
        "com.epicgames.launcher:", "galaxyclient.exe", "gog.com.galaxy", "battle.net.exe", "battle.net launcher.exe", "ubisoftconnect.exe",
        "upc.exe", "eadesktop.exe", "ealauncher.exe", "origin.exe", "riotclientux.exe", "riotclientservices.exe", "leagueclient.exe",
        "leagueclientux.exe", "microsoft.gamingapp", "microsoft.xboxapp", "xboxpcapp.exe", "itch.exe", "playnite.desktopapp.exe",
        "playnite.fullscreenapp.exe", "heroic.exe", "minecraftlauncher.exe", "minecraft.exe", "microsoft.4297127d64ec6",
        "microsoft.minecraftuwp", "prismlauncher.exe", "robloxplayerbeta.exe", "robloxcorporation.roblox",
        "microsoft.microsoftsolitairecollection", "rockstargameslauncher.exe", "dolphin.exe", "retroarch.exe",
        "geforcenow.exe"]),
    ("chat", &["discord.exe", "com.squirrel.discord.discord", "discordptb.exe", "discordcanary.exe", "vesktop.exe", "slack.exe",
        "com.squirrel.slack.slack", "91750d7e.slack", "teams.exe", "ms-teams.exe", "msteams", "microsoft.teams",
        "com.squirrel.teams.teams", "zoom.exe", "zoom.us", "zoom.zoom.zoommeetings", "whatsapp.exe", "whatsapp.root.exe",
        "5319275a.whatsappdesktop", "telegram.exe", "telegram.telegramdesktop", "telegrammessengerllp.telegramdesktop", "signal.exe",
        "org.whispersystems.signal-desktop", "skype.exe", "microsoft.skypeapp", "messenger.exe", "facebook.317180b0bb486", "element.exe",
        "wechat.exe", "weixin.exe", "line.exe", "viber.exe", "mattermost.exe", "ts3client_win64.exe", "teamspeak.exe",
        "chatgpt.exe", "openai.chatgpt-desktop", "claude.exe", "com.squirrel.anthropicclaude.claude", "copilot.exe", "microsoft.copilot"]),
    ("code", &["code.exe", "microsoft.visualstudiocode", "code - insiders.exe", "microsoft.visualstudiocodeinsiders", "vscodium.exe",
        "vscodium", "vscodium.vscodium", "cursor.exe", "anysphere.cursor", "windsurf.exe", "zed.exe", "devenv.exe", "sublime_text.exe",
        "atom.exe", "idea64.exe", "pycharm64.exe", "webstorm64.exe", "clion64.exe", "rider64.exe", "goland64.exe", "phpstorm64.exe",
        "rustrover64.exe", "rubymine64.exe", "datagrip64.exe", "fleet.exe", "studio64.exe", "eclipse.exe", "netbeans64.exe",
        "githubdesktop.exe", "com.squirrel.githubdesktop.githubdesktop", "gitkraken.exe", "sourcetree.exe", "fork.exe", "postman.exe",
        "insomnia.exe", "docker desktop.exe", "unity.exe", "unity hub.exe", "unrealeditor.exe", "godot.exe", "arduino ide.exe",
        "gvim.exe", "nvim-qt.exe", "neovide.exe", "emacs.exe", "runemacs.exe", "dbeaver.exe", "matlab.exe", "rstudio.exe"]),
    ("calendar", &["hxcalendarappimm.exe", "microsoft.windowslive.calendar", "notion calendar.exe", "fantastical.exe", "outlookcal:"]),
    ("calculator", &["calculatorapp.exe", "calculator.exe", "calc.exe", "microsoft.windowscalculator", "calculator:", "ms-calculator:",
        "speedcrunch.exe"]),
    ("camera", &["windowscamera.exe", "microsoft.windowscamera", "microsoft.windows.camera:", "snippingtool.exe",
        "microsoft.screensketch", "sharex.exe", "greenshot.exe", "lightshot.exe", "flameshot.exe", "ms-screenclip:"]),
    ("documents", &["winword.exe", "microsoft.office.winword.exe", "excel.exe", "microsoft.office.excel.exe", "powerpnt.exe",
        "microsoft.office.powerpnt.exe", "msaccess.exe", "mspub.exe", "visio.exe", "microsoft.microsoftofficehub", "soffice.exe",
        "soffice.bin", "libreoffice", "swriter.exe", "scalc.exe", "simpress.exe", "onlyoffice.exe", "desktopeditors.exe", "wps.exe",
        "acrobat.exe", "acrord32.exe", "adobe.acrobat", "adobeacrobatdcpdf", "foxitpdfreader.exe", "foxitpdfeditor.exe",
        "sumatrapdf.exe", "pdfxedit.exe", "calibre.exe", "kindle.exe", "zotero.exe", "shell:personal", "documents"]),
    ("downloads", &["qbittorrent.exe", "utorrent.exe", "bittorrent.exe", "deluge.exe", "transmission-qt.exe", "idman.exe",
        "jdownloader2.exe", "fdm.exe", "motrix.exe", "shell:downloads"]),
    ("trash", &["shell:recyclebinfolder"]),
    ("map", &["maps.exe", "microsoft.windowsmaps", "googleearth.exe", "bingmaps:"]),
    ("clock", &["time.exe", "microsoft.windowsalarms", "ms-clock:"]),
    ("paint", &["mspaint.exe", "microsoft.paint", "microsoft.mspaint", "photoshop.exe", "adobe.photoshop", "illustrator.exe",
        "adobe.illustrator", "indesign.exe", "krita.exe", "kritaapplication", "gimp.exe", "gimp-2.10.exe", "gimp-3.exe", "gimp-3.0.exe",
        "paintdotnet.exe", "dotpdn", "dotpdnllc.paint.net", "inkscape.exe", "org.inkscape.inkscape", "clipstudiopaint.exe",
        "affinity.exe", "photo.exe", "designer.exe", "aseprite.exe", "blender.exe", "blender.blender", "figma.exe",
        "com.squirrel.figma.figma", "canva.exe", "sai2.exe", "mspaint:", "ms-paint:"]),
    ("weather", &["microsoft.bingweather", "msn.weather.exe", "bingweather:"]),
    ("start", &["startmenuexperiencehost.exe", "microsoft.windows.startmenuexperiencehost"]),
];

/// What kind of app this is, or `None` for one nobody has told us about.
pub fn role(app: &str) -> Option<&'static str> {
    if let Some(role) = ROLES.iter().find(|r| r.eq_ignore_ascii_case(app)) { return Some(role); }
    // One game is not the app that starts it, and its own icon says which it is.
    if ["steam://rungameid", "com.epicgames.launcher://apps"].iter().any(|game| app.starts_with(game)) { return None; }
    names(app).iter().find_map(|name| APPS.iter().find(|(_, apps)| apps.contains(&name.as_str())).map(|(role, _)| *role))
}

/// The names an app can be listed under, most exact first.
fn names(app: &str) -> Vec<String> {
    let app = app.trim().trim_matches('"').to_lowercase();
    let app = app.strip_prefix("shell:appsfolder\\").unwrap_or(&app).to_string();
    let mut names = vec![app.clone()];
    // Web apps carry their browser's name, but they are not the browser.
    if app.contains("_crx_") { return names; }
    let is_path = app.contains(['\\', '/']) && !app.contains("://");
    if let Some(file) = app.rsplit(['\\', '/']).next().filter(|f| is_path && !f.is_empty()) { names.push(file.into()); }
    else if let Some((scheme, _)) = app.split_once(':') { names.push(format!("{scheme}:")); }
    if !app.ends_with(".exe") {
        // Office adds its version: "Microsoft.Office.WINWORD.EXE.15".
        if let Some((program, version)) = app.rsplit_once('.') {
            if !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit()) { names.push(program.into()); }
        }
        // Family_publisher!App, and browsers add a profile: "Chrome.Profile 1".
        let family = app.split(['!', '_']).next().unwrap_or_default();
        names.push(family.into());
        if let Some((first, _)) = family.split_once(".profile ") { names.push(first.into()); }
    }
    names
}

/// The nearest relative, for packs without a picture of their own.
fn stand_in(role: &str) -> Option<&'static str> {
    Some(match role { "trashFull" => "trash", "documents" | "downloads" => "folder", "folder" => "files", _ => return None })
}

/// The picture for a program, AppUserModelID, link or role. `None` means the
/// app keeps its own icon.
pub fn resolve(theme: &Theme, root: impl AsRef<Path>, app: &str) -> Option<Asset> {
    resolve_asset(root, &find(theme.icons.pack.as_ref()?, &[app])?).ok()
}

/// The same as a reference, for one app under all the names it is known by.
/// The pack's own `files` win over the built-in pack; a program wins over its
/// role.
pub fn find(pack: &IconPack, app: &[&str]) -> Option<AssetRef> {
    let names: Vec<String> = app.iter().flat_map(|a| names(a)).collect();
    let own = pack.files.iter().find(|(key, _)| names.iter().any(|n| n.eq_ignore_ascii_case(key)));
    if let Some((_, asset)) = own { return Some(asset.clone()); }
    if let Some(found) = app.iter().find_map(|a| picture(pack, role(a)?)) { return Some(found); }
    let unknown = !pack.keep_unknown && app.iter().any(|a| !a.is_empty()) && !app.iter().any(|a| is_document(a));
    if unknown { picture(pack, "other") } else { None }
}

/// A file or folder of the user, which `other` would only make harder to tell.
fn is_document(app: &str) -> bool {
    let app = app.to_lowercase();
    app.contains(['\\', '/']) && !app.contains("://") && !app.starts_with("shell:appsfolder") && !app.ends_with(".exe")
}

fn picture(pack: &IconPack, role: &str) -> Option<AssetRef> {
    let mut role = role;
    loop {
        if let Some((_, asset)) = pack.files.iter().find(|(key, _)| key.eq_ignore_ascii_case(role)) { return Some(asset.clone()); }
        if let Some(id) = pack_id(pack) {
            let name = format!("iconpack/{id}/{role}");
            if builtin::asset(&name).is_some() { return Some(format!("builtin:{name}")); }
        }
        role = stand_in(role)?;
    }
}

fn pack_id(pack: &IconPack) -> Option<&str> {
    pack.builtin.as_deref().map(|name| name.rsplit('/').next().unwrap_or(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_have_their_role() {
        for (app, expected) in [
            (r"C:\Program Files\Google\Chrome\Application\chrome.exe", "browser"), ("Chrome.Profile 1", "browser"), ("MSEdge", "browser"),
            ("308046B0AF4A39CB", "browser"), ("explorer.exe", "files"), ("Microsoft.Windows.Explorer", "files"), ("OUTLOOK.EXE", "mail"),
            ("Microsoft.Office.WINWORD.EXE.15", "documents"), ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "music"),
            ("com.squirrel.Discord.Discord", "chat"), ("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "terminal"),
            ("Microsoft.VisualStudioCode", "code"), ("Photoshop.exe", "paint"), ("steam://open/games", "games"), (r"shell:AppsFolder\MSEdge", "browser"),
            ("ms-settings:display", "settings"), ("https://example.org/a.exe", "browser"), ("Browser", "browser"), ("trashFull", "trashFull"),
            ("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "settings"),
        ] { assert_eq!(role(app), Some(expected), "{app}"); }
        for app in ["", "steam://rungameid/400", "chrome_proxy.exe", "Chrome._crx_agimnkijcaahngcdmfeangaknmldooml", "my-tool.exe", r"C:\chrome.exe\tool.exe", "!", "_"] {
            assert_eq!(role(app), None, "{app}");
        }
    }

    #[test]
    fn the_table_is_tidy() {
        let mut seen = std::collections::HashSet::new();
        for (role, apps) in APPS {
            assert!(ROLES.contains(role), "{role}");
            for app in *apps { assert!(seen.insert(app) && *app == app.to_lowercase(), "{app} is listed twice or has capitals"); }
        }
    }

    #[test]
    fn own_files_win_and_missing_pictures_have_a_stand_in() {
        let root = std::env::temp_dir().join(format!("winthemr-iconpack-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for name in ["chat", "discord", "folder", "other"] { std::fs::write(root.join(format!("{name}.png")), name).unwrap(); }
        let files = [("chat", "chat.png"), ("Discord.exe", "discord.png"), ("folder", "folder.png"), ("other", "other.png")];
        let mut theme = Theme::default();
        assert!(resolve(&theme, &root, "discord.exe").is_none(), "no pack, no icons");
        theme.icons.pack = Some(IconPack { files: files.map(|(k, v)| (k.to_string(), v.to_string())).into(), ..Default::default() });
        let found = |theme: &Theme, app| resolve(theme, &root, app).map(|a| String::from_utf8(a.bytes().unwrap().into_owned()).unwrap());
        assert_eq!(found(&theme, r"D:\Apps\discord.exe").as_deref(), Some("discord"));
        assert_eq!(found(&theme, "slack.exe").as_deref(), Some("chat"));
        assert_eq!(found(&theme, "downloads").as_deref(), Some("folder"));
        assert_eq!((found(&theme, "trashFull"), found(&theme, "unknown.exe")), (None, None));
        theme.icons.pack.as_mut().unwrap().keep_unknown = false;
        assert_eq!(found(&theme, "unknown.exe").as_deref(), Some("other"));
        assert_eq!(found(&theme, r"C:\Users\me\letter.docx"), None);
        let pack = theme.icons.pack.as_ref().unwrap();
        assert_eq!(find(pack, &["Vendor.Unknown", r"c:\x\slack.exe"]).as_deref(), Some("chat.png"), "any name will do");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn built_in_packs_are_complete() {
        for (id, roles) in builtin::icon_packs() {
            for role in ROLES { assert!(roles.contains(&role), "{id} has no {role}"); }
            let mut theme = Theme::default();
            theme.icons.pack = Some(IconPack { builtin: Some(format!("builtin:iconpack/{id}")), ..Default::default() });
            assert!(matches!(resolve(&theme, ".", "firefox.exe"), Some(Asset::Builtin { name, .. }) if name.ends_with("browser.png")));
        }
    }
}
