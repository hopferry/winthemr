//! Which picture of an icon pack belongs to which app.
//!
//! Apps are known by program ("chrome.exe", with or without its folder), by
//! AppUserModelID, by link ("ms-settings:") or by role ("browser").
use crate::{builtin, resolve_asset, Asset, AssetRef, IconPack, Theme};
use std::path::Path;

pub const ROLES: [&str; 45] = ["files", "browser", "mail", "music", "photos", "video", "notes", "terminal", "settings", "store",
    "games", "chat", "code", "calendar", "calculator", "camera", "documents", "downloads", "folder", "trash", "trashFull", "map",
    "clock", "paint", "weather", "start", "other", "search", "taskView", "widgets", "assistant", "computer", "network", "access",
    "snip", "recorder", "phone", "help", "news", "todo", "cloud", "security", "monitor", "tools", "remote"];

/// Names per role, in lower case: programs with their `.exe`, everything else
/// is the start of an AppUserModelID, up to the publisher's code.
pub const APPS: &[(&str, &[&str])] = &[
    ("files", &["explorer.exe", "microsoft.windows.explorer", "files.exe", "49306atecsolution.filesuwp", "totalcmd.exe", "totalcmd64.exe",
        "dopus.exe", "doublecmd.exe", "freecommander.exe", "onecommander.exe", "7zfm.exe", "winrar.exe", "peazip.exe", "bandizip.exe"]),
    ("browser", &["chrome.exe", "chrome", "msedge.exe", "msedge", "microsoft.microsoftedge", "firefox.exe", "308046b0af4a39cb",
        "mozilla.firefox", "brave.exe", "brave", "opera.exe", "operastable", "opera_gx.exe", "launcher_opera.exe", "vivaldi.exe",
        "vivaldi", "arc.exe", "thebrowsercompany.arc", "zen.exe", "librewolf.exe", "waterfox.exe", "floorp.exe", "chromium.exe",
        "chromium", "tor.exe", "iexplore.exe", "duckduckgo.exe", "duckduckgo.desktopbrowser", "comet.exe", "dia.exe", "http:", "https:",
        "browser:"]),
    ("mail", &["outlook.exe", "olk.exe", "microsoft.office.outlook.exe", "microsoft.outlookforwindows", "hxoutlook.exe",
        "microsoft.windowscommunicationsapps", "thunderbird.exe", "mozilla.thunderbird", "mailspring.exe", "em client.exe",
        "mailclient.exe", "betterbird.exe", "protonmail.exe", "proton mail.exe", "mailto:",
        "microsoft.windowslive.mail"]),
    ("music", &["spotify.exe", "spotify", "spotifyab.spotifymusic", "itunes.exe", "appleinc.itunes", "applemusic.exe",
        "appleinc.applemusicwin", "tidal.exe", "deezer.exe", "deezer.62021768415af", "foobar2000.exe", "winamp.exe", "musicbee.exe",
        "aimp.exe", "microsoft.zunemusic", "wmplayer.exe", "microsoft.windows.mediaplayer32", "youtube music.exe", "youtube-music.exe",
        "amazon music.exe", "amazonmobilellc.amazonmusic", "audacity.exe", "fl64.exe", "ableton live.exe", "plexamp.exe",
        "shell:my music", "mswindowsmusic:", "spotify:"]),
    ("photos", &["microsoft.windows.photos", "photos.exe", "i_view64.exe", "i_view32.exe", "xnview.exe", "xnviewmp.exe", "imageglass.exe",
        "nomacs.exe", "lightroom.exe", "lightroomclassic.exe", "darktable.exe", "digikam.exe", "picasa3.exe", "icloudphotos.exe",
        "faststone.exe", "fsviewer.exe", "shell:my pictures", "ms-photos:",
        "microsoft.microsoft3dviewer", "microsoft.mixedreality.portal"]),
    ("video", &["vlc.exe", "videolan.vlc", "mpc-hc64.exe", "mpc-be64.exe", "mpv.exe", "potplayermini64.exe", "kmplayer.exe",
        "netflix.exe", "4df9e0f8.netflix", "disney.37853fc22b2ce", "primevideo.exe", "amazonvideo.primevideo", "plex.exe", "kodi.exe",
        "video.ui.exe", "microsoft.zunevideo", "adobe premiere pro.exe", "afterfx.exe", "resolve.exe", "obs64.exe", "obs32.exe",
        "clipchamp.clipchamp", "handbrake.exe", "capcut.exe", "shotcut.exe", "kdenlive.exe", "streamlabs obs.exe", "stremio.exe",
        "jellyfinmediaplayer.exe", "freetube.exe", "shell:my video", "mswindowsvideo:"]),
    ("notes", &["notepad.exe", "microsoft.windowsnotepad", "notepad++.exe", "onenote.exe", "microsoft.office.onenote.exe",
        "onenoteim.exe", "microsoft.office.onenote", "obsidian.exe", "md.obsidian", "notion.exe", "notion.id", "evernote.exe",
        "joplin.exe", "simplenote.exe", "logseq.exe", "standard notes.exe", "microsoft.microsoftstickynotes", "microsoft.notes.exe",
        "typora.exe", "anytype.exe", "bear.exe", "wordpad.exe"]),
    ("terminal", &["windowsterminal.exe", "wt.exe", "microsoft.windowsterminal", "microsoft.windowsterminalpreview", "cmd.exe",
        "powershell.exe", "powershell_ise.exe", "pwsh.exe", "microsoft.powershell", "conhost.exe", "openconsole.exe", "wsl.exe",
        "ubuntu.exe", "canonicalgrouplimited.ubuntu", "git-bash.exe", "mintty.exe", "alacritty.exe", "wezterm-gui.exe", "kitty.exe",
        "putty.exe", "hyper.exe", "tabby.exe", "warp.exe", "conemu64.exe", "ghostty.exe",
        "microsoft.windows.shell.rundialog"]),
    ("settings", &["systemsettings.exe", "windows.immersivecontrolpanel", "control.exe", "microsoft.windows.controlpanel", "ms-settings:",
        "powertoys.exe", "microsoft.powertoys.settingsui", "nvidia app.exe", "nvcplui.exe",
        "nvidiacorp.nvidiacontrolpanel", "radeonsoftware.exe", "ghub.exe", "lghub.exe", "lghub_agent.exe", "winthemr.exe",
        "microsoft.windows.controlpanel.taskbar", "microsoft.powertoys"]),
    ("store", &["winstore.app.exe", "microsoft.windowsstore", "ms-windows-store:"]),
    ("games", &["steam.exe", "steamwebhelper.exe", "valve.steam", "valve.steam.client", "steam:", "epicgameslauncher.exe",
        "com.epicgames.launcher:", "galaxyclient.exe", "gog.com.galaxy", "battle.net.exe", "battle.net launcher.exe", "ubisoftconnect.exe",
        "upc.exe", "eadesktop.exe", "ealauncher.exe", "origin.exe", "riotclientux.exe", "riotclientservices.exe", "leagueclient.exe",
        "leagueclientux.exe", "microsoft.gamingapp", "microsoft.xboxapp", "xboxpcapp.exe", "itch.exe", "playnite.desktopapp.exe",
        "playnite.fullscreenapp.exe", "heroic.exe", "minecraftlauncher.exe", "minecraft.exe", "microsoft.4297127d64ec6",
        "microsoft.minecraftuwp", "prismlauncher.exe", "robloxplayerbeta.exe", "robloxcorporation.roblox",
        "microsoft.microsoftsolitairecollection", "rockstargameslauncher.exe", "dolphin.exe", "retroarch.exe",
        "geforcenow.exe",
        "microsoft.xboxgamingoverlay", "gamebar.exe"]),
    ("chat", &["discord.exe", "com.squirrel.discord.discord", "discordptb.exe", "discordcanary.exe", "vesktop.exe", "slack.exe",
        "com.squirrel.slack.slack", "91750d7e.slack", "teams.exe", "ms-teams.exe", "msteams", "microsoft.teams",
        "com.squirrel.teams.teams", "zoom.exe", "zoom.us", "zoom.zoom.zoommeetings", "whatsapp.exe", "whatsapp.root.exe",
        "5319275a.whatsappdesktop", "telegram.exe", "telegram.telegramdesktop", "telegrammessengerllp.telegramdesktop", "signal.exe",
        "org.whispersystems.signal-desktop", "skype.exe", "microsoft.skypeapp", "messenger.exe", "facebook.317180b0bb486", "element.exe",
        "wechat.exe", "weixin.exe", "line.exe", "viber.exe", "mattermost.exe", "ts3client_win64.exe", "teamspeak.exe",
        "microsoft.people", "7ee7776c.linkedinforwindows"]),
    ("code", &["code.exe", "microsoft.visualstudiocode", "code - insiders.exe", "microsoft.visualstudiocodeinsiders", "vscodium.exe",
        "vscodium", "vscodium.vscodium", "cursor.exe", "anysphere.cursor", "windsurf.exe", "zed.exe", "devenv.exe", "sublime_text.exe",
        "atom.exe", "idea64.exe", "pycharm64.exe", "webstorm64.exe", "clion64.exe", "rider64.exe", "goland64.exe", "phpstorm64.exe",
        "rustrover64.exe", "rubymine64.exe", "datagrip64.exe", "fleet.exe", "studio64.exe", "eclipse.exe", "netbeans64.exe",
        "githubdesktop.exe", "com.squirrel.githubdesktop.githubdesktop", "gitkraken.exe", "sourcetree.exe", "fork.exe", "postman.exe",
        "insomnia.exe", "docker desktop.exe", "unity.exe", "unity hub.exe", "unrealeditor.exe", "godot.exe", "arduino ide.exe",
        "gvim.exe", "nvim-qt.exe", "neovide.exe", "emacs.exe", "runemacs.exe", "dbeaver.exe", "matlab.exe", "rstudio.exe"]),
    ("calendar", &["hxcalendarappimm.exe", "microsoft.windowslive.calendar", "notion calendar.exe", "fantastical.exe", "outlookcal:"]),
    ("calculator", &["calculatorapp.exe", "calculator.exe", "calc.exe", "microsoft.windowscalculator", "calculator:", "ms-calculator:",
        "speedcrunch.exe",
        "mip.exe"]),
    ("camera", &["windowscamera.exe", "microsoft.windowscamera", "microsoft.windows.camera:"]),
    ("documents", &["winword.exe", "microsoft.office.winword.exe", "excel.exe", "microsoft.office.excel.exe", "powerpnt.exe",
        "microsoft.office.powerpnt.exe", "msaccess.exe", "mspub.exe", "visio.exe", "microsoft.microsoftofficehub", "soffice.exe",
        "soffice.bin", "libreoffice", "swriter.exe", "scalc.exe", "simpress.exe", "onlyoffice.exe", "desktopeditors.exe", "wps.exe",
        "acrobat.exe", "acrord32.exe", "adobe.acrobat", "adobeacrobatdcpdf", "foxitpdfreader.exe", "foxitpdfeditor.exe",
        "sumatrapdf.exe", "pdfxedit.exe", "calibre.exe", "kindle.exe", "zotero.exe", "shell:personal", "documents",
        "wfs.exe", "xpsrchvw.exe"]),
    ("downloads", &["qbittorrent.exe", "utorrent.exe", "bittorrent.exe", "deluge.exe", "transmission-qt.exe", "idman.exe",
        "jdownloader2.exe", "fdm.exe", "motrix.exe", "shell:downloads"]),
    ("trash", &["shell:recyclebinfolder"]),
    ("map", &["maps.exe", "microsoft.windowsmaps", "googleearth.exe", "bingmaps:"]),
    ("clock", &["time.exe", "microsoft.windowsalarms", "ms-clock:"]),
    ("paint", &["mspaint.exe", "microsoft.paint", "microsoft.mspaint", "photoshop.exe", "adobe.photoshop", "illustrator.exe",
        "adobe.illustrator", "indesign.exe", "krita.exe", "kritaapplication", "gimp.exe", "gimp-2.10.exe", "gimp-3.exe", "gimp-3.0.exe",
        "paintdotnet.exe", "dotpdn", "dotpdnllc.paint.net", "inkscape.exe", "org.inkscape.inkscape", "clipstudiopaint.exe",
        "affinity.exe", "photo.exe", "designer.exe", "aseprite.exe", "blender.exe", "blender.blender", "figma.exe",
        "com.squirrel.figma.figma", "canva.exe", "sai2.exe", "mspaint:", "ms-paint:",
        "microsoft.print3d"]),
    ("weather", &["microsoft.bingweather", "msn.weather.exe", "bingweather:"]),
    ("search", &["searchhost.exe", "search-ms:", "ms-search:"]),
    ("widgets", &["widgets.exe", "microsoftwindows.client.webexperience"]),
    ("assistant", &["copilot.exe", "microsoft.copilot", "microsoft.windows.ai.copilot.provider", "microsoft.549981c3f5f10", "ms-copilot:",
        "chatgpt.exe", "openai.chatgpt-desktop", "claude.exe", "com.squirrel.anthropicclaude.claude", "claude",
        "perplexity.exe"]),
    ("computer", &["shell:mycomputerfolder"]),
    ("network", &["shell:networkplacesfolder", "ms-availablenetworks:"]),
    ("access", &["magnify.exe", "narrator.exe", "osk.exe", "utilman.exe", "voiceaccess.exe",
        "livecaptions.exe", "microsoft.windows.narratorquickstart", "speechuxwiz.exe", "microsoftwindows.voiceaccess", "microsoftwindows.livecaptions"]),
    ("snip", &["snippingtool.exe", "microsoft.screensketch", "sharex.exe", "greenshot.exe", "lightshot.exe",
        "flameshot.exe", "ms-screenclip:"]),
    ("recorder", &["soundrec.exe", "microsoft.windowssoundrecorder", "voicerecorder.exe", "psr.exe"]),
    ("phone", &["phoneexperiencehost.exe", "microsoft.yourphone", "microsoftwindows.crossdevice", "ms-phone:"]),
    ("help", &["gethelp.exe", "microsoft.gethelp", "microsoft.getstarted", "quickassist.exe", "microsoftcorporationii.quickassist",
        "microsoft.windowsfeedbackhub", "webexperiencehost", "winver.exe", "ms-contact-support:"]),
    ("news", &["microsoft.bingnews", "microsoft.startexperiencesapp", "bingnews:"]),
    ("todo", &["microsoft.todos", "todoist.exe", "ticktick.exe", "ms-to-do:"]),
    ("cloud", &["onedrive.exe", "microsoft.skydrive.desktop", "microsoft.onedrive", "dropbox.exe", "googledrivefs.exe",
        "windowsbackup"]),
    ("security", &["securityhealthsystray.exe", "microsoft.sechealthui", "windowsdefender:", "wf.msc", "secpol.msc",
        "microsoftcorporationii.microsoftfamily", "1password.exe", "bitwarden.exe", "keepassxc.exe"]),
    ("monitor", &["taskmgr.exe", "resmon.exe", "perfmon.exe", "perfmon.msc", "dxdiag.exe",
        "msinfo32.exe"]),
    ("tools", &["microsoft.windows.administrativetools", "regedit.exe", "mmc.exe", "eventvwr.exe", "eventvwr.msc",
        "services.msc", "compmgmt.msc", "taskschd.msc", "devmgmt.msc", "diskmgmt.msc",
        "gpedit.msc", "printmanagement.msc", "comexp.msc", "cleanmgr.exe", "dfrgui.exe",
        "msconfig.exe", "mdsched.exe", "recoverydrive.exe", "odbcad32.exe", "iscsicpl.exe",
        "charmap.exe", "microsoft.windows.devhome", "microsoft.powerautomatedesktop", "pad.console.host.exe"]),
    ("remote", &["mstsc.exe", "microsoft.windows.remotedesktop", "microsoft.remotedesktop", "microsoftcorporationii.windows365", "anydesk.exe",
        "teamviewer.exe", "rustdesk.exe", "parsecd.exe"]),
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
        // One family can hold several apps, as Mail and Calendar do.
        if let Some((_, one)) = app.split_once('!').filter(|(_, one)| !one.is_empty()) { names.push(one.into()); }
        let family = app.split(['!', '_']).next().unwrap_or_default();
        names.push(family.into());
        if let Some((first, _)) = family.split_once(".profile ") { names.push(first.into()); }
    }
    names
}

