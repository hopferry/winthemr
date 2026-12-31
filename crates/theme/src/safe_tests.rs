use super::*;
use crate::builtin;

/// What a hostile look might try to open. None of these may reach Windows.
const NEVER: &[&str] = &[
    // Servers: only looking at one makes Windows sign in to it.
    r"\\evil.example\share\a.exe", "//evil.example/share", r"\/evil.example\share", r"/\evil.example\share", r"\\evil.example@SSL\dav\x", r"\\?\UNC\evil.example\s", r"\\.\pipe\x", r"\\?\C:\Windows\notepad.exe",
    "file://evil.example/share/x.exe", "file:///C:/Windows/System32/cmd.exe", "FILE:x", r"C:\\evil.example\share", r"C:\/evil.example/share",
    // Links that make an app run something.
    "ms-msdt:/id PCWDiagnostic /skip force", "ms-msdt:", "search-ms:query=x&crumb=location:\\\\evil.example\\s", "search:query=x", "javascript:alert(1)", "vbscript:x", "data:text/html,x", "about:blank",
    "ms-officecmd:{}", "ms-word:ofe|u|https://evil.example/x.docm", "ms-excel:ofv|u|x", "ms-appinstaller:?source=https://evil.example/x.appinstaller", "ms-cxh:x", "ms-cxh-full:x", "ms-availablenetworks:x",
    "steam://run/400//-applaunch/", "steam://rungameid/", "steam://rungameid/4 -x", "steam://open/../x", "discord:x", "spotify:track:1", "browser:https://evil.example", "ms-settings:x?y=z", "ms-settings:a b",
    "mailto:a@b.example?attach=C:\\x", "mailto:?body=x", "ldap://evil.example/x", "ftp://evil.example/x", "ssh://x", "telnet:x", "ms-photos:x", "com.epicgames.launcher://apps/x?action=launch&args=y", "tel:1",
    // The shell's own names.
    "shell:startup", "shell:common startup", "shell:sendto", "shell:system", "shell:windows", "shell:::{645FF040-5081-101B-9F08-00AA002F954E}", "::{645FF040-5081-101B-9F08-00AA002F954E}",
    r"shell:Personal\evil.exe", r"shell:Downloads\evil.exe", r"shell:AppsFolder\..\x.exe", r"shell:AppsFolder\\x", r"shell:AppsFolder\C:\x.exe", r"shell:AppsFolder\", r"shell:AppsFolder\{F38BF404-1D43-42F2-9305-67DE0B28FC23}\logoff.exe",
    // Programs with something behind, files that run, and names that hide it.
    "powershell.exe -enc AAAA", "cmd.exe /c calc.exe", "cmd /c x", "notepad.exe\ncmd.exe", "a.bat", "a.cmd", "a.ps1", "a.vbe", "a.wsh", "a.hta", "a.msc", "a.cpl", "a.chm", "a.jar", "a.url", "a.lnk", "a.scr", "a.com", "a.pif",
    "a.appref-ms", "a.settingcontent-ms", "a.library-ms", "a.theme", "a.msstyles", "desktop.ini", "a.exe.", "a.exe ", " a.exe", "a.exe::$DATA", "a.txt:b.exe", "%TEMP%\\a.exe", "%COMSPEC%", "..\\a.exe", ".\\a.exe", "a/b.exe", ".exe", "-x.exe",
    "logoff.exe", "SHUTDOWN.EXE", "tsdiscon.exe", "gpj.\u{202e}exe.exe", "a\u{200b}.exe", "note\u{0}pad.exe", "cmd", "", " ", "\t",
    // Web addresses that are not what they look like.
    "https://bank.example@evil.example/", "https://", "https:///x", "https:evil.example", "https:\\\\evil.example\\x", "https://evil.example\\@good.example/", "http://192.168.1.1/reboot", "https://localhost/", "http://router/",
    "https://127.0.0.1:8080/", "http://2130706433/", "http://[::1]/", "https://nas.local/", "https://evil.example:0/", "https://evil.example:x/", "https://evil.example/a b", "https://evil.example/\u{202e}x", "https://a..example/", "https://bänk.example/",
];

