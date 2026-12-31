//! Every setting WinThemr reads or changes, and what people call it.
use crate::slot::{Live, Machine, Slot};

pub const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
pub const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
pub const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
pub const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
pub const DWM: &str = r"Software\Microsoft\Windows\DWM";
pub const DESKTOP: &str = r"Control Panel\Desktop";
pub const METRICS: &str = r"Control Panel\Desktop\WindowMetrics";
pub const MOUSE: &str = r"Control Panel\Mouse";
pub const CURSORS: &str = r"Control Panel\Cursors";
pub const ACCESSIBILITY: &str = r"Software\Microsoft\Accessibility";
pub const SOUND_SCHEMES: &str = r"AppEvents\Schemes";
pub const SOUND_EVENTS: &str = r"AppEvents\Schemes\Apps\.Default";
pub const CONTENT_DELIVERY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const CLSID: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID";

/// Registry names of the mouse pointers, in the order Windows lists them, and
/// the files of the Windows default scheme (empty: built into Windows).
pub const POINTERS: [(&str, &str); 17] = [
    ("Arrow", "aero_arrow.cur"),
    ("Help", "aero_helpsel.cur"),
    ("AppStarting", "aero_working.ani"),
    ("Wait", "aero_busy.ani"),
    ("Crosshair", ""),
    ("IBeam", ""),
    ("NWPen", "aero_pen.cur"),
    ("No", "aero_unavail.cur"),
    ("SizeNS", "aero_ns.cur"),
    ("SizeWE", "aero_ew.cur"),
    ("SizeNWSE", "aero_nwse.cur"),
    ("SizeNESW", "aero_nesw.cur"),
    ("SizeAll", "aero_move.cur"),
    ("UpArrow", "aero_up.cur"),
    ("Hand", "aero_link.cur"),
    ("Pin", "aero_pin.cur"),
    ("Person", "aero_person.cur"),
];

const RECYCLE_BIN: &str = "{645FF040-5081-101B-9F08-00AA002F954E}";

/// Theme name, class id and registry value of the system icons.
pub const SYSTEM_ICONS: [(&str, &str, &str); 5] = [
    ("thisPc", "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", ""),
    ("user", "{59031a47-3f72-44a7-89c5-5595fe6b30ee}", ""),
    ("network", "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", ""),
    ("recycleEmpty", RECYCLE_BIN, "empty"),
    ("recycleFull", RECYCLE_BIN, "full"),
];

pub fn icon_key(class: &str) -> String {
    format!(r"{CLSID}\{class}\DefaultIcon")
}

/// `empty`, `full`, or nothing for the icon the bin shows right now, which
/// Explorer copies from one of the other two.
pub fn recycle_bin(state: &str) -> Slot {
    Slot::reg(&icon_key(RECYCLE_BIN), state)
}

pub fn event_key(event: &str) -> String {
    format!(r"{SOUND_EVENTS}\{event}\.Current")
}

/// Everything to read for a restore point.
pub fn all(machine: &dyn Machine) -> Vec<Slot> {
    let mut slots = vec![];
    let mut add = |key: &str, names: &[&str]| slots.extend(names.iter().map(|n| Slot::reg(key, n)));
    add(ADVANCED, &["TaskbarAl", "TaskbarDa", "ShowTaskViewButton", "TaskbarAnimations", "HideIcons"]);
    add(SEARCH, &["SearchboxTaskbarMode"]);
    add(PERSONALIZE, &["AppsUseLightTheme", "SystemUsesLightTheme", "EnableTransparency", "ColorPrevalence"]);
    add(ACCENT, &["AccentPalette", "StartColorMenu", "AccentColorMenu"]);
    add(DWM, &[
        "AccentColor", "ColorizationColor", "ColorizationAfterglow", "ColorizationColorBalance",
        "ColorizationAfterglowBalance", "ColorizationBlurBalance", "ColorPrevalence",
    ]);
    add(DESKTOP, &["AutoColorization", "UserPreferencesMask", "WheelScrollLines"]);
    add(METRICS, &["MinAnimate"]);
    add(MOUSE, &["MouseSensitivity", "MouseSpeed", "MouseThreshold1", "MouseThreshold2", "DoubleClickSpeed", "SwapMouseButtons"]);
    add(CURSORS, &["", "Scheme Source", "CursorBaseSize"]);
    add(CURSORS, &POINTERS.map(|(name, _)| name));
    add(ACCESSIBILITY, &["CursorSize"]);
    add(SOUND_SCHEMES, &[""]);
    add(CONTENT_DELIVERY, &["RotatingLockScreenEnabled", "RotatingLockScreenOverlayEnabled"]);
    for (_, class, name) in SYSTEM_ICONS {
        add(&icon_key(class), &[name]);
    }
    add(&icon_key(RECYCLE_BIN), &[""]);
    for event in machine.subkeys(SOUND_EVENTS) {
        add(&event_key(&event), &[""]);
    }
    slots.extend(
        [
            Live::PointerSpeed, Live::PointerCurve, Live::ScrollLines, Live::DoubleClickMs, Live::SwapButtons,
            Live::ContentAnimations, Live::MinimizeAnimation, Live::TaskbarAutoHide, Live::DesktopIconsHidden,
            Live::DesktopIconSize, Live::DesktopIconLayout, Live::LockScreen,
        ]
        .map(Slot::live),
    );
    slots.extend(machine.desktop());
    slots.extend(machine.start_menu());
    slots.extend(machine.terminal_files().into_iter().map(|path| Slot::File { path }));
    slots
}