/// The nearest relative, for packs without a picture of their own.
pub const STAND_INS: [(&str, &str); 15] = [("trashFull", "trash"), ("documents", "folder"), ("downloads", "folder"), ("folder", "files"),
    ("computer", "files"), ("cloud", "files"), ("assistant", "chat"), ("snip", "camera"), ("recorder", "music"), ("news", "browser"),
    ("todo", "notes"), ("monitor", "settings"), ("tools", "settings"), ("remote", "computer"), ("widgets", "weather")];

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

/// The name one installed app is listed under in a pack's `files`, the same on
/// every PC. `None` for the few whose id was made up on this one.
pub fn key(id: &str, exe: Option<&str>) -> Option<String> {
    let id = id.trim().to_lowercase();
    // The browser that runs a web app says nothing about it.
    if !id.contains("_crx_") {
        let target = exe.map(str::to_lowercase).or_else(|| id.contains('\\').then(|| id.clone()));
        if let Some(file) = target.as_deref().and_then(|t| t.rsplit(['\\', '/']).next()).filter(|f| !f.is_empty()) { return Some(file.into()); }
    }
    (!id.is_empty() && !id.starts_with("microsoft.autogenerated.")).then_some(id)
}

/// The pack's picture for a role, or the nearest one it has.
pub fn picture(pack: &IconPack, role: &str) -> Option<AssetRef> {
    let mut role = role;
    loop {
        if let Some((_, asset)) = pack.files.iter().find(|(key, _)| key.eq_ignore_ascii_case(role)) { return Some(asset.clone()); }
        if let Some(id) = pack_id(pack) {
            let name = format!("iconpack/{id}/{role}");
            if builtin::asset(&name).is_some() { return Some(format!("builtin:{name}")); }
        }
        role = STAND_INS.iter().find(|(missing, _)| *missing == role)?.1;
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
            ("microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.calendar", "calendar"), ("taskview", "taskView"),
        ] { assert_eq!(role(app), Some(expected), "{app}"); }
        for app in ["", "steam://rungameid/400", "chrome_proxy.exe", "Chrome._crx_agimnkijcaahngcdmfeangaknmldooml", "my-tool.exe", r"C:\chrome.exe\tool.exe", "!", "_"] {
            assert_eq!(role(app), None, "{app}");
        }
    }

    #[test]
    fn a_picture_for_one_app_finds_it_again() {
        let apps = [("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", None), ("MSEdge", Some(r"c:\program files\msedge.exe")), ("Microsoft.Windows.ControlPanel", None),
            (r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\charmap.exe", None), ("Chrome._crx_abcdef", Some(r"c:\chrome\chrome_proxy.exe")), (r"{6D809377}\Tool\Tool.exe", Some(r"d:\tool\tool.exe"))];
        for (id, exe) in apps {
            let key = key(id, exe).unwrap();
            assert!(!key.contains(['\\', '{']), "{key} is only right on one PC");
            let pack = IconPack { files: [(key.clone(), "assets/a.png".to_string())].into(), ..Default::default() };
            let names: Vec<&str> = [Some(id), exe].into_iter().flatten().collect();
            assert_eq!(find(&pack, &names).as_deref(), Some("assets/a.png"), "{id} as {key}");
        }
        assert_eq!(key("Microsoft.AutoGenerated.{0F0A}", None), None);
        assert_eq!(key("Microsoft.AutoGenerated.{0F0A}", Some(r"c:\windows\system32\EventVwr.msc")).as_deref(), Some("eventvwr.msc"));
    }

    /// What a fresh Windows 11 has in Start, on the taskbar and under Windows Tools.
    #[test]
    fn every_app_of_windows_has_a_picture() {
        for app in ["MSEdge", "Microsoft.Windows.Explorer", "Microsoft.WindowsStore_8wekyb3d8bbwe!App", "Microsoft.Windows.Photos_8wekyb3d8bbwe!App",
            "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            "Microsoft.OutlookForWindows_8wekyb3d8bbwe!Microsoft.OutlookforWindows", "Microsoft.WindowsCamera_8wekyb3d8bbwe!App",
            "Microsoft.WindowsAlarms_8wekyb3d8bbwe!App", "Microsoft.WindowsMaps_8wekyb3d8bbwe!App", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
            "Microsoft.Paint_8wekyb3d8bbwe!App", "Microsoft.ScreenSketch_8wekyb3d8bbwe!App", "Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe!App",
            "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Microsoft.BingWeather_8wekyb3d8bbwe!App", "Microsoft.GamingApp_8wekyb3d8bbwe!Microsoft.Xbox.App",
            "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", "Microsoft.ZuneVideo_8wekyb3d8bbwe!Microsoft.ZuneVideo",
            "Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe!App", "Microsoft.YourPhone_8wekyb3d8bbwe!App", "Microsoft.GetHelp_8wekyb3d8bbwe!App",
            "Microsoft.Getstarted_8wekyb3d8bbwe!App", "Microsoft.WindowsFeedbackHub_8wekyb3d8bbwe!App", "Microsoft.BingNews_8wekyb3d8bbwe!AppexNews",
            "MicrosoftCorporationII.QuickAssist_8wekyb3d8bbwe!App", "Microsoft.Todos_8wekyb3d8bbwe!App", "Microsoft.SkyDrive.Desktop", "MSTeams_8wekyb3d8bbwe!MSTeams",
            "Clipchamp.Clipchamp_yxz26nhyzhsrt!App", "Microsoft.MicrosoftSolitaireCollection_8wekyb3d8bbwe!App", "Microsoft.People_8wekyb3d8bbwe!App",
            "Microsoft.Copilot_8wekyb3d8bbwe!App", "Microsoft.PowerAutomateDesktop_8wekyb3d8bbwe!PAD.Console", "Microsoft.Windows.DevHome_8wekyb3d8bbwe!App",
            "MicrosoftCorporationII.MicrosoftFamily_8wekyb3d8bbwe!App", "Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe!Microsoft.MicrosoftOfficeHub",
            "Microsoft.SecHealthUI_8wekyb3d8bbwe!SecHealthUI", "MicrosoftWindows.Client.CBS_cw5n1h2txyewy!WindowsBackup",
            "MicrosoftWindows.Client.CBS_cw5n1h2txyewy!WebExperienceHost", "Microsoft.549981C3F5F10_8wekyb3d8bbwe!App", "7EE7776C.LinkedInforWindows_w1wdnht996qgy!App",
            "Microsoft.Windows.ControlPanel", "Microsoft.Windows.AdministrativeTools", "Microsoft.Windows.Shell.RunDialog", "Microsoft.Windows.MediaPlayer32",
            "Microsoft.Windows.RemoteDesktop", "taskmgr.exe", "cmd.exe", "powershell.exe", "powershell_ise.exe", "regedit.exe", "charmap.exe", "magnify.exe",
            "narrator.exe", "osk.exe", "voiceaccess.exe", "livecaptions.exe", "wordpad.exe", "wfs.exe", "psr.exe", "cleanmgr.exe", "dfrgui.exe", "msconfig.exe",
            "msinfo32.exe", "resmon.exe", "mdsched.exe", "recoverydrive.exe", "odbcad32.exe", "iscsicpl.exe", "mstsc.exe", r"C:\Windows\system32\eventvwr.msc",
            r"C:\Windows\system32\services.msc", r"C:\Windows\system32\compmgmt.msc", r"C:\Windows\system32\taskschd.msc", r"C:\Windows\system32\perfmon.msc",
            r"C:\Windows\system32\wf.msc", r"C:\Windows\system32\comexp.msc", r"C:\Windows\system32\printmanagement.msc", r"C:\Windows\system32\secpol.msc"] {
            assert!(role(app).is_some(), "{app}");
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
            assert_eq!(roles.len(), ROLES.len(), "{id} has a picture nobody asks for");
            let mut theme = Theme::default();
            theme.icons.pack = Some(IconPack { builtin: Some(format!("builtin:iconpack/{id}")), ..Default::default() });
            assert!(matches!(resolve(&theme, ".", "firefox.exe"), Some(Asset::Builtin { name, .. }) if name.ends_with("browser.png")));
        }
    }
}