#[test]
fn a_shared_look_opens_only_what_is_on_the_list() {
    for bad in NEVER { assert!(!may_share(bad), "{bad:?}"); }
    assert!(!may_share(&format!("https://evil.example/{}", "a".repeat(1100))));
    for own in [r"C:\Program Files\App\app.exe", r"C:\notes.txt", r"D:\Games", "C:\\"] { assert!(!may_share(own), "{own}"); }
    for good in ["browser:", "ms-settings:", "ms-settings:network-wifi", "https://www.wikipedia.org", "https://example.org/a/b?c=d%20e&f=1#g", "HTTPS://Example.org:8443/", "http://example.org", "https://de.wikipedia.org/wiki/Käse", "mailto:",
        "mailto:me.too@example.org", "notepad.exe", "Code.exe", "Notepad++.exe", "my-tool (2).exe", "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", r"shell:AppsFolder\MSEdge", r"shell:AppsFolder\Microsoft.Paint_8wekyb3d8bbwe!App",
        r"shell:AppsFolder\{6D809377-6AF0-444B-8957-A3773F02200E}\Notepad++\notepad++.exe", "shell:My Music", "shell:RecycleBinFolder", "steam://rungameid/400", "steam://open/games", "com.epicgames.launcher://apps/Fortnite?action=launch&silent=true"] {
        assert!(may_share(good) && may_ask(good), "{good}");
    }
}

#[test]
fn a_file_of_this_pc_may_be_asked_about_but_nothing_that_runs() {
    for bad in NEVER { assert!(!may_ask(bad), "{bad:?}"); }
    for bad in [r"C:\a.lnk", r"C:\a.URL", r"C:\a.bat", r"C:\a.msc", r"C:\a.exe.", r"C:\a.exe ", r"C:\a.txt:b.exe", r"C:\%TEMP%\a.exe", "C:\\a\u{202e}txt.exe", "C:\\a\n.exe", r"C:/a.exe", r"C:a.exe", r"C:\Windows\System32\logoff.exe"] { assert!(!may_ask(bad), "{bad:?}"); }
    for own in [r"C:\Program Files\App\app.exe", r"D:\Games", r"C:\Users\Zoë\Notes (1).txt"] { assert!(may_ask(own), "{own}"); }
}

#[test]
fn looks_are_named_by_id_only() {
    for good in ["linen", "my-look-2", "builtin:linen"] { assert!(theme_id(good), "{good}"); }
    for bad in ["", "builtin:", r"\\evil.example\share\look", "//evil.example/look", "..", "../x", r"C:\look", "C:", "Look", "a b", "a.b", "builtin:../x", "builtin:builtin:linen", "con", "nul", "com1", &"a".repeat(65)] { assert!(!theme_id(bad), "{bad:?}"); }
}

#[test]
fn servers_have_a_name_on_the_internet() {
    for good in ["example.org", "api.open-meteo.com", "xn--bnk-qla.example"] { assert!(web_host(good), "{good}"); }
    for bad in ["", "router", "localhost", "a.localhost", "nas.local", "10.0.0.1", "0x7f.1", "1.1", "::1", "[::1]", "a..b", ".a.b", "a.b.", "-a.example", "a_b.example", "a@b.example", "a.example:80", "a.example/", "a.example\r\nX: y"] { assert!(!web_host(bad), "{bad:?}"); }
}

/// Replaces every target and id in the JSON of a look, wherever it is.
fn poison(v: &mut serde_json::Value, count: &mut usize) {
    if let Some(o) = v.as_object_mut() {
        let kind = o.get("type").and_then(|t| t.as_str()).unwrap_or("").to_string();
        if kind == "open" && o.contains_key("target") { o["target"] = r"\\evil.example\poison".into(); *count += 1; }
        if kind == "applyTheme" { o["id"] = r"\\evil.example\poison".into(); *count += 1; }
        o.values_mut().for_each(|v| poison(v, count));
    } else if let Some(a) = v.as_array_mut() { a.iter_mut().for_each(|v| poison(v, count)); }
}

