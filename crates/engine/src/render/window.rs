//! Windows with per-pixel transparency, composed by DirectComposition.
//! Nothing is redrawn by Windows itself: what was painted stays until `paint`.
use super::{gfx::PIXEL_FORMAT, Gfx, Painter, RectF, RectI, ThemeCtx};
use anyhow::{Context, Result};
use std::{cell::{Cell, RefCell}, collections::{HashMap, VecDeque}, rc::Rc};
use windows::{
    core::{w, Interface, IUnknown, HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Direct2D::*, DirectComposition::*, Dxgi::Common::DXGI_ALPHA_MODE_PREMULTIPLIED, Gdi::ScreenToClient},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::WM_MOUSELEAVE, HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
use windows_numerics::Matrix3x2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub isize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Z {
    /// Above the wallpaper and icons, below every normal window.
    Desktop,
    Normal,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button { Left, Right, Middle }

/// Positions are DIPs inside the window.
#[derive(Debug, Clone, PartialEq)]
pub enum WindowEvent {
    MouseMove { x: f32, y: f32 },
    MouseLeave,
    MouseDown { button: Button, x: f32, y: f32, double: bool },
    MouseUp { button: Button, x: f32, y: f32 },
    /// Positive is away from the user. One notch is 1.0.
    Wheel { delta: f32, x: f32, y: f32 },
    KeyDown { key: u16 },
    Char(char),
    Focus(bool),
    /// Another program took the mouse away in the middle of a drag.
    CaptureLost,
    /// Someone else destroyed the window, for example Explorer restarting.
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor { #[default] Arrow, Hand, Move }

pub struct WindowOptions {
    /// Shown in tools such as Spy++ and used by tests. Not visible to users.
    pub name: &'static str,
    /// Physical screen pixels (or parent pixels when `parent` is set).
    pub rect: RectI,
    pub z: Z,
    /// Mouse input goes to whatever is behind.
    pub click_through: bool,
    /// May take keyboard focus when clicked.
    pub focusable: bool,
    pub parent: Option<HWND>,
}
impl Default for WindowOptions {
    fn default() -> Self { Self { name: "WinThemr", rect: RectI::new(0, 0, 1, 1), z: Z::Normal, click_through: false, focusable: false, parent: None } }
}

/// What the window procedure needs, reachable without borrowing a component.
struct WindowState { z: Cell<Z>, raised: Cell<bool>, child: bool, cursor: Cell<Cursor>, tracking: Cell<bool>, pinned_to_bottom: Cell<bool>, closing: Cell<bool> }

thread_local! {
    static STATES: RefCell<HashMap<isize, Rc<WindowState>>> = RefCell::default();
    static QUEUE: RefCell<VecDeque<(WindowId, WindowEvent)>> = RefCell::default();
}
pub(super) fn exists(id: WindowId) -> bool { STATES.with_borrow(|s| s.contains_key(&id.0)) }
pub(super) fn next_event() -> Option<(WindowId, WindowEvent)> { QUEUE.with_borrow_mut(|q| q.pop_front()) }

pub struct SurfaceWindow {
    pub hwnd: HWND,
    gfx: Rc<Gfx>,
    state: Rc<WindowState>,
    _target: IDCompositionTarget,
    root: IDCompositionVisual3,
    surface: RefCell<Option<IDCompositionSurface>>,
    rect: Cell<RectI>,
    /// Larger than the window for pictures that slide around inside it.
    canvas: Cell<Option<(i32, i32)>>,
    /// False until the whole surface has been painted once.
    painted: Cell<bool>,
    /// Black over everything, once it was wanted.
    veil: RefCell<Option<IDCompositionVisual3>>,
}

impl SurfaceWindow {
    pub(super) fn new(gfx: Rc<Gfx>, o: &WindowOptions) -> Result<Self> {
        let class = register_class()?;
        let mut ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW;
        if !o.focusable { ex |= WS_EX_NOACTIVATE; }
        if o.click_through { ex |= WS_EX_LAYERED | WS_EX_TRANSPARENT; }
        if o.z == Z::Top { ex |= WS_EX_TOPMOST; }
        let style = if o.parent.is_some() { WS_CHILD | WS_CLIPSIBLINGS } else { WS_POPUP };
        unsafe {
            let hwnd = CreateWindowExW(ex, class, &HSTRING::from(o.name), style, o.rect.x, o.rect.y, o.rect.w.max(1), o.rect.h.max(1), o.parent, None, Some(GetModuleHandleW(None)?.into()), None).with_context(|| format!("cannot create {}", o.name))?;
            let child = o.parent.is_some();
            let state = Rc::new(WindowState { z: Cell::new(o.z), raised: Cell::new(false), child, cursor: Cell::default(), tracking: Cell::new(false),
                pinned_to_bottom: Cell::new(o.z == Z::Desktop && !child), closing: Cell::new(false) });
            STATES.with_borrow_mut(|s| s.insert(hwnd.0 as isize, state.clone()));
            let build = || -> Result<_> {
                let target = gfx.dcomp.CreateTargetForHwnd(hwnd, true).context("cannot draw into the window")?;
                let root: IDCompositionVisual3 = gfx.dcomp.CreateVisual()?.cast()?;
                target.SetRoot(&root)?;
                Ok((target, root))
            };
            let (target, root) = match build() { Ok(b) => b, Err(e) => { destroy(hwnd, &state); return Err(e); } };
            gfx.commit_later();
            Ok(Self { hwnd, gfx, state, _target: target, root, surface: RefCell::default(), rect: Cell::new(o.rect), canvas: Cell::new(None), painted: Cell::new(false), veil: RefCell::default() })
        }
    }

    pub fn id(&self) -> WindowId { WindowId(self.hwnd.0 as isize) }
    /// False after the graphics device was replaced; make a new window then.
    pub fn belongs_to(&self, gfx: &Rc<Gfx>) -> bool { Rc::ptr_eq(&self.gfx, gfx) }
    pub fn rect(&self) -> RectI { self.rect.get() }
    /// Pixels per DIP on the monitor this window is on.
    pub fn scale(&self) -> f32 { (unsafe { GetDpiForWindow(self.hwnd) }.max(48)) as f32 / 96.0 }
    pub fn set_cursor(&self, cursor: Cursor) { self.state.cursor.set(cursor); }

    pub fn show(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            restack(self.hwnd, &self.state);
        }
    }
    pub fn hide(&self) { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } }
    pub fn is_visible(&self) -> bool { unsafe { IsWindowVisible(self.hwnd).as_bool() } }
    /// Takes keyboard focus. Only works right after user input, or for hotkeys.
    /// Moves without redrawing; a new size needs a full `paint` afterwards.
    pub fn set_rect(&self, rect: RectI) {
        let old = self.rect.replace(rect);
        if old == rect { return; }
        unsafe { let _ = SetWindowPos(self.hwnd, None, rect.x, rect.y, rect.w.max(1), rect.h.max(1), SWP_NOZORDER | SWP_NOACTIVATE); }
        if (old.w, old.h) != (rect.w, rect.h) { self.surface.replace(None); self.painted.set(false); }
    }

    pub fn set_click_through(&self, on: bool) {
        unsafe {
            let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32);
            let flags = WS_EX_LAYERED | WS_EX_TRANSPARENT;
            let next = if on { ex | flags } else { ex & !flags };
            if next != ex { SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, next.0 as isize); }
        }
    }
    pub fn set_focusable(&self, on: bool) {
        unsafe {
            let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32);
            let next = if on { ex & !WS_EX_NOACTIVATE } else { ex | WS_EX_NOACTIVATE };
            if next != ex { SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, next.0 as isize); }
        }
    }

    /// Cheap: done by the compositor, without drawing again.
    pub fn set_opacity(&self, opacity: f32) {
        unsafe { let _ = self.root.SetOpacity2(opacity.clamp(0.0, 1.0)); }
        self.gfx.commit_later();
    }
    /// Makes the picture darker, 0..1. Cheap, whatever draws the picture.
    pub fn set_veil(&self, dark: f32) -> Result<()> {
        const SIDE: i32 = 8;
        let mut veil = self.veil.borrow_mut();
        if veil.is_none() && dark > 0.0 {
            unsafe {
                // A few black pixels, stretched over the window.
                let black: IDCompositionSurface = self.gfx.dcomp.CreateSurface(SIDE as u32, SIDE as u32, PIXEL_FORMAT.format, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
                let mut at = POINT::default();
                let dc: ID2D1DeviceContext = black.BeginDraw(None, &mut at)?;
                dc.SetTransform(&Matrix3x2::translation(at.x as f32, at.y as f32));
                dc.PushAxisAlignedClip(&RectF::new(0.0, 0.0, SIDE as f32, SIDE as f32).d2d(), D2D1_ANTIALIAS_MODE_ALIASED);
                dc.Clear(Some(&super::ColorF { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }));
                dc.PopAxisAlignedClip();
                black.EndDraw()?;
                let v: IDCompositionVisual3 = self.gfx.dcomp.CreateVisual()?.cast()?;
                let RectI { w, h, .. } = self.rect.get();
                v.SetContent(&black)?;
                let plain: &IDCompositionVisual = &v;
                plain.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR)?;
                plain.SetTransform2(&Matrix3x2 { m11: w as f32 / SIDE as f32, m12: 0.0, m21: 0.0, m22: h as f32 / SIDE as f32, m31: 0.0, m32: 0.0 })?;
                self.root.AddVisual(&v, true, None::<&IDCompositionVisual>)?;
                *veil = Some(v);
            }
        }
        if let Some(v) = &*veil { unsafe { v.SetOpacity2(dark.clamp(0.0, 1.0))?; } }
        self.gfx.commit_later();
        Ok(())
    }
    /// Cheap: moves the picture inside the window, in DIPs.
    pub fn set_offset(&self, x: f32, y: f32) {
        let s = self.scale();
        unsafe { let _ = self.root.SetOffsetX2(x * s); let _ = self.root.SetOffsetY2(y * s); }
        self.gfx.commit_later();
    }

    /// Cheap: stretches and moves the picture, in pixels.
    pub fn set_placement(&self, x: f32, y: f32, kx: f32, ky: f32) {
        let m = Matrix3x2 { m11: kx, m12: 0.0, m21: 0.0, m22: ky, m31: x, m32: y };
        let visual: &IDCompositionVisual = &self.root;
        unsafe { let _ = visual.SetTransform2(&m); let _ = visual.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR); }
        self.gfx.commit_later();
    }
    /// Makes the painted picture this many pixels, whatever the window's size.
    pub fn set_canvas(&self, size: Option<(i32, i32)>) {
        if self.canvas.replace(size) != size { self.surface.replace(None); self.painted.set(false); }
    }

    /// Shows a swap chain or another composition surface instead of `paint`.
    pub fn set_content(&self, content: &impl Interface) -> Result<()> {
        unsafe { self.root.SetContent(&content.cast::<IUnknown>()?)?; }
        self.surface.replace(None);
        self.gfx.commit_later();
        Ok(())
    }

    /// Draws the whole window, or only `dirty` (DIPs) when the rest is still
    /// right. The area starts out transparent and drawing outside it is cut off.
    pub fn paint(&self, theme: &ThemeCtx, dirty: Option<RectF>, draw: impl FnOnce(&Painter)) -> Result<()> {
        let result = self.try_paint(theme, dirty, draw);
        if let Err(e) = &result { self.gfx.note_error(e); }
        result
    }
    fn try_paint(&self, theme: &ThemeCtx, dirty: Option<RectF>, draw: impl FnOnce(&Painter)) -> Result<()> {
        let RectI { x, y, w, h } = self.rect.get();
        let (w, h) = self.canvas.get().unwrap_or((w, h));
        if w <= 0 || h <= 0 { return Ok(()); }
        let scale = self.scale();
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        let area = match dirty.filter(|_| self.painted.get()) {
            None => full,
            Some(d) => RECT { left: ((d.x * scale).floor() as i32).max(0), top: ((d.y * scale).floor() as i32).max(0),
                right: ((d.right() * scale).ceil() as i32).min(w), bottom: ((d.bottom() * scale).ceil() as i32).min(h) },
        };
        if area.right <= area.left || area.bottom <= area.top { return Ok(()); }
        unsafe {
            let mut slot = self.surface.borrow_mut();
            let surface = match &*slot {
                Some(s) => s.clone(),
                None => {
                    let s: IDCompositionSurface = self.gfx.dcomp.CreateSurface(w as u32, h as u32, PIXEL_FORMAT.format, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
                    self.root.SetContent(&s)?;
                    slot.insert(s).clone()
                }
            };
            drop(slot);
            let mut offset = POINT::default();
            let dc: ID2D1DeviceContext = surface.BeginDraw(Some(&area), &mut offset)?;
            let base = Matrix3x2::translation((offset.x - area.left) as f32 / scale, (offset.y - area.top) as f32 / scale);
            let origin = if self.state.child { screen_origin(self.hwnd) } else { (x, y) };
            let painter = Painter::new(dc.clone(), &self.gfx, theme, scale, origin, base);
            let clip = RectI::from(area).to_dips(scale);
            dc.PushAxisAlignedClip(&clip.d2d(), D2D1_ANTIALIAS_MODE_ALIASED);
            dc.Clear(None);
            draw(&painter);
            dc.PopAxisAlignedClip();
            surface.EndDraw()?;
        }
        self.painted.set(true);
        self.gfx.commit_later();
        Ok(())
    }
}

