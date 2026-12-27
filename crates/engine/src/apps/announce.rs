//! Tells screen readers what is selected in the surfaces we draw ourselves.
use windows::core::{BSTR, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{
    NotificationKind_ItemAdded, NotificationProcessing_MostRecent, UiaClientsAreListening, UiaHostProviderFromHwnd,
    UiaRaiseNotificationEvent,
};
use windows::Win32::UI::WindowsAndMessaging::SetWindowTextW;

/// The window's name always follows, for tools that only read titles. The
/// spoken message is sent only while a screen reader listens.
pub fn announce(hwnd: HWND, text: &str) {
    unsafe {
        let _ = SetWindowTextW(hwnd, &HSTRING::from(text));
        if UiaClientsAreListening().as_bool() {
            if let Ok(provider) = UiaHostProviderFromHwnd(hwnd) {
                let _ = UiaRaiseNotificationEvent(&provider, NotificationKind_ItemAdded, NotificationProcessing_MostRecent,
                    &BSTR::from(text), &BSTR::from("WinThemr.Selection"));
            }
        }
    }
}
