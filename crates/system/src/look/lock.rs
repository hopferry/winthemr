//! The lock screen picture.
use super::Context;
use crate::areas::CONTENT_DELIVERY;
use crate::commit::Plan;
use crate::slot::{Data, Live, Slot};

pub fn plan(cx: &Context, plan: &mut Plan) {
    let Some(image) = &cx.theme.lock_screen.image else { return };
    match cx.keep_asset(image, &["jpg", "jpeg", "png", "bmp"]) {
        Ok(path) => {
            plan.set(Slot::live(Live::LockScreen), Data::Text(path.to_string_lossy().into_owned()));
            // Windows Spotlight would replace the picture with one of its own.
            if cx.dword(CONTENT_DELIVERY, "RotatingLockScreenEnabled") == Some(1) {
                plan.reg(CONTENT_DELIVERY, "RotatingLockScreenEnabled", Data::dword(0));
            }
        }
        Err(e) => plan.warn(format!("The lock screen picture could not be used: {e}.")),
    }
}
