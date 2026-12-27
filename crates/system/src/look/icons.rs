//! Desktop and system icons.
use super::Context;
use crate::areas::{icon_key, recycle_bin, ADVANCED, SYSTEM_ICONS};
use crate::commit::Plan;
use crate::slot::{Data, Live, Slot};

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
        let Some((_, class, value)) = SYSTEM_ICONS.iter().find(|(n, ..)| n == name) else {
            plan.warn(format!("There is no system icon called \"{name}\"."));
            continue;
        };
        match cx.keep_asset(asset, &["ico"]) {
            Ok(path) => {
                let icon = Data::expand_string(&format!("{},0", path.display()));
                let slot = Slot::reg(&icon_key(class), value);
                let read = |s: &Slot| cx.machine.read(s).ok().flatten();
                if *value == "full" || *value == "empty" {
                    let shown = read(&recycle_bin(""));
                    if shown.is_some() && shown == read(&slot) || shown.is_none() && *value == "empty" {
                        plan.set(recycle_bin(""), icon.clone());
                    }
                }
                plan.set(slot, icon);
            }
            Err(e) => plan.warn(format!("The icon \"{asset}\" could not be used: {e}.")),
        }
    }
}
