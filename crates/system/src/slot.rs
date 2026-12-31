//! One setting somewhere in Windows, its value, and the machine that holds it.
//!
//! All decisions are made on these types, so they can be tested on any system
//! with [`crate::fake::Fake`] in place of Windows.
use crate::areas::ACCENT;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The address of one setting. Registry paths are below `HKEY_CURRENT_USER`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "camelCase")]
pub enum Slot {
    /// `name` is empty for a key's default value.
    Reg { key: String, name: String },
    /// Whether a registry key exists, so keys WinThemr adds can go again.
    Key { key: String },
    /// State Windows holds in memory, read and set through its API.
    Live { what: Live },
    /// A text file of another program.
    File { path: String },
    /// A shortcut file on the user's desktop.
    Shortcut { path: String },
    /// The look of a folder on the user's desktop.
    Folder { path: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Live {
    PointerSpeed,
    /// Two thresholds and the acceleration switch.
    PointerCurve,
    ScrollLines,
    DoubleClickMs,
    SwapButtons,
    /// Fades and slides inside windows.
    ContentAnimations,
    /// Windows growing and shrinking on minimise and maximise.
    MinimizeAnimation,
    TaskbarAutoHide,
    DesktopIconsHidden,
    DesktopIconSize,
    /// Where every icon is. Windows moves them when their size changes.
    DesktopIconLayout,
    /// Path of the picture.
    LockScreen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Data {
    /// Registry type number and the exact bytes, as hex.
    Reg(u32, String),
    Numbers(Vec<i64>),
    Text(String),
    /// A whole file, as hex.
    Bytes(String),
    /// The `desktop.ini` inside a folder, as hex, and whether the folder is
    /// read-only, which only tells Explorer to look at that file.
    Folder { ini: Option<String>, read_only: bool },
    Exists,
}

const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_BINARY: u32 = 3;
const REG_DWORD: u32 = 4;

impl Slot {
    pub fn reg(key: &str, name: &str) -> Self {
        Self::Reg { key: key.into(), name: name.into() }
    }
    pub fn live(what: Live) -> Self {
        Self::Live { what }
    }
}

impl Data {
    pub fn dword(v: u32) -> Self {
        Self::Reg(REG_DWORD, hex(&v.to_le_bytes()))
    }
    pub fn binary(bytes: &[u8]) -> Self {
        Self::Reg(REG_BINARY, hex(bytes))
    }
    pub fn string(s: &str) -> Self {
        Self::Reg(REG_SZ, hex(&wide(s)))
    }
    pub fn expand_string(s: &str) -> Self {
        Self::Reg(REG_EXPAND_SZ, hex(&wide(s)))
    }
    pub fn from_reg(kind: u32, bytes: &[u8]) -> Self {
        Self::Reg(kind, hex(bytes))
    }
    pub fn bytes(bytes: &[u8]) -> Self {
        Self::Bytes(hex(bytes))
    }
    pub fn folder(ini: Option<&[u8]>, read_only: bool) -> Self {
        Self::Folder { ini: ini.map(hex), read_only }
    }
    pub fn as_bytes(&self) -> Option<Vec<u8>> {
        match self {
            Self::Bytes(h) | Self::Folder { ini: Some(h), .. } => unhex(h),
            _ => None,
        }
    }
    pub fn number(v: i64) -> Self {
        Self::Numbers(vec![v])
    }
    pub fn reg_bytes(&self) -> Option<Vec<u8>> {
        match self {
            Self::Reg(_, h) => unhex(h),
            _ => None,
        }
    }
    pub fn as_dword(&self) -> Option<u32> {
        match self {
            Self::Reg(REG_DWORD, _) => Some(u32::from_le_bytes(self.reg_bytes()?.try_into().ok()?)),
            _ => None,
        }
    }
    pub fn as_string(&self) -> Option<String> {
        match self {
            Self::Reg(REG_SZ | REG_EXPAND_SZ, _) => {
                let units: Vec<u16> = self.reg_bytes()?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                Some(String::from_utf16_lossy(&units).trim_end_matches('\0').to_string())
            }
            _ => None,
        }
    }
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// `s` the way it appears inside stored registry strings and shortcuts.
pub fn as_hex(s: &str) -> [String; 2] {
    let bytes = wide(s);
    [hex(&bytes[..bytes.len() - 2]), hex(s.as_bytes())]
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes.iter().flat_map(|b| [b >> 4, b & 15]).map(|d| DIGITS[d as usize] as char).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// What to tell Windows after values changed, so it shows them right away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    Colors,
    Taskbar,
    Cursors,
    Icons,
}

pub trait Machine {
    /// `Ok(None)` means the setting does not exist.
    fn read(&self, slot: &Slot) -> anyhow::Result<Option<Data>>;
    /// `None` deletes it. A key is only ever deleted when it is empty.
    fn write(&mut self, slot: &Slot, value: Option<&Data>) -> anyhow::Result<()>;
    fn subkeys(&self, key: &str) -> Vec<String>;
    /// `settings.json` of every installed Windows Terminal.
    fn terminal_files(&self) -> Vec<String>;
    /// Shortcuts and folders on the user's own desktop.
    fn desktop(&self) -> Vec<Slot>;
    /// Shortcuts in the user's own part of the Start menu. Windows' search
    /// shows an app with the icon of its shortcut.
    fn start_menu(&self) -> Vec<Slot>;
    /// Shortcuts Windows keeps for programs pinned to the taskbar. No theme
    /// changes them, but Windows makes them by copying one that a theme may have.
    fn pins(&self) -> Vec<Slot>;
    /// Shortcuts on the desktop everybody shares, which only administrators
    /// may change. Only their content.
    fn shared_shortcuts(&self) -> Vec<Vec<u8>>;
    fn notify(&mut self, topic: Topic);
    /// Waits until Windows has reacted to what was written.
    fn settle(&mut self);
}

/// Writes values, tells Windows about them and waits for it to catch up.
/// Returns which ones were accepted, in the same order.
pub fn write_all(machine: &mut dyn Machine, values: &[(&Slot, Option<&Data>)]) -> Vec<bool> {
    // Explorer repaints the taskbar's background only when the message about
    // colours is the first to tell it of new ones, and only while the taskbar
    // is visible. So the taskbar comes out first, everything else that sends
    // messages follows, then the colours, and hiding is last.
    let hide = Slot::live(Live::TaskbarAutoHide);
    let step = |slot: &Slot, value: Option<&Data>| match (*slot == hide, value) {
        (true, Some(v)) if *v == Data::number(1) => 3,
        (true, _) => 0,
        (false, _) if topic(slot) == Some(Topic::Colors) => 2,
        (false, _) => 1,
    };
    let mut accepted = vec![false; values.len()];
    for now in 0..4 {
        if now == 2 {
            announce_accent(machine, values);
        }
        let mut topics = BTreeSet::new();
        let mut wrote = false;
        for (i, (slot, value)) in values.iter().enumerate().filter(|(_, (s, v))| step(s, *v) == now) {
            accepted[i] = machine.write(slot, *value).is_ok();
            if accepted[i] {
                wrote = true;
                topics.extend(topic(slot));
            }
        }
        topics.into_iter().for_each(|t| machine.notify(t));
        if wrote {
            machine.settle();
        }
    }
    accepted
}

/// Explorer misses about one new accent in ten on slower PCs. It then keeps the
/// old one on the taskbar until the accent changes again; the same message a
/// second time does not help. So it gets to see two changes, and if it misses
/// the last one, nobody can tell the difference.
fn announce_accent(machine: &mut dyn Machine, values: &[(&Slot, Option<&Data>)]) {
    let mut wrote = false;
    for (slot, value) in values {
        if let Some(close) = value.and_then(|v| nearly(slot, v)) {
            wrote |= machine.write(slot, Some(&close)).is_ok();
        }
    }
    if wrote {
        machine.notify(Topic::Colors);
        machine.settle();
    }
}

/// An accent one step of red away from `value`. `None` for other settings.
pub fn nearly(slot: &Slot, value: &Data) -> Option<Data> {
    let Slot::Reg { key, name } = slot else { return None };
    // Where the accent itself is among the shades of the palette.
    let at = match name.as_str() {
        "AccentPalette" if key == ACCENT => 12,
        "AccentColorMenu" if key == ACCENT => 0,
        _ => return None,
    };
    let Data::Reg(kind, _) = value else { return None };
    let mut bytes = value.reg_bytes()?;
    *bytes.get_mut(at)? ^= 1;
    Some(Data::from_reg(*kind, &bytes))
}

/// The key's ancestors that do not exist yet, outermost first, itself included.
pub fn missing_keys(machine: &dyn Machine, key: &str) -> Vec<Slot> {
    let mut missing = vec![];
    let mut path = key;
    loop {
        let slot = Slot::Key { key: path.into() };
        if !matches!(machine.read(&slot), Ok(None)) {
            break;
        }
        missing.insert(0, slot);
        match path.rfind('\\') {
            Some(i) => path = &path[..i],
            None => break,
        }
    }
    missing
}

/// Which announcement a changed setting needs.
fn topic(slot: &Slot) -> Option<Topic> {
    let Slot::Reg { key, .. } = slot else { return None };
    let key = key.to_ascii_lowercase();
    if key.starts_with("control panel\\cursors") || key.ends_with("\\accessibility") {
        Some(Topic::Cursors)
    } else if key.contains("\\explorer\\clsid\\") {
        Some(Topic::Icons)
    } else if key.ends_with("\\explorer\\advanced") || key.ends_with("\\search") {
        Some(Topic::Taskbar)
    } else if key.ends_with("\\explorer\\accent") || key.ends_with("\\personalize") || key.ends_with("\\dwm") {
        Some(Topic::Colors)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_keep_type_and_bytes() {
        assert_eq!(Data::dword(0x0102_0304), Data::Reg(4, "04030201".into()));
        assert_eq!(Data::dword(7).as_dword(), Some(7));
        assert_eq!(Data::expand_string("%A%\\é").as_string().unwrap(), "%A%\\é");
        assert_eq!(Data::Reg(3, "zz".into()).reg_bytes(), None);
        assert_eq!(Data::Reg(3, "é".into()).reg_bytes(), None);
    }

    #[test]
    fn nearly_the_same_accent() {
        let menu = Slot::reg(ACCENT, "AccentColorMenu");
        assert_eq!(nearly(&menu, &Data::dword(0xffd4_7800)), Some(Data::dword(0xffd4_7801)));
        assert_eq!(nearly(&Slot::reg(ACCENT, "AccentPalette"), &Data::binary(&[0; 4])), None);
        assert_eq!(nearly(&Slot::reg("Other", "AccentColorMenu"), &Data::dword(1)), None);
    }
}
