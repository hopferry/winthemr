//! Fonts and text layout.
use super::{Gfx, ThemeCtx};
use anyhow::Result;
use std::{cell::{OnceCell, RefCell}, collections::HashSet, path::{Path, PathBuf}};
use windows::{core::{w, Interface, BOOL, HSTRING}, Win32::Graphics::DirectWrite::*, Win32::Graphics::Gdi::AddFontMemResourceEx};
use winthemr_theme::TextStyle;

#[derive(PartialEq, Eq, Hash, Clone)]
pub struct FormatKey { font: String, size: u32, weight: u32, italic: bool, align: u8, valign: u8, wrap: bool, leading: u32 }

pub struct Fonts {
    system: IDWriteFontCollection,
    /// Fonts shipped inside the theme, for as long as it is showing.
    theme: RefCell<Option<IDWriteFontCollection1>>,
    /// The fonts that ship with WinThemr, read when one is first used.
    own: OnceCell<Option<IDWriteFontCollection>>,
    dwrite: IDWriteFactory5,
    missing: RefCell<HashSet<String>>,
}

impl Fonts {
    pub fn new(dwrite: &IDWriteFactory5) -> Result<Self> {
        let mut system = None;
        unsafe { dwrite.cast::<IDWriteFactory>()?.GetSystemFontCollection(&mut system, false)?; }
        Ok(Self { system: system.ok_or_else(|| anyhow::anyhow!("no fonts"))?, theme: RefCell::default(), own: OnceCell::new(), dwrite: dwrite.clone(), missing: RefCell::default() })
    }

    /// Loads every font in the theme's `assets` folder, if there are any.
    pub fn load_theme(&self, dwrite: &IDWriteFactory5, root: &Path) {
        let files = font_files(&root.join("assets"));
        let loaded = (!files.is_empty()).then(|| unsafe {
            let builder = dwrite.CreateFontSetBuilder()?;
            for file in &files {
                let file = dwrite.CreateFontFileReference(&HSTRING::from(file.as_os_str()), None)?;
                // One broken font must not hide the others.
                let _ = builder.AddFontFile(&file);
            }
            dwrite.CreateFontCollectionFromFontSet(&builder.CreateFontSet()?)
        });
        *self.theme.borrow_mut() = loaded.and_then(|r: windows::core::Result<_>| r.ok());
        self.missing.borrow_mut().clear();
    }

    /// The first font of these that exists: in the theme, then in Windows.
    fn find(&self, wanted: &str) -> (String, IDWriteFontCollection) {
        if let Some(theme) = self.theme.borrow().as_ref().and_then(|t| t.cast::<IDWriteFontCollection>().ok()) {
            if has(&theme, wanted) { return (wanted.into(), theme); }
        }
        let fallbacks: &[&str] = if wanted.contains("Icons") || wanted.contains("MDL2") { &["Segoe Fluent Icons", "Segoe MDL2 Assets"] }
            else { &["Segoe UI Variable Display", "Segoe UI"] };
        for name in std::iter::once(wanted).chain(fallbacks.iter().copied()) {
            if self.missing.borrow().contains(name) { continue; }
            if has(&self.system, name) { return (name.into(), self.system.clone()); }
            if let Some(own) = self.own.get_or_init(|| built_in(&self.dwrite).inspect_err(|e| crate::log!("fonts: {e:#}")).ok()) { if has(own, name) { return (name.into(), own.clone()); } }
            self.missing.borrow_mut().insert(name.into());
        }
        ("Segoe UI".into(), self.system.clone())
    }
}

fn built_in(dwrite: &IDWriteFactory5) -> Result<IDWriteFontCollection> {
    unsafe {
        let loader = dwrite.CreateInMemoryFontFileLoader()?;
        dwrite.RegisterFontFileLoader(&loader)?;
        let builder = dwrite.CreateFontSetBuilder()?;
        for (name, bytes) in winthemr_theme::builtin::fonts() {
            // Naming an owner stops DirectWrite from copying what lives forever anyway.
            let file = loader.CreateInMemoryFontFileReference(dwrite, bytes.as_ptr().cast(), bytes.len() as u32, dwrite)?;
            if let Err(e) = builder.AddFontFile(&file) { crate::log!("font {name}: {}", e.message()); }
        }
        Ok(dwrite.CreateFontCollectionFromFontSet(&builder.CreateFontSet()?)?.cast()?)
    }
}

