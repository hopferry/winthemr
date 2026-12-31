//! The promises of this crate, checked against an in-memory Windows.
use crate::areas::*;
use crate::fake::Fake;
use crate::point::Store;
use crate::slot::{Data, Live, Machine, Slot};
use crate::shortcut::tests::link;
use crate::{apply_on, commit, undo};
use std::path::PathBuf;
use std::time::Duration;
use winthemr_theme::{CursorSet, IconPack, Icons, Mouse, Taskbar, TerminalScheme, Theme, WindowStyle};

struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("winthemr-system-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn store(&self) -> Store {
        Store::at(self.0.join("restore"), self.0.join("applied"))
    }
    fn apply(&self, pc: &mut Fake, theme: &Theme) -> Vec<String> {
        apply_on(pc, &self.store(), theme, &self.0).unwrap()
    }
    fn restore(&self, pc: &mut Fake) -> Vec<String> {
        let store = self.store();
        undo::undo(pc, &store, &store.original().unwrap())
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const SETTINGS: &str = "{\n    // mine\n    \"profiles\": { \"defaults\": {} }\n}";

fn pc() -> Fake {
    let mut pc = Fake::default();
    pc.put(Slot::reg(PERSONALIZE, "AppsUseLightTheme"), Data::dword(1));
    pc.put(Slot::reg(DESKTOP, "UserPreferencesMask"), Data::binary(&[0x9e, 0x1e, 7, 0x80, 0x12, 0, 0, 0]));
    pc.put(Slot::reg(DESKTOP, "WheelScrollLines"), Data::string("3"));
    pc.put(Slot::reg(MOUSE, "MouseSpeed"), Data::string("1"));
    pc.put(Slot::reg(CURSORS, "Arrow"), Data::expand_string(r"%SystemRoot%\cursors\aero_arrow.cur"));
    pc.put(Slot::reg(&event_key("SystemHand"), ""), Data::expand_string("hand.wav"));
    for what in [Live::PointerSpeed, Live::ScrollLines, Live::MinimizeAnimation, Live::TaskbarAutoHide] {
        pc.put(Slot::live(what), Data::number(1));
    }
    pc.put(Slot::live(Live::PointerCurve), Data::Numbers(vec![6, 10, 1]));
    pc.put(Slot::live(Live::ContentAnimations), Data::Numbers(vec![1; 6]));
    pc.put(Slot::File { path: "settings.json".into() }, Data::Text(SETTINGS.into()));
    pc.terminals = vec!["settings.json".into()];
    pc.put(Slot::live(Live::DesktopIconSize), Data::number(48));
    pc.put(Slot::live(Live::DesktopIconLayout), Data::Text("700,0 a b\n0,300 c".into()));
    pc
}

fn theme() -> Theme {
    Theme {
        windows: WindowStyle { accent: Some("$accent".into()), dark_apps: Some(true), dark_system: Some(true), animations: Some(false), ..Default::default() },
        taskbar: Taskbar { alignment: Some("left".into()), auto_hide: Some(false), ..Default::default() },
        mouse: Mouse { speed: Some(14), acceleration: Some(false), scroll_lines: Some(5), size: Some(64), ..Default::default() },
        terminal: Some(TerminalScheme { opacity: Some(80), ..Default::default() }),
        icons: Icons { desktop_size: Some(96), ..Default::default() },
        ..Default::default()
    }
}

fn accent(color: &str) -> Theme {
    Theme { windows: WindowStyle { accent: Some(color.into()), ..Default::default() }, ..Default::default() }
}

#[test]
fn restore_is_exact_and_can_run_twice() {
    let (dir, start) = (Folder::new(), pc());
    let mut pc = start.clone();
    assert_eq!(dir.apply(&mut pc, &theme()), Vec::<String>::new());
    assert_eq!(pc.get(&Slot::reg(MOUSE, "MouseSensitivity")).unwrap().as_string().unwrap(), "14");
    assert_eq!(pc.get(&Slot::live(Live::PointerSpeed)), Some(&Data::number(14)));
    assert_eq!(pc.get(&Slot::reg(DESKTOP, "UserPreferencesMask")).unwrap().reg_bytes().unwrap(), [0x90, 0x12, 7, 0x80, 0x10, 0, 0, 0]);
    assert_ne!(pc, start);
    for _ in 0..2 {
        assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
        assert_eq!(pc, start);
    }
    // And a second round trip still knows the way.
    dir.apply(&mut pc, &accent("#ff0000"));
    dir.apply(&mut pc, &theme());
    dir.restore(&mut pc);
    assert_eq!(pc, start);
}

/// Runs `work` on a PC that loses power after `writes` writes.
fn crash(pc: &mut Fake, writes: usize, work: impl FnOnce(&mut Fake)) -> bool {
    pc.writes_left = Some(writes);
    let crashed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(pc))).is_err();
    pc.writes_left = None;
    crashed
}

