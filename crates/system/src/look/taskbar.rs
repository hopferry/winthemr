//! The taskbar options Windows itself offers.
use super::Context;
use crate::areas::{ADVANCED, SEARCH};
use crate::commit::Plan;
use crate::slot::{Data, Live, Slot};

const SEARCH_BOX: u32 = 2;

pub fn plan(cx: &Context, plan: &mut Plan) {
    let bar = &cx.theme.taskbar;
    match bar.alignment.as_deref() {
        Some("left") => plan.reg(ADVANCED, "TaskbarAl", Data::dword(0)),
        Some("center") => plan.reg(ADVANCED, "TaskbarAl", Data::dword(1)),
        Some(other) => plan.warn(format!("The taskbar cannot be aligned \"{other}\", only left or center.")),
        None => {}
    }
    if let Some(on) = bar.auto_hide {
        plan.set(Slot::live(Live::TaskbarAutoHide), Data::number(on.into()));
    }
    match bar.show_search {
        Some(false) => plan.reg(SEARCH, "SearchboxTaskbarMode", Data::dword(0)),
        // Icon only, box and icon with label all count as shown; keep that choice.
        Some(true) if cx.dword(SEARCH, "SearchboxTaskbarMode") == Some(0) => {
            plan.reg(SEARCH, "SearchboxTaskbarMode", Data::dword(SEARCH_BOX));
        }
        _ => {}
    }
    if let Some(on) = bar.show_widgets_button {
        plan.reg(ADVANCED, "TaskbarDa", Data::dword(on.into()));
    }
    if let Some(on) = bar.show_task_view {
        plan.reg(ADVANCED, "ShowTaskViewButton", Data::dword(on.into()));
    }
}