impl Drop for SurfaceWindow {
    fn drop(&mut self) { destroy(self.hwnd, &self.state); }
}

fn destroy(hwnd: HWND, state: &WindowState) {
    state.closing.set(true);
    STATES.with_borrow_mut(|s| s.remove(&(hwnd.0 as isize)));
    unsafe { let _ = DestroyWindow(hwnd); }
}

fn screen_origin(hwnd: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    unsafe { let _ = GetWindowRect(hwnd, &mut r); }
    (r.left, r.top)
}

fn restack(hwnd: HWND, state: &WindowState) {
    if state.child { return; }
    let pin = state.z.get() == Z::Desktop && !state.raised.get();
    state.pinned_to_bottom.set(pin);
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let after = match state.z.get() {
        Z::Top => HWND_TOPMOST,
        Z::Desktop if state.raised.get() => HWND_TOPMOST,
        Z::Desktop => HWND_BOTTOM,
        Z::Normal => HWND_NOTOPMOST,
    };
    unsafe {
        // Leaving the topmost band needs its own step before going down.
        if pin { let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags); }
        let _ = SetWindowPos(hwnd, Some(after), 0, 0, 0, 0, flags);
    }
}

/// While the user looks at the bare desktop (Win+D), Windows puts the desktop
/// above everything, so desktop windows have to follow it up and later down.
pub(super) fn raise_desktop_windows(desktop_has_focus: bool) {
    let all: Vec<_> = STATES.with_borrow(|s| s.iter().map(|(h, s)| (HWND(*h as _), s.clone())).collect());
    for (hwnd, state) in all {
        if state.z.get() != Z::Desktop || state.child || !unsafe { IsWindowVisible(hwnd) }.as_bool() { continue; }
        let raise = desktop_has_focus && (state.raised.get() || desktop_is_above(hwnd));
        if state.raised.replace(raise) != raise { restack(hwnd, &state); }
    }
}

