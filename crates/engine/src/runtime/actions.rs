//! What clicks and hotkeys do.
use crate::{apps::launch, render::{Command, Host}, sources::media, trust};
use windows::Win32::{System::Shutdown::LockWorkStation, UI::Input::KeyboardAndMouse::*};
use winthemr_theme::{safe, Action};

pub fn run(host: &mut Host, action: Action, trusted: bool) {
    match action {
        Action::None => {}
        Action::Open { target } => {
            let key = format!("open:{target}");
            // Scripts make up targets while they run, so this is checked here too.
            if !trusted && !safe::may_ask(&target) { crate::log!("this look may not open {}", safe::one_line(&target, 80)); }
            else if trust::may_open(trusted, &target) { launch::open(&target); } else {
                let theme = safe::one_line(&host.cx.theme.theme.meta.name, 60);
                let what = if target == launch::BROWSER { "your browser".into() } else { safe::one_line(&target, 300) };
                trust::ask(&host.cx.poster, None, key, format!("The theme \"{theme}\" wants to open:\n\n{what}\n\nAllow this? You will not be asked again."));
            }
        }
        Action::Media { command } => match command.as_str() {
            "playPause" => if !media::order(media::Order::PlayPause) { press(&[VK_MEDIA_PLAY_PAUSE]) },
            "next" => if !media::order(media::Order::Next) { press(&[VK_MEDIA_NEXT_TRACK]) },
            "previous" => if !media::order(media::Order::Previous) { press(&[VK_MEDIA_PREV_TRACK]) },
            "mute" => press(&[VK_VOLUME_MUTE]),
            "volumeUp" => press(&[VK_VOLUME_UP]),
            "volumeDown" => press(&[VK_VOLUME_DOWN]),
            other => crate::log!("unknown media command {other}"),
        },
        Action::System { command } => match command.as_str() {
            "startMenu" => if host.cx.theme.theme.start.mode == "replacement" { host.cx.send(Command::ToggleStart) } else { press(&[VK_LWIN]) },
            "showDesktop" => press(&[VK_LWIN, VK_D]),
            "search" => press(&[VK_LWIN, VK_S]),
            "taskView" => press(&[VK_LWIN, VK_TAB]),
            "settings" => launch::open("ms-settings:"),
            "lock" => unsafe { let _ = LockWorkStation(); },
            "studio" => host.cx.send(Command::OpenStudio),
            "nextLayout" | "nextWindow" | "previousWindow" | "swapWindow" | "makeMain" | "freeWindow" | "widerMain" | "narrowerMain" => host.cx.send(Command::Arrange(command)),
            other => crate::log!("unknown system command {other}"),
        },
        Action::ApplyTheme { id } => host.cx.send(Command::ApplyTheme(id)),
        Action::ToggleWidget { id } => host.cx.send(Command::ToggleWidget(id)),
    }
}

/// Continues with what the user just allowed.
pub fn allowed(answer: &trust::Answer) {
    if let (true, Some(target)) = (answer.allowed, answer.key.strip_prefix("open:")) { launch::open(target); }
}

/// Presses the keys together and lets go in reverse order.
fn press(keys: &[VIRTUAL_KEY]) {
    let key = |k: &VIRTUAL_KEY, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *k, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
    let all: Vec<INPUT> = keys.iter().map(|k| key(k, false)).chain(keys.iter().rev().map(|k| key(k, true))).collect();
    unsafe { SendInput(&all, size_of::<INPUT>() as i32); }
}