#[test]
fn a_crash_at_any_write_can_be_undone() {
    let start = pc();
    // Both ways: towards a big theme, and away from one.
    for (first, second, least) in [(accent("#00aa00"), theme(), 30), (theme(), accent("#00aa00"), 20)] {
        let mut crashes = 0;
        for writes in 0.. {
            let dir = Folder::new();
            let mut pc = start.clone();
            dir.apply(&mut pc, &first);
            let mut crashed = crash(&mut pc, writes, |pc| drop(dir.apply(pc, &second)));
            // Restoring is cut short as well.
            crashed |= crash(&mut pc, writes / 2, |pc| drop(dir.restore(pc)));
            assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
            assert_eq!(pc, start, "after {writes} writes");
            if !crashed {
                break;
            }
            crashes += 1;
        }
        assert!(crashes > least, "{crashes}");
    }
}

#[test]
fn the_users_newer_values_stay() {
    let dir = Folder::new();
    let mut pc = pc();
    dir.apply(&mut pc, &theme());
    let speed = Slot::live(Live::PointerSpeed);
    pc.put(speed.clone(), Data::number(7));
    pc.put(Slot::reg(ACCENT, "AccentColorMenu"), Data::dword(5));
    let palette = pc.get(&Slot::reg(ACCENT, "AccentPalette")).cloned();
    let notes = dir.restore(&mut pc);
    assert_eq!(pc.get(&speed), Some(&Data::number(7)));
    // A colour the user picked keeps all of its parts.
    assert_eq!(pc.get(&Slot::reg(ACCENT, "AccentPalette")).cloned(), palette);
    assert_eq!(pc.get(&Slot::reg(PERSONALIZE, "AppsUseLightTheme")), Some(&Data::dword(1)));
    assert!(notes.iter().any(|n| n.contains("the pointer speed")) && notes.len() == 2, "{notes:?}");
    assert!(dir.restore(&mut pc).is_empty());
}

#[test]
fn a_choice_made_between_two_themes_is_what_comes_back() {
    let dir = Folder::new();
    let mut pc = pc();
    dir.apply(&mut pc, &theme());
    pc.put(Slot::reg(PERSONALIZE, "SystemUsesLightTheme"), Data::dword(1));
    dir.apply(&mut pc, &theme());
    assert_eq!(pc.get(&Slot::reg(PERSONALIZE, "SystemUsesLightTheme")), Some(&Data::dword(0)));
    dir.restore(&mut pc);
    assert_eq!(pc.get(&Slot::reg(PERSONALIZE, "SystemUsesLightTheme")), Some(&Data::dword(1)));
}

#[test]
fn without_the_journal_the_original_is_enough() {
    for damage in [None, Some("{ half")] {
        let (dir, start) = (Folder::new(), pc());
        let mut pc = start.clone();
        dir.apply(&mut pc, &theme());
        let journal = dir.0.join("restore/journal.json");
        match damage {
            None => std::fs::remove_file(journal).unwrap(),
            Some(text) => std::fs::write(journal, text).unwrap(),
        }
        dir.restore(&mut pc);
        assert_eq!(pc, start);
    }
}

#[test]
fn an_edited_file_survives_a_second_theme() {
    let dir = Folder::new();
    let mut pc = pc();
    let file = Slot::File { path: "settings.json".into() };
    dir.apply(&mut pc, &theme());
    let Some(Data::Text(text)) = pc.get(&file).cloned() else { panic!() };
    pc.put(file.clone(), Data::Text(text.replace("// mine", "// still mine")));
    dir.apply(&mut pc, &theme());
    let mut other = theme();
    other.terminal.as_mut().unwrap().opacity = Some(50);
    dir.apply(&mut pc, &other);
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc.get(&file), Some(&Data::Text(SETTINGS.replace("// mine", "// still mine"))));
}