/// Lets ordinary Windows text boxes of this program use our fonts too.
pub fn share_with_gdi() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| for (_, bytes) in winthemr_theme::builtin::fonts() {
        let mut count = 0;
        unsafe { AddFontMemResourceEx(bytes.as_ptr().cast(), bytes.len() as u32, None, &mut count); }
    });
}

fn has(fonts: &IDWriteFontCollection, name: &str) -> bool {
    let (mut index, mut exists) = (0, BOOL(0));
    unsafe { fonts.FindFamilyName(&HSTRING::from(name), &mut index, &mut exists).is_ok() && exists.as_bool() }
}

fn font_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    entries.flatten().flat_map(|e| {
        let path = e.path();
        if path.is_dir() { return font_files(&path); }
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext == "ttf" || ext == "otf" { vec![path] } else { vec![] }
    }).collect()
}

/// Lays text out in a box. `wrap` breaks long lines; otherwise they are cut
/// with an ellipsis when they do not fit.
pub fn layout(gfx: &Gfx, _theme: &ThemeCtx, text: &str, width: f32, height: f32, style: &TextStyle, wrap: bool) -> Result<IDWriteTextLayout> {
    let key = FormatKey { font: style.font.clone(), size: (style.size.clamp(1.0, 2000.0) * 100.0) as u32, weight: style.weight.clamp(1, 999), italic: style.italic,
        align: match style.align.as_str() { "center" => 1, "right" => 2, _ => 0 },
        valign: match style.valign.as_str() { "top" => 0, "bottom" => 2, _ => 1 }, wrap, leading: (style.line_height.clamp(0.0, 5.0) * 100.0) as u32 };
    unsafe {
        let cached = gfx.formats.borrow().get(&key).cloned();
        let format = match cached {
            Some(f) => f,
            None => {
                let f = create_format(gfx, &key)?;
                gfx.formats.borrow_mut().insert(key, f.clone());
                f
            }
        };
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let layout = gfx.dwrite.CreateTextLayout(&utf16, &format, width.max(1.0), height.max(1.0))?;
        if style.letter_spacing != 0.0 {
            layout.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(0.0, style.letter_spacing, 0.0, DWRITE_TEXT_RANGE { startPosition: 0, length: utf16.len() as u32 })?;
        }
        if style.tabular {
            let figures = gfx.dwrite.CreateTypography()?;
            figures.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 })?;
            layout.SetTypography(&figures, DWRITE_TEXT_RANGE { startPosition: 0, length: utf16.len() as u32 })?;
        }
        Ok(layout)
    }
}

unsafe fn create_format(gfx: &Gfx, key: &FormatKey) -> Result<IDWriteTextFormat> {
    let (family, collection) = gfx.fonts.find(&key.font);
    unsafe {
        let f = gfx.dwrite.CreateTextFormat(&HSTRING::from(family), &collection, DWRITE_FONT_WEIGHT(key.weight as i32),
            if key.italic { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL }, DWRITE_FONT_STRETCH_NORMAL, key.size as f32 / 100.0, w!(""))?;
        f.SetTextAlignment([DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_TRAILING][key.align as usize])?;
        f.SetParagraphAlignment([DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_FAR][key.valign as usize])?;
        if key.leading > 0 {
            let line = key.size as f32 / 100.0 * key.leading as f32 / 100.0;
            f.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, line, line * 0.8)?;
        }
        if key.wrap { f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?; } else {
            f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let sign = gfx.dwrite.CreateEllipsisTrimmingSign(&f)?;
            f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &sign)?;
        }
        Ok(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The family names people write in a theme; see docs/THEMES.md.
    const FAMILIES: [&str; 15] = ["Averia Serif Libre", "IM FELL Double Pica", "Grenze Gotisch", "Shrikhand", "League Gothic", "Antonio", "B612", "Zilla Slab",
        "Cutive Mono", "Jersey 15", "Grand Hotel", "Federo", "Mynerve", "Hammersmith One", "Londrina Solid"];
    #[test]
    fn built_in_fonts_are_found_by_family() {
        let dwrite: IDWriteFactory5 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.unwrap();
        let fonts = built_in(&dwrite).unwrap();
        for name in FAMILIES { assert!(has(&fonts, name), "{name}"); }
        assert!(!has(&fonts, "Segoe UI"));
    }
}
