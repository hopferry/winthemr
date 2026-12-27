//! State that Windows keeps in memory, through its documented calls.
//!
//! Nothing here writes the registry: those values are saved and restored on
//! their own, so that both halves stay exact.
use super::explorer;
use crate::slot::{Data, Live};
use anyhow::{bail, Context};
use std::ffi::c_void;
use std::time::Duration;
use windows::core::w;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetDoubleClickTime, SetDoubleClickTime, SwapMouseButton};
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::*;

type Action = SYSTEM_PARAMETERS_INFO_ACTION;

/// Read and write actions, in the order `look::colors` lists the same switches.
const CONTENT_ANIMATIONS: [(Action, Action); 6] = [
    (SPI_GETCLIENTAREAANIMATION, SPI_SETCLIENTAREAANIMATION),
    (SPI_GETMENUANIMATION, SPI_SETMENUANIMATION),
    (SPI_GETCOMBOBOXANIMATION, SPI_SETCOMBOBOXANIMATION),
    (SPI_GETLISTBOXSMOOTHSCROLLING, SPI_SETLISTBOXSMOOTHSCROLLING),
    (SPI_GETSELECTIONFADE, SPI_SETSELECTIONFADE),
    (SPI_GETTOOLTIPANIMATION, SPI_SETTOOLTIPANIMATION),
];

pub fn read(what: Live) -> anyhow::Result<Option<Data>> {
    Ok(Some(match what {
        Live::PointerSpeed => Data::number(get_number(SPI_GETMOUSESPEED)?),
        Live::PointerCurve => {
            let mut curve = [0i32; 3];
            get(SPI_GETMOUSE, 0, curve.as_mut_ptr().cast())?;
            Data::Numbers(curve.map(i64::from).to_vec())
        }
        Live::ScrollLines => Data::number(get_number(SPI_GETWHEELSCROLLLINES)?),
        // SAFETY: no arguments.
        Live::DoubleClickMs => Data::number(unsafe { GetDoubleClickTime() }.into()),
        // SAFETY: plain call.
        Live::SwapButtons => Data::number((unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0).into()),
        Live::ContentAnimations => {
            let states: anyhow::Result<Vec<i64>> = CONTENT_ANIMATIONS.iter().map(|(get, _)| get_number(*get)).collect();
            Data::Numbers(states?)
        }
        Live::MinimizeAnimation => {
            let mut info = animation_info(0);
            get(SPI_GETANIMATION, info.cbSize, (&raw mut info).cast())?;
            Data::number((info.iMinAnimate != 0).into())
        }
        Live::TaskbarAutoHide => Data::number((taskbar_state() & ABS_AUTOHIDE != 0).into()),
        Live::DesktopIconsHidden => Data::number(explorer::icons_hidden()?.into()),
        Live::DesktopIconSize => Data::number(explorer::icon_size()?.into()),
        Live::DesktopIconLayout => Data::Text(explorer::layout()?),
        Live::LockScreen => return Ok(super::lock_screen::picture()?.map(Data::Text)),
    }))
}

pub fn write(what: Live, value: &Data) -> anyhow::Result<()> {
    match (what, value) {
        (Live::LockScreen, Data::Text(path)) => return super::lock_screen::set_picture(path),
        (Live::DesktopIconLayout, Data::Text(layout)) => return explorer::set_layout(layout),
        _ => {}
    }
    let Data::Numbers(numbers) = value else { bail!("damaged saved value") };
    let first = *numbers.first().context("damaged saved value")?;
    let on = first != 0;
    match what {
        Live::PointerSpeed => set(SPI_SETMOUSESPEED, 0, first as usize as *mut c_void),
        Live::PointerCurve => {
            let mut curve: [i32; 3] = numbers.iter().map(|n| *n as i32).collect::<Vec<_>>().try_into().ok().context("damaged saved value")?;
            set(SPI_SETMOUSE, 0, curve.as_mut_ptr().cast())
        }
        Live::ScrollLines => set(SPI_SETWHEELSCROLLLINES, first as u32, std::ptr::null_mut()),
        // SAFETY: plain call.
        Live::DoubleClickMs => Ok(unsafe { SetDoubleClickTime(first as u32) }?),
        Live::SwapButtons => {
            // The result is the previous state, not success.
            // SAFETY: plain call.
            let _ = unsafe { SwapMouseButton(on) };
            Ok(())
        }
        Live::ContentAnimations => {
            for ((_, action), state) in CONTENT_ANIMATIONS.iter().zip(numbers) {
                set(*action, 0, usize::from(*state != 0) as *mut c_void)?;
            }
            Ok(())
        }
        Live::MinimizeAnimation => {
            let mut info = animation_info(on.into());
            set(SPI_SETANIMATION, info.cbSize, (&raw mut info).cast())
        }
        Live::TaskbarAutoHide => {
            let rest = taskbar_state() & !ABS_AUTOHIDE;
            let mut data = appbar();
            data.lParam = LPARAM((rest | if on { ABS_AUTOHIDE } else { 0 }) as isize);
            // SAFETY: the structure is filled in and lives through the call.
            unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
            if !on {
                wait_for_taskbar();
            }
            Ok(())
        }
        Live::DesktopIconsHidden => explorer::set_icons_hidden(on),
        Live::DesktopIconSize => explorer::set_icon_size(first as i32),
        Live::LockScreen | Live::DesktopIconLayout => bail!("damaged saved value"),
    }
}

fn animation_info(on: i32) -> ANIMATIONINFO {
    ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: on }
}

fn appbar() -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() }
}

fn taskbar_state() -> u32 {
    // SAFETY: the structure lives through the call.
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut appbar()) as u32 }
}

/// Waits until the taskbar has slid in and stays, which `slot::write_all`
/// relies on. It may still be on its way out when this is called.
fn wait_for_taskbar() {
    let mut steady = 0;
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(50));
        steady = if taskbar_is_out() { steady + 1 } else { 0 };
        if steady == 10 {
            return;
        }
    }
}

fn taskbar_is_out() -> bool {
    let mut rect = RECT::default();
    // SAFETY: the out pointer lives through the call; a missing window gives
    // an error.
    let found = unsafe { FindWindowW(w!("Shell_TrayWnd"), None).and_then(|bar| GetWindowRect(bar, &mut rect)) };
    // SAFETY: plain call.
    found.is_ok() && rect.bottom <= unsafe { GetSystemMetrics(SM_CYSCREEN) }
}

fn get_number(action: Action) -> anyhow::Result<i64> {
    let mut value = 0u32;
    get(action, 0, (&raw mut value).cast())?;
    Ok(value.into())
}

fn get(action: Action, param: u32, out: *mut c_void) -> anyhow::Result<()> {
    // SAFETY: every caller passes the buffer this action asks for.
    Ok(unsafe { SystemParametersInfoW(action, param, Some(out), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }?)
}

pub fn set(action: Action, param: u32, value: *mut c_void) -> anyhow::Result<()> {
    // SAFETY: every caller passes the value or buffer this action asks for.
    Ok(unsafe { SystemParametersInfoW(action, param, Some(value), SPIF_SENDCHANGE) }?)
}