#[test]
fn icons_return_to_their_places() {
    let dir = Folder::new();
    let mut pc = pc();
    let (size, layout) = (Slot::live(Live::DesktopIconSize), Slot::live(Live::DesktopIconLayout));
    let places = |text: &str| Data::Text(text.into());
    pc.put(size.clone(), Data::number(48));
    pc.put(layout.clone(), places("0,0 a\n0,100 b"));
    let mut theme = Theme::default();
    theme.icons.desktop_size = Some(96);
    pc.side_effects = vec![(layout.clone(), places("0,0 a\n0,150 b"))];
    dir.apply(&mut pc, &theme);
    // The user drags one, then tries another size.
    pc.put(layout.clone(), places("0,0 a\n700,0 b\n9,9 c"));
    theme.icons.desktop_size = Some(128);
    pc.side_effects = vec![(layout.clone(), places("50,0 a\n750,0 b\n9,9 c"))];
    dir.apply(&mut pc, &theme);
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!((pc.get(&size), pc.get(&layout)), (Some(&Data::number(48)), Some(&places("0,0 a\n700,0 b\n9,9 c"))));
}

#[test]
fn a_deleted_lock_screen_picture_comes_back_from_the_copy() {
    let (dir, mut pc) = (Folder::new(), pc());
    let slot = Slot::live(Live::LockScreen);
    let old = dir.0.join("old.jpg");
    for name in ["old.jpg", "new.jpg"] {
        std::fs::write(dir.0.join(name), [&[0xff, 0xd8][..], name.as_bytes()].concat()).unwrap();
    }
    pc.put(slot.clone(), Data::Text(old.to_string_lossy().into_owned()));
    let mut theme = Theme::default();
    theme.lock_screen.image = Some("new.jpg".into());
    assert_eq!(dir.apply(&mut pc, &theme), Vec::<String>::new());
    std::fs::remove_file(&old).unwrap();
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    let Some(Data::Text(path)) = pc.get(&slot) else { panic!() };
    assert!(std::fs::read(path).unwrap().ends_with(b"old.jpg"), "{path}");
}

#[test]
fn an_older_point_brings_its_theme_back() {
    let (dir, start) = (Folder::new(), pc());
    let mut pc = start.clone();
    let store = dir.store();
    let take = |pc: &Fake, s| commit::take_point(pc, &store, Duration::from_secs(s)).unwrap();
    assert!(take(&pc, 1).is_original());
    dir.apply(&mut pc, &accent("#ff0000"));
    let red = pc.clone();
    let point = take(&pc, 2);
    assert_eq!(take(&pc, 3), point, "nothing changed, so no new point");
    dir.apply(&mut pc, &theme());
    undo::undo(&mut pc, &store, &point);
    assert_eq!(pc, red);
    dir.restore(&mut pc);
    assert_eq!(pc, start);
    // Also from the untouched state, and still undoable afterwards.
    undo::undo(&mut pc, &store, &point);
    assert_eq!(pc, red);
    dir.restore(&mut pc);
    assert_eq!(pc, start);
    let points = store.list();
    assert!(points.contains(&point) && points.last().unwrap().is_original());
}

#[test]
fn the_original_is_never_overwritten() {
    let dir = Folder::new();
    let mut pc = pc();
    dir.apply(&mut pc, &theme());
    let file = dir.0.join("restore/original.json");
    let first = std::fs::read(&file).unwrap();
    commit::take_point(&pc, &dir.store(), Duration::from_secs(9)).unwrap();
    dir.apply(&mut pc, &accent("#123456"));
    assert_eq!(std::fs::read(&file).unwrap(), first);
}

#[test]
fn what_windows_does_by_itself_is_undone_too() {
    let (dir, start) = (Folder::new(), pc());
    let mut pc = start.clone();
    // It rounds one value and derives another.
    pc.side_effects = vec![
        (Slot::reg(DWM, "ColorizationColor"), Data::dword(9)),
        (Slot::reg(DWM, "ColorizationBlurBalance"), Data::dword(1)),
    ];
    dir.apply(&mut pc, &theme());
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc, start);
}

#[test]
fn a_value_that_falls_back_is_written_again() {
    let (dir, mut pc) = (Folder::new(), pc());
    let mode = Slot::reg(PERSONALIZE, "AppsUseLightTheme");
    pc.side_effects = vec![(mode.clone(), Data::dword(1))];
    assert_eq!(dir.apply(&mut pc, &theme()), Vec::<String>::new());
    assert_eq!(pc.get(&mode), Some(&Data::dword(0)));
}

