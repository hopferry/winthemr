//! Accessibility choices made in Windows that every surface has to respect.
use crate::render::ThemeCtx;
use windows::core::PWSTR;
use windows::Win32::Graphics::Gdi::{
    GetSysColor, COLOR_BTNFACE, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT,
    SYS_COLOR_INDEX,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};
use winthemr_theme::{Fill, Stroke};

/// "Animation effects" is on in Windows settings.
pub fn animations_on() -> bool {
    let mut on = windows::core::BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
    on.as_bool()
}

pub fn high_contrast() -> bool {
    let mut info = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, dwFlags: Default::default(), lpszDefaultScheme: PWSTR::null() };
    unsafe {
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, info.cbSize, Some(&mut info as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok()
            && info.dwFlags.contains(HCF_HIGHCONTRASTON)
    }
}

/// The theme with the user's contrast colours: solid surfaces, clear borders.
pub fn contrast_theme(theme: &ThemeCtx) -> ThemeCtx {
    let mut t = theme.theme.clone();
    for (name, color) in [("bg", COLOR_WINDOW), ("surface", COLOR_WINDOW), ("text", COLOR_WINDOWTEXT), ("muted", COLOR_WINDOWTEXT),
        ("accent", COLOR_HIGHLIGHT), ("accent2", COLOR_HIGHLIGHT), ("onAccent", COLOR_HIGHLIGHTTEXT), ("button", COLOR_BTNFACE), ("gray", COLOR_GRAYTEXT)] {
        t.palette.insert(name.into(), system_color(color));
    }
    let solid = Fill::Solid { color: "$bg".into() };
    let edge = Some(Stroke { color: "$text".into(), width: 2.0 });
    (t.dock.background, t.dock.border) = (solid.clone(), edge.clone());
    (t.start.background, t.start.border, t.start.text) = (solid, edge, None);
    ThemeCtx { theme: t, root: theme.root.clone(), trusted: theme.trusted }
}

fn system_color(index: SYS_COLOR_INDEX) -> String {
    let [r, g, b, _] = unsafe { GetSysColor(index) }.to_le_bytes();
    format!("#{r:02X}{g:02X}{b:02X}")
}
