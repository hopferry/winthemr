//! Pointer speed, buttons, wheel, size and pointer pictures.
use super::Context;
use crate::areas::{ACCESSIBILITY, CURSORS, DESKTOP, MOUSE, POINTERS};
use crate::commit::Plan;
use crate::cursors;
use crate::slot::{Data, Live, Slot};

/// The pointer size Windows calls 1; each step adds 16 pixels, up to size 15.
const SMALLEST: u32 = 32;

pub fn plan(cx: &Context, plan: &mut Plan) {
    let mouse = &cx.theme.mouse;
    let mut pair = |key: &str, name: &str, live: Live, value: u32| {
        plan.reg(key, name, Data::string(&value.to_string()));
        plan.set(Slot::live(live), Data::number(value.into()));
    };
    if let Some(speed) = mouse.speed {
        pair(MOUSE, "MouseSensitivity", Live::PointerSpeed, speed.clamp(1, 20));
    }
    if let Some(lines) = mouse.scroll_lines {
        pair(DESKTOP, "WheelScrollLines", Live::ScrollLines, lines.clamp(1, 100));
    }
    if let Some(ms) = mouse.double_click_ms {
        pair(MOUSE, "DoubleClickSpeed", Live::DoubleClickMs, ms.clamp(200, 900));
    }
    if let Some(swap) = mouse.swap_buttons {
        pair(MOUSE, "SwapMouseButtons", Live::SwapButtons, swap.into());
    }
    if let Some(on) = mouse.acceleration {
        // Someone who tuned the thresholds keeps them when it is already on.
        let is_on = cx.text(MOUSE, "MouseSpeed").is_some_and(|s| s != "0");
        if on != is_on {
            let (first, second, switch) = if on { (6, 10, 1) } else { (0, 0, 0) };
            for (name, value) in [("MouseThreshold1", first), ("MouseThreshold2", second), ("MouseSpeed", switch)] {
                plan.reg(MOUSE, name, Data::string(&value.to_string()));
            }
            plan.set(Slot::live(Live::PointerCurve), Data::Numbers(vec![first, second, switch]));
        }
    }
    if let Some(size) = mouse.size {
        let step = (size.clamp(SMALLEST, 256) - SMALLEST + 8) / 16;
        plan.reg(CURSORS, "CursorBaseSize", Data::dword(SMALLEST + step * 16));
        plan.reg(ACCESSIBILITY, "CursorSize", Data::dword(step + 1));
    }
    if let Some(set) = &mouse.cursors {
        let files = cursors::install(cx, set, &mut plan.warnings);
        if files.is_empty() {
            return;
        }
        // Roles without a file go back to the Windows default instead of
        // keeping one from another set.
        for (pointer, default) in POINTERS {
            let path = match files.get(pointer) {
                Some(path) => path.to_string_lossy().into_owned(),
                None if default.is_empty() => String::new(),
                None => format!(r"%SystemRoot%\cursors\{default}"),
            };
            plan.reg(CURSORS, pointer, Data::expand_string(&path));
        }
        plan.reg(CURSORS, "", Data::string("WinThemr"));
        // 1 = a scheme of this user, 2 = one that came with Windows.
        plan.reg(CURSORS, "Scheme Source", Data::dword(1));
    }
}