#[test]
fn refusals_become_warnings_and_the_rest_works() {
    let (dir, mut pc) = (Folder::new(), pc());
    pc.locked = vec![Slot::reg(ADVANCED, "TaskbarDa")];
    let start = pc.clone();
    let mut theme = theme();
    theme.taskbar.show_widgets_button = Some(false);
    theme.icons.hide_shortcut_arrow = Some(true);
    theme.mouse.cursors = Some(CursorSet { builtin: Some("nope".into()), files: [("Arrow".to_string(), "../x.cur".to_string())].into(), ..Default::default() });
    theme.sounds.events = [("..\\..\\Run".to_string(), "a.wav".to_string())].into();
    let warnings = dir.apply(&mut pc, &theme);
    assert_eq!(warnings.len(), 5, "{warnings:#?}");
    assert!(warnings.iter().any(|w| w.contains("the widgets button")));
    assert_eq!(pc.get(&Slot::reg(ADVANCED, "TaskbarAl")), Some(&Data::dword(0)));
    dir.restore(&mut pc);
    assert_eq!(pc, start);
}

#[test]
fn keys_with_other_content_are_not_removed() {
    let (dir, mut pc) = (Folder::new(), pc());
    dir.apply(&mut pc, &accent("#ff0000"));
    let theirs = Slot::reg(ACCENT, "SomethingElse");
    pc.put(theirs.clone(), Data::dword(1));
    dir.restore(&mut pc);
    assert!(pc.get(&theirs).is_some() && pc.get(&Slot::Key { key: ACCENT.into() }).is_some());
    assert!(pc.get(&Slot::reg(ACCENT, "AccentPalette")).is_none());
    assert_eq!(pc.read(&Slot::Key { key: DWM.into() }).unwrap(), None);
}

#[test]
fn built_in_content_is_usable() {
    let events = ["SystemHand", "SystemNotification", "SystemAsterisk", "SystemExclamation", ".Default"];
    for set in winthemr_theme::builtin::cursor_sets() {
        let (dir, mut pc) = (Folder::new(), pc());
        let start = pc.clone();
        let mut theme = Theme::default();
        theme.mouse.cursors = Some(CursorSet { builtin: Some(set.id.clone()), fill: Some("$accent".into()), ..Default::default() });
        assert_eq!(dir.apply(&mut pc, &theme), Vec::<String>::new(), "{}", set.id);
        let arrow = pc.get(&Slot::reg(CURSORS, "Arrow")).unwrap().as_string().unwrap();
        assert!(std::fs::metadata(&arrow).unwrap().len() > 1000, "{arrow}");
        dir.restore(&mut pc);
        assert_eq!(pc, start);
    }
    for pack in winthemr_theme::builtin::sounds() {
        let (dir, mut pc) = (Folder::new(), pc());
        for event in events {
            pc.put(Slot::reg(&event_key(event), ""), Data::expand_string("old.wav"));
        }
        let mut theme = Theme::default();
        theme.sounds.pack = Some(pack.id.clone());
        assert_eq!(dir.apply(&mut pc, &theme), Vec::<String>::new(), "{}", pack.id);
        let hand = pc.get(&Slot::reg(&event_key("SystemHand"), "")).unwrap().as_string().unwrap();
        assert!(if pack.silent { hand.is_empty() } else { std::fs::metadata(&hand).is_ok() }, "{}: {hand}", pack.id);
    }
}

#[test]
fn every_built_in_theme_applies_cleanly_and_can_be_undone() {
    for theme in winthemr_theme::builtin::themes() {
        let (dir, mut pc) = (Folder::new(), pc());
        for what in [Live::DoubleClickMs, Live::SwapButtons, Live::DesktopIconsHidden, Live::DesktopIconSize] {
            pc.put(Slot::live(what), Data::number(1));
        }
        pc.put(Slot::live(Live::LockScreen), Data::Text("old.jpg".into()));
        let start = pc.clone();
        assert_eq!(dir.apply(&mut pc, theme), Vec::<String>::new(), "{}", theme.meta.id);
        assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
        assert_eq!(pc, start, "{}", theme.meta.id);
    }
}

