//! Notices that the mouse moved, without a system-wide hook. It listens only
//! until the first movement: from then on the effect looks at the pointer once
//! per frame, so a 8000 Hz gaming mouse costs the same as an old one.
use crate::apps::message_window::MessageWindow;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorInfo, CURSORINFO, CURSOR_SHOWING, WM_INPUT};

/// Left, right and middle button down, from the raw input flags.
const ANY_BUTTON_DOWN: u16 = 0x0001 | 0x0004 | 0x0010;

/// Windows keeps one registration per program, so everybody here shares it.
#[derive(Default)]
struct Hub { window: Option<MessageWindow>, listeners: BTreeMap<u32, Listener>, next: u32, on: bool }
struct Listener { listening: bool, woke: Rc<dyn Fn(bool)> }
thread_local!(static HUB: RefCell<Hub> = RefCell::default());

impl Hub {
    fn sync(&mut self) {
        let wanted = self.listeners.values().any(|l| l.listening);
        if std::mem::replace(&mut self.on, wanted) != wanted { register(self.window.as_ref().filter(|_| wanted).map(|w| w.0)); }
    }
}

pub struct RawMouse(u32);

impl RawMouse {
    /// `woke` runs once per `listen`, with whether it was a click.
    pub fn new(woke: impl Fn(bool) + 'static) -> windows::core::Result<Self> {
        HUB.with_borrow_mut(|hub| {
            if hub.window.is_none() {
                hub.window = Some(MessageWindow::new(|_, msg, _, l| {
                    if msg == WM_INPUT { heard(is_click(HRAWINPUT(l.0 as *mut _))); }
                    None // Windows wants WM_INPUT to reach the default handler.
                })?);
            }
            hub.next += 1;
            hub.listeners.insert(hub.next, Listener { listening: false, woke: Rc::new(woke) });
            Ok(Self(hub.next))
        })
    }

    pub fn listen(&self) { self.set(true); }
    pub fn ignore(&self) { self.set(false); }
    fn set(&self, on: bool) {
        HUB.with_borrow_mut(|hub| {
            if let Some(l) = hub.listeners.get_mut(&self.0) { l.listening = on; }
            hub.sync();
        });
    }
}

impl Drop for RawMouse {
    fn drop(&mut self) {
        let window = HUB.with_borrow_mut(|hub| {
            hub.listeners.remove(&self.0);
            hub.sync();
            if hub.listeners.is_empty() { hub.window.take() } else { None }
        });
        // Outside the borrow: closing a window sends messages.
        drop(window);
    }
}

fn heard(clicked: bool) {
    let woken: Vec<_> = HUB.with_borrow_mut(|hub| {
        let woken = hub.listeners.values_mut().filter_map(|l| std::mem::take(&mut l.listening).then(|| l.woke.clone())).collect();
        hub.sync();
        woken
    });
    for woke in woken { woke(clicked); }
}

fn register(target: Option<HWND>) {
    let device = RAWINPUTDEVICE {
        usUsagePage: 1, // desktop controls: mouse
        usUsage: 2,
        dwFlags: if target.is_some() { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: target.unwrap_or_default(),
    };
    if let Err(e) = unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) } {
        crate::log!("mouse effects: {e}");
    }
}

fn is_click(input: HRAWINPUT) -> bool {
    let mut data = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    unsafe {
        let read = GetRawInputData(input, RID_INPUT, Some(&mut data as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32);
        read != u32::MAX && data.data.mouse.Anonymous.Anonymous.usButtonFlags & ANY_BUTTON_DOWN != 0
    }
}

/// Where the pointer is; `None` while an app or typing hides it.
pub fn pointer() -> Option<(i32, i32)> {
    let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    unsafe { GetCursorInfo(&mut info) }.ok()?;
    (info.flags == CURSOR_SHOWING).then_some((info.ptScreenPos.x, info.ptScreenPos.y))
}

/// Finds new clicks between two looks.
#[derive(Default)]
pub struct Clicks {
    down: [bool; 3],
}

impl Clicks {
    pub fn check(&mut self) -> bool {
        let mut clicked = false;
        for (key, was_down) in [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().zip(&mut self.down) {
            let state = unsafe { GetAsyncKeyState(key.0 as i32) };
            let down = state < 0;
            // The lowest bit remembers a click that began and ended in between.
            clicked |= !*was_down && (down || state & 1 != 0);
            *was_down = down;
        }
        clicked
    }
}
