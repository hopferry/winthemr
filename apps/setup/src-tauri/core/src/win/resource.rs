//! The payload lives in the exe as a normal Windows resource. That survives
//! code signing and needs no compiler to add or remove.
use super::wide;
use std::{io, path::Path};
use windows::{core::{w, PCWSTR}, Win32::System::LibraryLoader::{BeginUpdateResourceW, EndUpdateResourceW, FindResourceW, LoadResource, LockResource, SizeofResource, UpdateResourceW}};

const NAME: PCWSTR = w!("PAYLOAD");
/// RT_RCDATA
const KIND: PCWSTR = PCWSTR(10 as _);

/// The payload of the running exe, if it has one.
pub fn embedded() -> Option<&'static [u8]> {
    // SAFETY: resources stay mapped for as long as the exe runs.
    unsafe {
        let info = FindResourceW(None, NAME, KIND);
        if info.is_invalid() { return None; }
        let size = SizeofResource(None, info) as usize;
        let data = LockResource(LoadResource(None, info).ok()?);
        (!data.is_null()).then(|| std::slice::from_raw_parts(data.cast(), size))
    }
}

/// Puts a payload into the exe at `exe`, or takes it out.
pub fn write(exe: &Path, payload: Option<&[u8]>) -> io::Result<()> {
    let name = wide(exe);
    crate::transaction::retry(|| unsafe {
        // SAFETY: the pointer and length describe `payload`, which outlives the calls.
        let handle = BeginUpdateResourceW(PCWSTR(name.as_ptr()), false)?;
        let updated = UpdateResourceW(handle, KIND, NAME, 0, payload.map(|p| p.as_ptr().cast()), payload.map_or(0, |p| p.len() as u32));
        EndUpdateResourceW(handle, updated.is_err())?;
        Ok(updated?)
    })
}