#[test]
fn files_of_older_themes_are_tidied_but_never_ones_in_use() {
    let (dir, mut pc) = (Folder::new(), pc());
    std::fs::write(dir.0.join("a.wav"), b"RIFF\0\0\0\0WAVEa").unwrap();
    std::fs::write(dir.0.join("b.wav"), b"RIFF\0\0\0\0WAVEb").unwrap();
    let made = || std::fs::read_dir(dir.0.join("applied")).unwrap().count();
    for (file, expected) in [("a.wav", 1), ("b.wav", 2), ("b.wav", 2), ("a.wav", 2)] {
        let mut theme = Theme::default();
        theme.sounds.events = [("SystemHand".to_string(), file.to_string())].into();
        assert_eq!(dir.apply(&mut pc, &theme), Vec::<String>::new());
        let current = pc.get(&Slot::reg(&event_key("SystemHand"), "")).unwrap().as_string().unwrap();
        assert!(std::fs::metadata(current).is_ok());
        assert_eq!(made(), expected);
    }
    // Restore points still need them. Without those, they go.
    dir.restore(&mut pc);
    dir.apply(&mut pc, &accent("#ff0000"));
    assert_eq!(made(), 2);
    std::fs::remove_dir_all(dir.0.join("restore/points")).unwrap();
    dir.restore(&mut pc);
    dir.apply(&mut pc, &accent("#00ff00"));
    assert_eq!(made(), 0);
}

fn cursors(id: &str) -> Theme {
    let mut theme = Theme::default();
    theme.mouse.cursors = Some(CursorSet { builtin: Some(id.into()), ..Default::default() });
    theme
}

#[test]
fn the_next_theme_leaves_nothing_of_the_last_one_behind() {
    let (dir, start) = (Folder::new(), pc());
    let mut pc = start.clone();
    let mut full = theme();
    full.mouse.cursors = cursors("blade").mouse.cursors;
    full.sounds.pack = Some("silent".into());
    assert_eq!(dir.apply(&mut pc, &full), Vec::<String>::new());
    assert_ne!(pc, start);

    // Only one thing differs from the user's own settings afterwards.
    let mut little = Theme::default();
    little.mouse.speed = Some(3);
    assert_eq!(dir.apply(&mut pc, &little), Vec::<String>::new());
    let mut expected = start.clone();
    expected.put(Slot::reg(MOUSE, "MouseSensitivity"), Data::string("3"));
    expected.put(Slot::live(Live::PointerSpeed), Data::number(3));
    assert_eq!(pc, expected);

    // And an empty theme is the same as none.
    assert_eq!(dir.apply(&mut pc, &Theme::default()), Vec::<String>::new());
    assert_eq!(pc, start);
    assert!(dir.store().journal().unwrap().entries.is_empty());
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc, start);
}

#[test]
fn a_theme_looks_the_same_whatever_came_before() {
    let start = pc();
    // Its options match what `theme` already set, or build on the same file.
    let mut next = Theme::default();
    next.mouse.acceleration = Some(false);
    next.terminal = Some(TerminalScheme { font: Some("Mono".into()), ..Default::default() });
    let (fresh, after) = (Folder::new(), Folder::new());
    let (mut direct, mut switched) = (start.clone(), start.clone());
    fresh.apply(&mut direct, &next);
    after.apply(&mut switched, &theme());
    after.apply(&mut switched, &next);
    assert_eq!(switched, direct);
    after.restore(&mut switched);
    assert_eq!(switched, start);
}

#[test]
fn switching_themes_never_writes_the_stock_value_first() {
    let dir = Folder::new();
    let mut pc = pc();
    dir.apply(&mut pc, &theme());
    let mode = Slot::reg(PERSONALIZE, "AppsUseLightTheme");
    // Any write to it would fail and give a warning.
    pc.locked = vec![mode.clone()];
    let mut next = accent("#ff0000");
    next.windows.dark_apps = Some(true);
    assert_eq!(dir.apply(&mut pc, &next), Vec::<String>::new());
    assert_eq!(pc.get(&mode), Some(&Data::dword(0)));
}

