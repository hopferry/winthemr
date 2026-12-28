//! App and file icons as plain pixels, loaded on one background thread so a
//! slow icon never makes the dock or Start stutter.
use std::sync::mpsc::{channel, Sender};
use windows::core::{Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::Storage::FileSystem::SearchPathW;
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};

/// Premultiplied BGRA, top row first, ready for a Direct2D bitmap.
#[derive(Clone)]
pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// Turns an app id, a path or a `shell:` name into something the shell opens.
pub fn shell_name(target: &str) -> String {
    if target.eq_ignore_ascii_case(super::launch::BROWSER) {
        if let Some(program) = super::launch::browser() { return program; }
    }
    let is_path = target.get(1..3) == Some(":\\") || target.starts_with("\\\\");
    if !target.contains(['\\', '/', ':', '!']) && target.to_ascii_lowercase().ends_with(".exe") {
        return on_path(target).unwrap_or_else(|| target.to_string());
    }
    if is_path || target.to_ascii_lowercase().starts_with("shell:") || target.contains("://") {
        target.to_string()
    } else {
        format!("shell:AppsFolder\\{target}")
    }
}

/// Where Windows would find a program given only its file name.
fn on_path(program: &str) -> Option<String> {
    let mut path = [0u16; 512];
    let len = unsafe { SearchPathW(PCWSTR::null(), &HSTRING::from(program), PCWSTR::null(), Some(&mut path), None) } as usize;
    (1..path.len()).contains(&len).then(|| String::from_utf16_lossy(&path[..len]))
}

/// The best icon the shell has for `target` at `size` pixels.
pub fn load(target: &str, size: u32) -> Result<IconImage> {
    let icon = load_exactly(target, size)?;
    // Without a large version the shell puts the small one in a thin frame.
    // Stretching the small one looks better.
    if size > 48 && has_frame(&icon) { load_exactly(target, 48) } else { Ok(icon) }
}

/// A frame is an unbroken line along all four edges around an empty area.
fn has_frame(icon: &IconImage) -> bool {
    let (w, h) = (icon.width as usize, icon.height as usize);
    let alpha = |x: usize, y: usize| icon.bgra[(y * w + x) * 4 + 3];
    w > 16 && h > 16
        && (0..w).all(|x| alpha(x, 0) > 0 && alpha(x, h - 1) > 0)
        && (0..h).all(|y| alpha(0, y) > 0 && alpha(w - 1, y) > 0)
        && (4..w - 4).all(|x| alpha(x, 4) == 0 && alpha(x, h - 5) == 0)
}

fn load_exactly(target: &str, size: u32) -> Result<IconImage> {
    unsafe {
        let item: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(shell_name(target)), None)?;
        let size = SIZE { cx: size as i32, cy: size as i32 };
        let bitmap = item.GetImage(size, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)?;
        let image = pixels(bitmap);
        let _ = DeleteObject(bitmap.into());
        image
    }
}

unsafe fn pixels(bitmap: HBITMAP) -> Result<IconImage> {
    let mut info = BITMAP::default();
    GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as *mut _));
    let (width, height) = (info.bmWidth.max(1), info.bmHeight.abs().max(1));
    let mut bgra = vec![0u8; (width * height * 4) as usize];
    let mut header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top row first
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let dc = GetDC(None);
    let rows = GetDIBits(dc, bitmap, 0, height as u32, Some(bgra.as_mut_ptr() as *mut _), &mut header, DIB_RGB_COLORS);
    ReleaseDC(None, dc);
    if rows == 0 {
        return Err(windows::core::Error::from_thread());
    }
    fix_alpha(&mut bgra);
    Ok(IconImage { width: width as u32, height: height as u32, bgra })
}

/// Old icons come without alpha, and a few come without premultiplied colour.
/// Both would draw as a black or glowing square.
fn fix_alpha(bgra: &mut [u8]) {
    if bgra.chunks_exact(4).all(|p| p[3] == 0) {
        bgra.chunks_exact_mut(4).for_each(|p| p[3] = 255);
    } else if bgra.chunks_exact(4).any(|p| p[0].max(p[1]).max(p[2]) > p[3]) {
        for p in bgra.chunks_exact_mut(4) {
            let a = p[3] as u16;
            p[..3].iter_mut().for_each(|c| *c = (*c as u16 * a / 255) as u8);
        }
    }
}

type Job = (String, u32, Box<dyn FnOnce(Option<IconImage>) + Send>);

/// A background thread that loads icons one by one and ends when dropped.
pub struct IconLoader(Sender<Job>);

impl IconLoader {
    pub fn new() -> Self {
        let (tx, rx) = channel::<Job>();
        let _ = std::thread::Builder::new().name("icons".into()).stack_size(512 * 1024).spawn(move || {
            super::watch::init_com();
            for (target, size, done) in rx {
                done(load(&target, size).ok());
            }
        });
        Self(tx)
    }

    /// `done` runs on the icon thread; it should hand the image to the UI thread.
    pub fn request(&self, target: &str, size: u32, done: impl FnOnce(Option<IconImage>) + Send + 'static) {
        let _ = self.0.send((target.to_string(), size, Box::new(done)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_reach_the_shell() {
        assert_eq!(shell_name("Contoso.App!Main"), "shell:AppsFolder\\Contoso.App!Main");
        assert_eq!(shell_name("C:\\a.exe"), "C:\\a.exe");
        assert_eq!(shell_name("shell:Downloads"), "shell:Downloads");
        assert_eq!(shell_name("{6D809377}\\App\\x.exe"), "shell:AppsFolder\\{6D809377}\\App\\x.exe");
    }

    #[test]
    fn repairs_alpha() {
        let mut none = vec![1, 2, 3, 0, 4, 5, 6, 0];
        fix_alpha(&mut none);
        assert_eq!(none, [1, 2, 3, 255, 4, 5, 6, 255]);
        let mut straight = vec![200, 100, 0, 51];
        fix_alpha(&mut straight);
        assert_eq!(straight, [40, 20, 0, 51]);
    }

    #[test]
    fn sees_a_frame() {
        let mut icon = IconImage { width: 64, height: 64, bgra: vec![0; 64 * 64 * 4] };
        for i in 0..64 {
            for (x, y) in [(i, 0), (i, 63), (0, i), (63, i)] { icon.bgra[(y * 64 + x) * 4 + 3] = 40; }
        }
        assert!(has_frame(&icon));
        icon.bgra.iter_mut().for_each(|b| *b = 255);
        assert!(!has_frame(&icon), "a full square is a picture");
    }

    #[test]
    fn finds_programs_by_name() {
        assert!(shell_name("winver.exe").to_lowercase().ends_with(r"\system32\winver.exe"));
    }

    #[test]
    fn loads_a_sharp_icon() {
        super::super::watch::init_com();
        let icon = load("C:\\Windows\\explorer.exe", 128).unwrap();
        assert!(icon.width >= 128, "got {}", icon.width);
        assert!(icon.bgra.chunks_exact(4).any(|p| p[3] == 255) && icon.bgra.chunks_exact(4).any(|p| p[3] == 0));
    }
}
