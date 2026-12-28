//! Desktop and system icons, one by one or from an icon pack.
use super::Context;
use crate::areas::{icon_key, recycle_bin, ADVANCED, FOLDER_ICON, SYSTEM_ICONS};
use crate::commit::Plan;
use crate::data::{fingerprint, write_atomic};
use crate::slot::{Data, Live, Slot};
use crate::{ico, shortcut};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use winthemr_theme::{iconpack, resolve_asset, IconPack};

/// The role in an icon pack for each system icon. The network has none.
const PACK_ROLES: [(&str, &str); 4] = [("thisPc", "files"), ("user", "folder"), ("recycleEmpty", "trash"), ("recycleFull", "trashFull")];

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
    if let Some(pack) = icons.pack.as_ref().filter(|p| p.desktop) {
        Pack { cx, pack, made: HashMap::new() }.plan(plan);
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
    fn plan(&mut self, plan: &mut Plan) {
        for (name, role) in PACK_ROLES {
            if self.cx.theme.icons.system.contains_key(name) {
                continue;
            }
            if let Some(icon) = self.icon(plan, &[role]) {
                system_icon(self.cx, plan, name, &icon);
            }
        }
        if let Some(icon) = self.icon(plan, &["folder"]) {
            plan.reg(FOLDER_ICON, "", Data::expand_string(&format!("{},0", icon.display())));
        }

        let mut synced = false;
        for path in self.cx.machine.shortcuts() {
            let slot = Slot::Shortcut { path };
            let Slot::Shortcut { path } = &slot else { continue };
            let Some(file) = self.cx.read(&slot).and_then(|d| d.as_bytes()) else { continue };
            let names = shortcut::starts(path, &file);
            let Some(icon) = self.icon(plan, &borrowed(&names)) else { continue };
            if let Some(changed) = shortcut::with_icon(path, &file, &icon.to_string_lossy()) {
                synced |= path.to_lowercase().contains("\\onedrive");
                plan.set(slot, Data::bytes(&changed));
            }
        }
        if synced {
            plan.warn("OneDrive syncs your desktop, so your other PCs may show these shortcuts without an icon while this theme is on.");
        }
        let shared = self.cx.machine.shared_shortcuts();
        if shared.iter().any(|(path, file)| iconpack::find(self.pack, &borrowed(&shortcut::starts(path, file))).is_some()) {
            plan.warn("Some desktop shortcuts belong to everybody on this PC. Changing them takes an administrator, so they keep their icons.");
        }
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
