//! Lets files and apps be dropped on the dock to pin them.
use crate::render::Poster;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::core::{implement, Interface, Ref, Result, HSTRING};
use windows::Win32::Foundation::{HWND, POINTL};
use windows::Win32::System::Com::{CoCreateInstance, IDataObject, IPersistFile, CLSCTX_INPROC_SERVER, DVASPECT_CONTENT, FORMATETC, STGM_READ, TYMED_HGLOBAL};
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK,
    DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, IShellLinkW, ShellLink, HDROP};

/// Sent to the dock. Positions are screen pixels.
pub enum DropMessage {
    Over(i32, i32),
    Left,
    Files(Vec<String>, i32, i32),
}

/// Active until dropped; must be dropped before the window goes away.
pub struct DropZone(HWND);

impl DropZone {
    pub fn new(hwnd: HWND, poster: &Poster) -> Option<Self> {
        let target: IDropTarget = Target { poster: poster.clone(), usable: AtomicBool::new(false) }.into();
        unsafe {
            let _ = OleInitialize(None);
            match RegisterDragDrop(hwnd, &target) {
                Ok(()) => Some(Self(hwnd)),
                Err(e) => { crate::log!("dock: cannot take dropped files: {e}"); None }
            }
        }
    }
}

impl Drop for DropZone {
    fn drop(&mut self) {
        unsafe {
            let _ = RevokeDragDrop(self.0);
        }
    }
}

#[implement(IDropTarget)]
struct Target {
    poster: Poster,
    usable: AtomicBool,
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, data: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.usable.store(data.as_ref().is_some_and(|d| unsafe { d.QueryGetData(&files_format()) }.is_ok()), Relaxed);
        self.DragOver(MODIFIERKEYS_FLAGS(0), at, effect)
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe { *effect = if self.usable.load(Relaxed) { gentle(*effect) } else { DROPEFFECT_NONE } };
        if self.usable.load(Relaxed) {
            self.poster.to("dock", DropMessage::Over(at.x, at.y));
        }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        self.poster.to("dock", DropMessage::Left);
        Ok(())
    }
    fn Drop(&self, data: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe { *effect = gentle(*effect) };
        let files = data.as_ref().map(files).unwrap_or_default();
        self.poster.to("dock", DropMessage::Files(files, at.x, at.y));
        Ok(())
    }
}

/// The dock only remembers where a file is. Never answers "move": the source
/// would delete its file.
fn gentle(allowed: DROPEFFECT) -> DROPEFFECT {
    [DROPEFFECT_LINK, DROPEFFECT_COPY].into_iter().find(|e| allowed.contains(*e)).unwrap_or(DROPEFFECT_NONE)
}

fn files_format() -> FORMATETC {
    FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }
}

fn files(data: &IDataObject) -> Vec<String> {
    unsafe {
        let Ok(mut medium) = data.GetData(&files_format()) else { return vec![] };
        let drop = HDROP(medium.u.hGlobal.0);
        let count = DragQueryFileW(drop, u32::MAX, None);
        let list = (0..count.min(20)).map(|i| {
            let mut path = vec![0u16; DragQueryFileW(drop, i, None) as usize + 1];
            let len = DragQueryFileW(drop, i, Some(&mut path));
            follow_shortcut(String::from_utf16_lossy(&path[..len as usize]))
        }).collect();
        ReleaseStgMedium(&mut medium);
        list
    }
}

/// A shortcut to a program becomes the program, so its windows are recognised.
fn follow_shortcut(path: String) -> String {
    if !path.to_lowercase().ends_with(".lnk") {
        return path;
    }
    let target = || -> Result<String> {
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.cast::<IPersistFile>()?.Load(&HSTRING::from(&path), STGM_READ)?;
            let mut target = [0u16; 1024];
            link.GetPath(&mut target, std::ptr::null_mut(), 0)?;
            // Arguments would be lost, and they usually matter.
            let mut arguments = [0u16; 8];
            link.GetArguments(&mut arguments)?;
            let len = target.iter().position(|c| *c == 0).unwrap_or(0);
            Ok(if arguments[0] == 0 { String::from_utf16_lossy(&target[..len]) } else { String::new() })
        }
    };
    target().ok().filter(|t| t.to_lowercase().ends_with(".exe")).unwrap_or(path)
}
