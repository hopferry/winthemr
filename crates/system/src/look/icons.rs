//! Desktop and system icons, one by one or from an icon pack.
use super::Context;
use crate::areas::{icon_key, recycle_bin, ADVANCED, SYSTEM_ICONS};
use crate::commit::Plan;
use crate::data::{fingerprint, write_atomic};
use crate::slot::{Data, Live, Slot};
use crate::{ico, shortcut};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use winthemr_theme::{iconpack, resolve_asset, IconPack};

/// The role in an icon pack for each system icon.
const PACK_ROLES: [(&str, &str); 5] = [("thisPc", "computer"), ("network", "network"), ("user", "folder"), ("recycleEmpty", "trash"), ("recycleFull", "trashFull")];

pub fn plan(cx: &Context, plan: &mut Plan) {
    let icons = &cx.theme.icons;
    if let Some(show) = icons.show_desktop_icons {
        plan.reg(ADVANCED, "HideIcons", Data::dword((!show).into()));
        plan.set(Slot::live(Live::DesktopIconsHidden), Data::number((!show).into()));
    }
    if let Some(size) = icons.desktop_size {
        plan.set(Slot::live(Live::DesktopIconSize), Data::number(size.clamp(16, 256).into()));
    }
    if icons.hide_shortcut_arrow == Some(true) {
        plan.warn("Windows only lets administrators hide the arrow on shortcuts, so WinThemr leaves it alone.");
    }
    for (name, asset) in &icons.system {
        match cx.keep_asset(asset, &["ico"]) {
            Ok(path) => system_icon(cx, plan, name, &path),
            Err(e) => plan.warn(format!("The icon \"{asset}\" could not be used: {e}.")),
        }
    }
    if let Some(pack) = &icons.pack {
        let mut pack = Pack { cx, pack, made: HashMap::new() };
        if pack.pack.desktop { pack.desktop(plan); }
        if pack.pack.dock { pack.start_menu(plan); }
    }
}

fn system_icon(cx: &Context, plan: &mut Plan, name: &str, icon: &Path) {
    let Some((_, class, value)) = SYSTEM_ICONS.iter().find(|(n, ..)| *n == name) else {
        plan.warn(format!("There is no system icon called \"{name}\"."));
        return;
    };
    let icon = Data::expand_string(&format!("{},0", icon.display()));
    let slot = Slot::reg(&icon_key(class), value);
    if *value == "full" || *value == "empty" {
        let shown = cx.read(&recycle_bin(""));
        if shown.is_some() && shown == cx.read(&slot) || shown.is_none() && *value == "empty" {
            plan.set(recycle_bin(""), icon.clone());
        }
    }
    plan.set(slot, icon);
}

struct Pack<'a> {
    cx: &'a Context<'a>,
    pack: &'a IconPack,
    /// The `.ico` for each picture used so far; `None` for a broken one.
    made: HashMap<String, Option<PathBuf>>,
}

impl Pack<'_> {
    fn start_menu(&mut self, plan: &mut Plan) {
        for slot in self.cx.machine.start_menu() {
            if let Some(changed) = self.cx.read(&slot).and_then(|now| self.shortcut(plan, &now)) { plan.set(slot, changed); }
        }
    }

    fn desktop(&mut self, plan: &mut Plan) {
        for (name, role) in PACK_ROLES {
            if self.cx.theme.icons.system.contains_key(name) {
                continue;
            }
            if let Some(icon) = self.icon(plan, &[role]) {
                system_icon(self.cx, plan, name, &icon);
            }
        }

        let mut synced = false;
        for slot in self.cx.machine.desktop() {
            let Some(now) = self.cx.read(&slot) else { continue };
            let (path, changed) = match &slot {
                Slot::Shortcut { path } => (path, self.shortcut(plan, &now)),
                Slot::Folder { path } => (path, self.folder(plan, &now)),
                _ => continue,
            };
            if let Some(changed) = changed {
                synced |= path.to_lowercase().contains("\\onedrive");
                plan.set(slot, changed);
            }
        }
        if synced {
            plan.warn("OneDrive syncs your desktop, so your other PCs may show the wrong icons there while this theme is on.");
        }
        let shared = self.cx.machine.shared_shortcuts();
        if shared.iter().any(|file| iconpack::find(self.pack, &borrowed(&shortcut::starts(file))).is_some()) {
            plan.warn("Some desktop shortcuts belong to everybody on this PC. Changing them takes an administrator, so they keep their icons.");
        }
    }

    fn shortcut(&mut self, plan: &mut Plan, now: &Data) -> Option<Data> {
        let file = now.as_bytes()?;
        let icon = self.icon(plan, &borrowed(&shortcut::starts(&file)))?;
        shortcut::with_icon(&file, &icon.to_string_lossy()).map(|f| Data::bytes(&f))
    }

    /// Folders that already have a look of their own keep it.
    fn folder(&mut self, plan: &mut Plan, now: &Data) -> Option<Data> {
        let Data::Folder { ini: None, .. } = now else { return None };
        let icon = self.icon(plan, &["folder"])?;
        let text = format!("[.ShellClassInfo]\r\nIconResource={},0\r\n", icon.display());
        // With this mark in front Windows reads it as UTF-16, whatever the PC's
        // own code page.
        let ini: Vec<u8> = [0xfeff].into_iter().chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        Some(Data::folder(Some(&ini), true))
    }

    fn icon(&mut self, plan: &mut Plan, names: &[&str]) -> Option<PathBuf> {
        let picture = iconpack::find(self.pack, names)?;
        if let Some(known) = self.made.get(&picture) {
            return known.clone();
        }
        let icon = match self.make(&picture) {
            Ok(path) => Some(path),
            Err(e) => {
                plan.warn(format!("The icon \"{picture}\" could not be used: {e}."));
                None
            }
        };
        self.made.insert(picture, icon.clone());
        icon
    }

    /// Named after the picture, so it is only made once.
    fn make(&self, picture: &str) -> anyhow::Result<PathBuf> {
        let png = resolve_asset(self.cx.root, picture)?.bytes()?;
        let path = self.cx.made.join(format!("{:016x}.ico", fingerprint(&png)));
        if !path.exists() {
            write_atomic(&path, &ico::from_png(&png)?)?;
        }
        Ok(path)
    }
}

fn borrowed(names: &[String]) -> Vec<&str> {
    names.iter().map(String::as_str).collect()
}