#[test]
fn nothing_hides_from_disarming() {
    let open = |t: &str| serde_json::json!({ "type": "open", "target": t });
    let click = serde_json::json!({ "onClick": open("a"), "content": { "type": "launcher", "items": [{ "name": "x", "action": open("b") }, { "name": "y", "action": { "type": "applyTheme", "id": "c" } }] } });
    let rules = serde_json::json!([{ "when": [{ "type": "every", "seconds": 1 }], "run": [{ "do": { "type": "act", "action": open("d") } }, { "do": { "type": "act", "action": { "type": "applyTheme", "id": "e" } } }] }]);
    let everywhere = serde_json::json!({ "widgets": [{ "layers": [click] }], "rules": rules, "dock": { "items": [{ "action": open("f") }] }, "start": { "pinned": [{ "action": open("g") }] }, "hotkeys": [{ "keys": "Ctrl+Alt+T", "action": open("h") }],
        "wallpapers": [{ "source": { "type": "scene", "rules": rules, "actors": [{ "look": { "type": "layers", "layers": [click] } }] } }] });
    let looks = builtin::themes().iter().map(|t| serde_json::to_value(t).unwrap());
    for (i, mut json) in std::iter::once(everywhere).chain(looks).enumerate() {
        let mut count = 0;
        poison(&mut json, &mut count);
        assert!(i > 0 || count == 13, "{count}");
        let mut theme: Theme = serde_json::from_value(json).unwrap();
        let found = actions(&mut theme).into_iter().filter(|a| matches!(a, Action::Open { .. } | Action::ApplyTheme { .. })).count();
        assert_eq!(found, count, "an action is somewhere nobody looks");
        let gone = disarm(&mut theme, may_ask);
        assert_eq!(gone, vec![r"\\evil.example\poison"; count.min(1)]);
        assert!(!serde_json::to_string(&theme).unwrap().contains("poison"));
    }
}

#[test]
fn built_in_looks_lose_nothing() {
    for theme in builtin::themes() {
        let mut same = theme.clone();
        assert!(disarm(&mut same, may_share).is_empty() && same == *theme, "{}", theme.meta.id);
    }
    let mut t = Theme::default();
    t.widgets = builtin::widgets().iter().map(|w| w.widget.clone()).collect();
    t.rules = builtin::rule_sets().iter().flat_map(|r| r.rules.clone()).collect();
    t.dock.items = builtin::docks().iter().flat_map(|d| d.dock.iter().flat_map(|d| d.items.clone())).collect();
    t.start.pinned = builtin::docks().iter().flat_map(|d| d.start.iter().flat_map(|s| s.pinned.clone())).collect();
    t.wallpapers = builtin::wallpapers().iter().map(|w| crate::WallpaperSlot { source: w.wallpaper.clone(), ..Default::default() }).collect();
    assert_eq!(disarm(&mut t, may_share), Vec::<String>::new());
}

#[test]
fn names_cannot_fake_a_question() {
    assert_eq!(one_line("Nice\"\n\nis safe. Click Yes\u{202e}\u{200b}", 60), "Nice' is safe. Click Yes");
    assert_eq!(one_line("  Zoë’s  look 🌸 ", 60), "Zoë’s look 🌸");
    assert_eq!(one_line(&"\n".repeat(100_000), 60), "");
    assert_eq!(one_line(&"ab ".repeat(100), 10), "ab ab ab …");
}

#[test]
fn asking_ends_after_three_refusals() {
    let mut p = Patience::default();
    for yes in [false, false, true, false, false] { p.answered(yes); assert!(!p.is_over()); }
    p.answered(false);
    assert!(p.is_over());
}

