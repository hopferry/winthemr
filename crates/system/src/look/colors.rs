//! Accent colour, dark mode, transparency and animations.
use super::{accent, Context};
use crate::areas::{ACCENT, ADVANCED, DESKTOP, DWM, METRICS, PERSONALIZE};
use crate::commit::Plan;
use crate::slot::{Data, Live, Slot};
use winthemr_theme::try_resolve_color;

pub fn plan(cx: &Context, plan: &mut Plan) {
    let style = &cx.theme.windows;
    if let Some(color) = &style.accent {
        match try_resolve_color(cx.theme, color) {
            Ok(c) => accent::plan(cx.read(&Slot::reg(ACCENT, "AccentPalette")), [c.r, c.g, c.b], plan),
            Err(_) => plan.warn(format!("The accent colour \"{color}\" is not a colour, so it was skipped.")),
        }
    }
    let mut switch = |key: &str, name: &str, on: Option<bool>| {
        if let Some(on) = on {
            plan.reg(key, name, Data::dword(on.into()));
        }
    };
    switch(PERSONALIZE, "AppsUseLightTheme", style.dark_apps.map(|dark| !dark));
    switch(PERSONALIZE, "SystemUsesLightTheme", style.dark_system.map(|dark| !dark));
    switch(PERSONALIZE, "EnableTransparency", style.transparency);
    switch(PERSONALIZE, "ColorPrevalence", style.accent_on_taskbar);
    switch(DWM, "ColorPrevalence", style.accent_on_title_bars);

    let light = match style.dark_system {
        Some(dark) => !dark,
        None => cx.dword(PERSONALIZE, "SystemUsesLightTheme") != Some(0),
    };
    if style.accent_on_taskbar == Some(true) && light {
        plan.warn("Windows only shows the accent colour on the taskbar in dark mode.");
    }
    if let Some(on) = style.animations {
        animations(cx, on, plan);
    }
}

fn animations(cx: &Context, on: bool, plan: &mut Plan) {
    // Bits of UserPreferencesMask, in the order of `Live::ContentAnimations`:
    // content, menus, drop-down lists, list scrolling, selection fade, tooltips.
    const BITS: [(usize, u8); 6] = [(4, 0x02), (0, 0x02), (0, 0x04), (0, 0x08), (1, 0x04), (1, 0x08)];
    let mask = cx.read(&Slot::reg(DESKTOP, "UserPreferencesMask")).and_then(|d| d.reg_bytes());
    if let Some(mut mask) = mask.filter(|m| m.len() >= 5) {
        for (byte, bit) in BITS {
            if on { mask[byte] |= bit } else { mask[byte] &= !bit }
        }
        plan.reg(DESKTOP, "UserPreferencesMask", Data::binary(&mask));
    }
    plan.reg(METRICS, "MinAnimate", Data::string(if on { "1" } else { "0" }));
    plan.reg(ADVANCED, "TaskbarAnimations", Data::dword(on.into()));
    plan.set(Slot::live(Live::ContentAnimations), Data::Numbers(vec![on.into(); BITS.len()]));
    plan.set(Slot::live(Live::MinimizeAnimation), Data::number(on.into()));
}