#[test]
fn switching_themes_keeps_what_the_user_changed() {
    let dir = Folder::new();
    let mut pc = pc();
    dir.apply(&mut pc, &theme());
    let speed = Slot::live(Live::PointerSpeed);
    pc.put(speed.clone(), Data::number(7));
    pc.put(Slot::reg(ACCENT, "AccentColorMenu"), Data::dword(5));
    let palette = pc.get(&Slot::reg(ACCENT, "AccentPalette")).cloned();
    dir.apply(&mut pc, &Theme::default());
    assert_eq!(pc.get(&speed), Some(&Data::number(7)));
    assert_eq!(pc.get(&Slot::reg(ACCENT, "AccentPalette")).cloned(), palette);
    assert_eq!(pc.get(&Slot::reg(PERSONALIZE, "AppsUseLightTheme")), Some(&Data::dword(1)));
}

#[test]
fn icons_go_back_with_their_size() {
    let dir = Folder::new();
    let mut pc = pc();
    let (size, layout) = (Slot::live(Live::DesktopIconSize), Slot::live(Live::DesktopIconLayout));
    pc.put(size, Data::number(48));
    pc.put(layout.clone(), Data::Text("0,0 a\n0,100 b".into()));
    let start = pc.clone();
    let mut theme = Theme::default();
    theme.icons.desktop_size = Some(96);
    pc.side_effects = vec![(layout, Data::Text("0,0 a\n0,150 b".into()))];
    dir.apply(&mut pc, &theme);
    assert_eq!(dir.apply(&mut pc, &Theme::default()), Vec::<String>::new());
    assert_eq!(pc, start);
}

#[test]
fn the_taskbar_is_visible_and_quiet_while_colours_change() {
    let hide = Slot::live(Live::TaskbarAutoHide);
    let mode = Slot::reg(PERSONALIZE, "AppsUseLightTheme");
    for (value, order) in [(0, ["hide", "mode"]), (1, ["mode", "hide"])] {
        let mut pc = pc();
        pc.log = Some(vec![]);
        let (new, dark) = (Data::number(value), Data::dword(0));
        crate::slot::write_all(&mut pc, &[(&mode, Some(&dark)), (&hide, Some(&new))]);
        let names: Vec<&str> = pc.log.unwrap().iter().map(|s| if *s == hide { "hide" } else { "mode" }).collect();
        assert_eq!(names, order);
    }
}

#[test]
fn a_new_accent_is_announced_twice_and_ends_exact() {
    let (dir, start) = (Folder::new(), pc());
    let mut pc = start.clone();
    let menu = Slot::reg(ACCENT, "AccentColorMenu");
    pc.log = Some(vec![]);
    dir.apply(&mut pc, &accent("#112233"));
    assert_eq!(pc.log.take().unwrap().iter().filter(|s| **s == menu).count(), 2);
    assert_eq!(pc.get(&menu), Some(&Data::dword(0xff33_2211)));
    // Power lost between the two: still WinThemr's, not a choice of the user.
    pc.put(menu, Data::dword(0xff33_2210));
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc, start);
}

fn shortcut(name: &str) -> Slot {
    Slot::Shortcut { path: format!(r"C:\Users\me\Desktop\{name}") }
}

fn folder(name: &str) -> Slot {
    Slot::Folder { path: format!(r"C:\Users\me\Desktop\{name}") }
}

fn in_start(name: &str) -> Slot {
    Slot::Shortcut { path: format!(r"C:\Users\me\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\{name}") }
}

/// A theme with an icon pack, and a desktop and Start menu to use it on.
fn icon_pack(dir: &Folder, pc: &mut Fake) -> Theme {
    let picture = tiny_skia::Pixmap::new(64, 64).unwrap().encode_png().unwrap();
    std::fs::write(dir.0.join("a.png"), &picture).unwrap();
    let files = ["browser", "folder", "trash", "music"].map(|role| (role.to_string(), "a.png".to_string())).into();
    pc.put(shortcut("Web.lnk"), Data::bytes(&link(r"C:\firefox.exe", "", "")));
    pc.put(shortcut("Songs.lnk"), Data::bytes(&link(r"C:\spotify.exe", "", "")));
    pc.put(shortcut("My tool.lnk"), Data::bytes(&link(r"C:\tool.exe", "", "")));
    pc.put(in_start(r"Tools\Firefox.lnk"), Data::bytes(&link(r"C:\firefox.exe", "", "")));
    pc.put(folder("Stuff"), Data::folder(None, false));
    pc.put(folder("Special"), Data::folder(Some(b"mine"), true));
    Theme { icons: Icons { pack: Some(IconPack { files, ..Default::default() }), ..Default::default() }, ..Default::default() }
}