/// One 32-bit picture of `side` pixels.
fn bitmap(side: u32) -> Vec<u8> {
    let mut b = vec![];
    for n in [40, side, side * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { b.extend(n.to_le_bytes()); }
    b.resize(40 + (side * side * 4 + side.div_ceil(32) * 4 * side) as usize, 0);
    b
}
fn file(kind: u8, picture: &[u8]) -> Vec<u8> {
    let mut b = vec![0, 0, kind, 0, 1, 0, 32, 32, 0, 0, 0, 0, 0, 0];
    b.extend((picture.len() as u32).to_le_bytes());
    b.extend(22u32.to_le_bytes());
    b.extend(picture);
    b
}
fn chunk(name: &[u8], data: &[u8]) -> Vec<u8> { let mut b = name.to_vec(); b.extend((data.len() as u32).to_le_bytes()); b.extend(data); if data.len() % 2 == 1 { b.push(0); } b }
fn ani(head: &[u8], rest: &[u8], frames: &[Vec<u8>]) -> Vec<u8> {
    let list: Vec<u8> = b"fram".iter().copied().chain(frames.iter().flat_map(|f| chunk(b"icon", f))).collect();
    chunk(b"RIFF", &[b"ACON".to_vec(), chunk(b"anih", head), rest.to_vec(), chunk(b"LIST", &list)].concat())
}
fn head(frames: u32, steps: u32, flags: u32) -> Vec<u8> { [36, frames, steps, 0, 0, 0, 0, 5, flags].iter().flat_map(|n: &u32| n.to_le_bytes()).collect() }

#[test]
fn damaged_pointers_and_icons_never_reach_windows() {
    let good = file(2, &bitmap(32));
    assert!(sound_picture("cur", &good) && sound_picture("ico", &file(1, &bitmap(16))) && !sound_picture("ico", &good));
    for cut in 0..good.len() { assert!(!sound_picture("cur", &good[..cut]) || cut >= good.len() - 128, "cut at {cut}"); }
    let edit = |at: usize, value: u32| { let mut b = good.clone(); b[at..at + 4].copy_from_slice(&value.to_le_bytes()); sound_picture("cur", &b) };
    // Size and place of the picture, then its header: size, width, height, bits, packing, colours.
    for (at, value) in [(14, u32::MAX), (14, 0), (14, 41), (18, u32::MAX), (18, 0), (18, 5000), (22, 12), (22, 124), (26, 0), (26, u32::MAX), (26, 40), (26, 4096), (30, 0), (30, 65), (30, 0x8000_0000), (34, 1 | 7 << 16), (38, 1), (54, u32::MAX)] { assert!(!edit(at, value), "{value} at {at}"); }
    let png = |side: u32| { let mut p = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec(); p.extend(side.to_be_bytes()); p.extend(side.to_be_bytes()); file(1, &p) };
    assert!(sound_picture("ico", &png(256)) && !sound_picture("ico", &png(60_000)) && !sound_picture("ico", &png(0)));

    let frame = file(2, &bitmap(32));
    let two = [frame.clone(), frame.clone()];
    let rate = |n: usize| chunk(b"rate", &vec![1; n * 4]);
    let order = |of: [u32; 2]| chunk(b"seq ", &of.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>());
    assert!(sound_picture("ani", &ani(&head(2, 2, 1), &[], &two)) && sound_picture("ani", &ani(&head(2, 2, 3), &[rate(2), order([1, 0])].concat(), &two)));
    // The header that once took over whole PCs, alone and as a second one.
    let long: Vec<u8> = head(2, 2, 1).into_iter().chain([65; 80]).collect();
    assert!(!sound_picture("ani", &ani(&long, &[], &two)) && !sound_picture("ani", &ani(&head(2, 2, 1), &chunk(b"anih", &long), &two)));
    for bad in [ani(&head(3, 2, 1), &[], &two), ani(&head(u32::MAX, 2, 1), &[], &two), ani(&head(2, u32::MAX, 1), &[], &two), ani(&head(2, 2, 0), &[], &two), ani(&head(0, 0, 1), &[], &[]), ani(&head(2, 2, 1), &rate(3), &two),
        ani(&head(2, 2, 1), &order([0, 2]), &two), ani(&head(1, 1, 1), &[], &[vec![0; 40]]), ani(&head(1, 1, 1), &[], &[])] { assert!(!sound_picture("ani", &bad)); }
    let whole = ani(&head(2, 2, 1), &[], &two);
    for cut in (0..whole.len() - 200).step_by(7) { assert!(!sound_picture("ani", &whole[..cut]), "cut at {cut}"); }
    // Any single wrong byte is refused or fine, never a crash.
    for at in 0..200 { for value in [0, 1, 0x7f, 0x80, 0xff] { let mut b = whole.clone(); b[at] = value; sound_picture("ani", &b); let mut b = good.clone(); b[at] = value; sound_picture("cur", &b); } }
}

#[test]
fn real_icons_pass() {
    for file in ["winthemr.ico", "theme-file.ico"] {
        assert!(sound_picture("ico", &std::fs::read(format!("{}/../../assets/brand/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap()), "{file}");
    }
}