fn is_in_start(path: &str) -> bool { path.to_lowercase().contains("\\start menu\\") }

/// Names a setting in a sentence: "Windows did not let WinThemr change ...".
pub fn label(slot: &Slot) -> &'static str {
    match slot {
        Slot::Key { key } => label_reg(key, ""),
        Slot::Reg { key, name } => label_reg(key, name),
        Slot::File { .. } => "the Windows Terminal colours",
        Slot::Shortcut { path } if is_in_start(path) => "an icon in your Start menu",
        Slot::Shortcut { path } if path.contains(r"\User Pinned\") => "an icon on your taskbar",
        Slot::Shortcut { .. } | Slot::Folder { .. } => "an icon on your desktop",
        Slot::Live { what } => match what {
            Live::PointerSpeed => "the pointer speed",
            Live::PointerCurve => "pointer acceleration",
            Live::ScrollLines => "the scroll distance",
            Live::DoubleClickMs => "the double-click time",
            Live::SwapButtons => "the main mouse button",
            Live::ContentAnimations | Live::MinimizeAnimation => "the animations",
            Live::TaskbarAutoHide => "taskbar auto-hide",
            Live::DesktopIconsHidden => "whether desktop icons show",
            Live::DesktopIconSize | Live::DesktopIconLayout => "the desktop icon size",
            Live::LockScreen => "the lock screen picture",
        },
    }
}

fn label_reg(key: &str, name: &str) -> &'static str {
    match (key, name) {
        (ADVANCED, "TaskbarAl") => "the taskbar alignment",
        (ADVANCED, "TaskbarDa") => "the widgets button",
        (ADVANCED, "ShowTaskViewButton") => "the task view button",
        (ADVANCED, "HideIcons") => "whether desktop icons show",
        (SEARCH, _) => "the taskbar search box",
        (PERSONALIZE, "AppsUseLightTheme") => "dark or light apps",
        (PERSONALIZE, "SystemUsesLightTheme") => "dark or light Windows",
        (PERSONALIZE, "EnableTransparency") => "transparency",
        (PERSONALIZE, "ColorPrevalence") => "the accent colour on the taskbar",
        (DWM, "ColorPrevalence") => "the accent colour on title bars",
        (ACCENT | DWM, _) | (DESKTOP, "AutoColorization") => "the accent colour",
        (DESKTOP, "WheelScrollLines") => "the scroll distance",
        (ADVANCED | DESKTOP | METRICS, _) => "the animations",
        (MOUSE, "MouseSensitivity") => "the pointer speed",
        (MOUSE, "DoubleClickSpeed") => "the double-click time",
        (MOUSE, "SwapMouseButtons") => "the main mouse button",
        (MOUSE, _) => "pointer acceleration",
        (CURSORS, "CursorBaseSize") | (ACCESSIBILITY, _) => "the pointer size",
        (CONTENT_DELIVERY, _) => "the lock screen picture",
        _ if key.starts_with(CURSORS) => "the mouse pointers",
        _ if key.starts_with("AppEvents") => "the sounds",
        _ if key.starts_with(CLSID) => "the system icons",
        _ => "a setting",
    }
}

/// Settings that only make sense together. Whether the user changed the leader
/// by hand decides for the whole group, because Windows itself adjusts the
/// others now and then.
pub fn leader(slot: &Slot) -> Slot {
    match label(slot) {
        "the accent colour" => Slot::reg(ACCENT, "AccentColorMenu"),
        "the desktop icon size" => Slot::live(Live::DesktopIconSize),
        "the lock screen picture" => Slot::live(Live::LockScreen),
        _ if *slot == recycle_bin("") => recycle_bin("empty"),
        _ => slot.clone(),
    }
}