#[test]
fn an_icon_pack_covers_the_desktop_and_goes_again() {
    let (dir, mut pc) = (Folder::new(), pc());
    let theme = icon_pack(&dir, &mut pc);
    pc.shared = vec![link(r"C:\chrome.exe", "", "")];
    let start = pc.clone();
    let warnings = dir.apply(&mut pc, &theme);
    assert!(warnings.len() == 1 && warnings[0].contains("administrator"), "{warnings:?}");
    for slot in [shortcut("Web.lnk"), shortcut("Songs.lnk"), in_start(r"Tools\Firefox.lnk")] {
        assert_ne!(pc.get(&slot), start.get(&slot), "{slot:?}");
    }
    assert_eq!(pc.get(&shortcut("My tool.lnk")), start.get(&shortcut("My tool.lnk")));
    assert_eq!(pc.get(&folder("Special")), start.get(&folder("Special")));
    let ini: Vec<u16> = pc.get(&folder("Stuff")).unwrap().as_bytes().unwrap().chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let icon = String::from_utf16(&ini).unwrap().split_once("IconResource=").unwrap().1.trim_end_matches(",0\r\n").to_string();
    assert!(std::path::Path::new(&icon).exists(), "{icon} is there and was not tidied away");
    assert_eq!(pc.get(&recycle_bin("")), pc.get(&recycle_bin("empty")));

    // Twice changes nothing more, and a theme without a pack puts all back.
    let once = pc.clone();
    dir.apply(&mut pc, &theme);
    assert_eq!(pc, once);
    dir.apply(&mut pc, &Theme::default());
    assert_eq!(pc, start);
    dir.apply(&mut pc, &theme);
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc, start);
}

#[test]
fn the_desktop_and_the_start_menu_are_separate_choices() {
    let (dir, mut pc) = (Folder::new(), pc());
    let mut theme = icon_pack(&dir, &mut pc);
    let start = pc.clone();
    let (web, firefox) = (shortcut("Web.lnk"), in_start(r"Tools\Firefox.lnk"));
    for (desktop, dock) in [(true, false), (false, true), (false, false)] {
        let pack = theme.icons.pack.as_mut().unwrap();
        (pack.desktop, pack.dock) = (desktop, dock);
        dir.apply(&mut pc, &theme);
        assert_eq!((pc.get(&web) != start.get(&web), pc.get(&firefox) != start.get(&firefox)), (desktop, dock));
    }
    assert_eq!(pc, start);
}

fn pin(name: &str) -> Slot {
    Slot::Shortcut { path: format!(r"C:\Users\me\AppData\Roaming\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\{name}") }
}

#[test]
fn copies_of_a_shortcut_do_not_keep_our_icon() {
    let (dir, mut pc) = (Folder::new(), pc());
    let theme = icon_pack(&dir, &mut pc);
    let start = pc.clone();
    let (web, firefox) = (shortcut("Web.lnk"), in_start(r"Tools\Firefox.lnk"));
    let clean = start.get(&web).cloned().unwrap();
    // On the desktop by hand, on the taskbar by Windows.
    let copy = |pc: &mut Fake| { let themed = pc.get(&firefox).unwrap().clone(); pc.put(shortcut("Copy.lnk"), themed.clone()); pc.put(pin("Firefox.lnk"), themed); };
    dir.apply(&mut pc, &theme);
    copy(&mut pc);
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    for slot in [shortcut("Copy.lnk"), pin("Firefox.lnk"), web.clone(), firefox.clone()] { assert_eq!(pc.get(&slot), Some(&clean), "{slot:?}"); }

    // Another look: the copy on the desktop joins in, and still knows its own icon.
    let mut pc = start.clone();
    dir.apply(&mut pc, &theme);
    copy(&mut pc);
    dir.apply(&mut pc, &theme);
    assert_eq!((pc.get(&shortcut("Copy.lnk")) != Some(&clean), pc.get(&pin("Firefox.lnk"))), (true, Some(&clean)));
    dir.restore(&mut pc);
    assert_eq!(pc.get(&shortcut("Copy.lnk")), Some(&clean));

    // Nobody knows any more what it was copied from: it gets the app's own picture.
    let mut pc = start.clone();
    dir.apply(&mut pc, &theme);
    let themed = pc.get(&firefox).unwrap().clone();
    dir.restore(&mut pc);
    pc.put(shortcut("Late.lnk"), themed);
    dir.restore(&mut pc);
    let late = pc.get(&shortcut("Late.lnk")).unwrap().as_bytes().unwrap();
    assert!(crate::shortcut::icon(&late).is_none() && crate::shortcut::is_whole(&late));
}

