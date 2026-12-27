//! Values below `HKEY_CURRENT_USER`, with their exact type and bytes.
use crate::slot::Data;
use anyhow::Context;
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_PATH_NOT_FOUND, WIN32_ERROR};
use windows::Win32::System::Registry::*;

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful open or create.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

fn missing(e: WIN32_ERROR) -> bool {
    e == ERROR_FILE_NOT_FOUND || e == ERROR_PATH_NOT_FOUND
}

fn open(path: &str, access: REG_SAM_FLAGS) -> anyhow::Result<Option<Key>> {
    let mut key = HKEY::default();
    // SAFETY: the path and the out pointer live through the call.
    match unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, access, &mut key) } {
        e if missing(e) => Ok(None),
        e => e.ok().map(|()| Some(Key(key))).with_context(|| format!("open {path}")),
    }
}

pub fn read(path: &str, name: &str) -> anyhow::Result<Option<Data>> {
    let Some(key) = open(path, KEY_QUERY_VALUE)? else { return Ok(None) };
    let name = HSTRING::from(name);
    let mut bytes = vec![0u8; 256];
    loop {
        let (mut kind, mut len) = (REG_VALUE_TYPE::default(), bytes.len() as u32);
        // SAFETY: `len` is the real size of the buffer.
        let result = unsafe { RegQueryValueExW(key.0, &name, None, Some(&mut kind), Some(bytes.as_mut_ptr()), Some(&mut len)) };
        match result {
            e if missing(e) => return Ok(None),
            ERROR_MORE_DATA => bytes.resize(len as usize + 64, 0),
            e => {
                e.ok()?;
                bytes.truncate(len as usize);
                return Ok(Some(Data::from_reg(kind.0, &bytes)));
            }
        }
    }
}

pub fn write(path: &str, name: &str, value: Option<&Data>) -> anyhow::Result<()> {
    let name = HSTRING::from(name);
    let Some(Data::Reg(kind, _)) = value else {
        let Some(key) = open(path, KEY_SET_VALUE)? else { return Ok(()) };
        // SAFETY: plain call with a live key and string.
        return match unsafe { RegDeleteValueW(key.0, &name) } {
            e if missing(e) => Ok(()),
            e => Ok(e.ok()?),
        };
    };
    let bytes = value.and_then(Data::reg_bytes).context("damaged saved value")?;
    create(path)?;
    let key = open(path, KEY_SET_VALUE)?.context("the key vanished")?;
    // SAFETY: plain call with live arguments.
    Ok(unsafe { RegSetValueExW(key.0, &name, None, REG_VALUE_TYPE(*kind), Some(&bytes)) }.ok()?)
}

pub fn exists(path: &str) -> anyhow::Result<bool> {
    Ok(open(path, KEY_QUERY_VALUE)?.is_some())
}

pub fn create(path: &str) -> anyhow::Result<()> {
    let mut key = HKEY::default();
    // SAFETY: the path and the out pointer live through the call.
    let result = unsafe {
        RegCreateKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, None, REG_OPTION_NON_VOLATILE, KEY_QUERY_VALUE, None, &mut key, None)
    };
    result.ok()?;
    drop(Key(key));
    Ok(())
}

/// Deletes a key that holds nothing; one with content is left alone.
pub fn delete_if_empty(path: &str) -> anyhow::Result<()> {
    let Some(key) = open(path, KEY_QUERY_VALUE)? else { return Ok(()) };
    let (mut keys, mut values) = (0, 0);
    // SAFETY: plain call with live out pointers.
    unsafe { RegQueryInfoKeyW(key.0, None, None, None, Some(&mut keys), None, None, Some(&mut values), None, None, None, None) }.ok()?;
    drop(key);
    if keys + values == 0 {
        // SAFETY: plain call. Windows itself refuses when there are subkeys.
        unsafe { RegDeleteKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), 0, None) }.ok()?;
    }
    Ok(())
}

pub fn subkeys(path: &str) -> Vec<String> {
    let Ok(Some(key)) = open(path, KEY_ENUMERATE_SUB_KEYS) else { return vec![] };
    let mut names = vec![];
    loop {
        // Key names are at most 255 characters.
        let mut name = [0u16; 256];
        let mut len = name.len() as u32;
        // SAFETY: `len` is the real size of the buffer.
        let result = unsafe { RegEnumKeyExW(key.0, names.len() as u32, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) };
        if result == ERROR_NO_MORE_ITEMS || result.is_err() {
            return names;
        }
        names.push(String::from_utf16_lossy(&name[..len as usize]));
    }
}