fn desktop_is_above(hwnd: HWND) -> bool {
    unsafe {
        let mut next = GetWindow(hwnd, GW_HWNDPREV);
        while let Ok(h) = next {
            if h.is_invalid() { break; }
            if IsWindowVisible(h).as_bool() && matches!(class_name(h).as_str(), "WorkerW" | "Progman") { return true; }
            next = GetWindow(h, GW_HWNDPREV);
        }
    }
    false
}

pub fn class_name(hwnd: HWND) -> String {
    let mut name = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, &mut name) };
    String::from_utf16_lossy(&name[..n.max(0) as usize])
}

const CLASS: PCWSTR = w!("WinThemrSurface");

fn register_class() -> Result<PCWSTR> {
    thread_local! { static DONE: Cell<bool> = const { Cell::new(false) }; }
    if !DONE.get() {
        let class = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, style: CS_DBLCLKS, lpfnWndProc: Some(window_proc),
            hInstance: unsafe { GetModuleHandleW(None)? }.into(), lpszClassName: CLASS, ..Default::default() };
        if unsafe { RegisterClassExW(&class) } == 0 { return Err(windows::core::Error::from_thread().into()); }
        DONE.set(true);
    }
    Ok(CLASS)
}

/// Only queues events, so a component can never be entered twice.
extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let id = WindowId(hwnd.0 as isize);
    let state = STATES.with_borrow(|s| s.get(&id.0).cloned());
    let Some(state) = state else { return unsafe { DefWindowProcW(hwnd, msg, wp, lp) } };
    let push = |e| QUEUE.with_borrow_mut(|q| {
        // Only the newest mouse position matters.
        if let (WindowEvent::MouseMove { .. }, Some((last, WindowEvent::MouseMove { .. }))) = (&e, q.back()) { if *last == id { q.pop_back(); } }
        q.push_back((id, e));
    });
    let scale = unsafe { GetDpiForWindow(hwnd) }.max(48) as f32 / 96.0;
    let at = |lp: LPARAM| (f32::from(lp.0 as i16) / scale, f32::from((lp.0 >> 16) as i16) / scale);
    let button = || match msg {
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => Button::Left,
        WM_RBUTTONDOWN | WM_RBUTTONUP | WM_RBUTTONDBLCLK => Button::Right,
        _ => Button::Middle,
    };
    unsafe {
        match msg {
            WM_MOUSEMOVE => {
                if !state.tracking.replace(true) {
                    let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 });
                }
                let (x, y) = at(lp);
                push(WindowEvent::MouseMove { x, y });
            }
            WM_MOUSELEAVE => { state.tracking.set(false); push(WindowEvent::MouseLeave); }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK | WM_MBUTTONDBLCLK => {
                SetCapture(hwnd);
                let (x, y) = at(lp);
                push(WindowEvent::MouseDown { button: button(), x, y, double: matches!(msg, WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK | WM_MBUTTONDBLCLK) });
            }
            WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP => {
                let (x, y) = at(lp);
                push(WindowEvent::MouseUp { button: button(), x, y });
                let _ = ReleaseCapture();
            }
            // A click on something that never takes the keyboard leaves the app
            // the person works in alone.
            WM_MOUSEACTIVATE if WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32).contains(WS_EX_NOACTIVATE) => return LRESULT(MA_NOACTIVATE as isize),
            WM_CAPTURECHANGED if lp.0 != 0 && lp.0 != id.0 => push(WindowEvent::CaptureLost),
            WM_MOUSEWHEEL => {
                let mut p = POINT { x: i32::from(lp.0 as i16), y: i32::from((lp.0 >> 16) as i16) };
                let _ = ScreenToClient(hwnd, &mut p);
                push(WindowEvent::Wheel { delta: f32::from((wp.0 >> 16) as i16) / 120.0, x: p.x as f32 / scale, y: p.y as f32 / scale });
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => { push(WindowEvent::KeyDown { key: wp.0 as u16 }); if msg == WM_SYSKEYDOWN { return DefWindowProcW(hwnd, msg, wp, lp); } }
            WM_CHAR => push_utf16(wp.0 as u16, push),
            WM_SETFOCUS => push(WindowEvent::Focus(true)),
            WM_KILLFOCUS => push(WindowEvent::Focus(false)),
            WM_SETCURSOR if (lp.0 & 0xffff) as u32 == HTCLIENT => {
                let name = match state.cursor.get() {
                    Cursor::Arrow => IDC_ARROW, Cursor::Hand => IDC_HAND, Cursor::Move => IDC_SIZEALL,
                };
                if let Ok(c) = LoadCursorW(None, name) { SetCursor(Some(c)); }
                return LRESULT(1);
            }
            WM_WINDOWPOSCHANGING if state.pinned_to_bottom.get() => {
                let pos = &mut *(lp.0 as *mut WINDOWPOS);
                if !pos.flags.contains(SWP_NOZORDER) && pos.hwndInsertAfter != HWND_NOTOPMOST { pos.hwndInsertAfter = HWND_BOTTOM; }
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_CLOSE => {}
            WM_DESTROY if !state.closing.get() => push(WindowEvent::Destroyed),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    LRESULT(0)
}

/// Joins surrogate pairs, so emoji arrive as one character.
fn push_utf16(unit: u16, push: impl Fn(WindowEvent)) {
    thread_local! { static HIGH: Cell<u16> = const { Cell::new(0) }; }
    if (0xD800..0xDC00).contains(&unit) { HIGH.set(unit); return; }
    let high = HIGH.take();
    let units: &[u16] = if high != 0 { &[high, unit] } else { &[unit] };
    for c in char::decode_utf16(units.iter().copied()).flatten() { push(WindowEvent::Char(c)); }
}