#[test]
fn a_shortcut_damaged_while_writing_comes_back() {
    let web = shortcut("Web.lnk");
    for damage in [vec![], vec![0; 500], vec![0x4c, 0, 0, 0, 1]] {
        let (dir, mut pc) = (Folder::new(), pc());
        let theme = icon_pack(&dir, &mut pc);
        let start = pc.clone();
        dir.apply(&mut pc, &theme);
        let themed = pc.clone();
        pc.put(web.clone(), Data::bytes(&damage));
        assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
        assert_eq!(pc, start);
        // Applying again, as after a sign-in, heals it as well.
        dir.apply(&mut pc, &theme);
        pc.put(web.clone(), Data::bytes(&damage));
        dir.apply(&mut pc, &theme);
        assert_eq!(pc, themed);
        dir.restore(&mut pc);
        assert_eq!(pc, start);
    }
}

#[test]
fn without_notes_the_start_menu_still_gets_its_icons_back() {
    let (dir, mut pc) = (Folder::new(), pc());
    let theme = icon_pack(&dir, &mut pc);
    let firefox = in_start(r"Tools\Firefox.lnk");
    dir.apply(&mut pc, &theme);
    // A point from a version that did not know the Start menu, and no journal.
    let file = dir.0.join("restore").join("original.json");
    let mut point = dir.store().original().unwrap();
    point.values.retain(|v| v.slot != firefox);
    std::fs::write(&file, serde_json::to_vec(&point).unwrap()).unwrap();
    std::fs::write(dir.0.join("restore").join("journal.json"), "{").unwrap();
    let ours = |pc: &Fake| crate::shortcut::icon(&pc.get(&firefox).unwrap().as_bytes().unwrap()).is_some_and(|i| i.contains("applied"));
    assert!(ours(&pc));
    dir.restore(&mut pc);
    assert!(!ours(&pc));
}

#[test]
fn shortcuts_can_be_renamed_deleted_and_changed_meanwhile() {
    let (dir, mut pc) = (Folder::new(), pc());
    let theme = icon_pack(&dir, &mut pc);
    let start = pc.clone();
    dir.apply(&mut pc, &theme);
    let web = pc.values.remove(&shortcut("Web.lnk")).unwrap();
    pc.put(shortcut("Internet.lnk"), web);
    pc.values.remove(&shortcut("Songs.lnk"));
    let stuff = pc.values.remove(&folder("Stuff")).unwrap();
    pc.put(folder("Better name"), stuff);
    pc.put(shortcut("New.lnk"), Data::bytes(&link(r"C:\new.exe", "", "")));
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc.get(&shortcut("Internet.lnk")), start.get(&shortcut("Web.lnk")));
    assert_eq!((pc.get(&shortcut("Web.lnk")), pc.get(&shortcut("Songs.lnk"))), (None, None));
    assert!(pc.get(&shortcut("New.lnk")).is_some());
    assert_eq!((pc.get(&folder("Better name")), pc.get(&folder("Stuff"))), (start.get(&folder("Stuff")), None));

    // The user picks another icon: theirs. Windows notes something: ours goes.
    let (dir, mut pc) = (Folder::new(), start.clone());
    let theme = icon_pack(&dir, &mut pc);
    dir.apply(&mut pc, &theme);
    let own = Data::bytes(&crate::shortcut::with_icon(&link(r"C:\spotify.exe", "", ""), r"C:\mine.ico").unwrap());
    pc.put(shortcut("Songs.lnk"), own.clone());
    let mut touched = pc.get(&shortcut("Web.lnk")).unwrap().as_bytes().unwrap();
    touched[28] = 42;
    pc.put(shortcut("Web.lnk"), Data::bytes(&touched));
    assert_eq!(dir.restore(&mut pc), Vec::<String>::new());
    assert_eq!(pc.get(&shortcut("Songs.lnk")), Some(&own));
    let mut expected = start.get(&shortcut("Web.lnk")).unwrap().as_bytes().unwrap();
    expected[28] = 42;
    assert_eq!(pc.get(&shortcut("Web.lnk")).unwrap().as_bytes().unwrap(), expected);
}
