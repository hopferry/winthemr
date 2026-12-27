//! Icons ready to draw, shared by the dock and Start.
use super::icon::{IconImage, IconLoader};
use crate::render::{Cx, Gfx, Poster};
use std::collections::HashMap;
use std::rc::Rc;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

/// Sent to the component when an icon arrived; pass it to `Icons::loaded`.
pub struct IconLoaded {
    key: (String, u32),
    image: Option<IconImage>,
}

enum Entry {
    Loading,
    Ready(ID2D1Bitmap1),
    Missing,
}

/// What `Icons::get` knows about an icon.
pub enum Icon<'a> {
    Ready(&'a ID2D1Bitmap1),
    /// Will arrive as a message; draw nothing yet.
    Loading,
    /// There is none; draw a letter instead.
    Missing,
}

pub struct Icons {
    component: &'static str,
    loader: Option<(IconLoader, Poster)>,
    gfx: Option<Rc<Gfx>>,
    map: HashMap<(String, u32), Entry>,
}

impl Icons {
    pub fn new(component: &'static str) -> Self {
        Self { component, loader: None, gfx: None, map: HashMap::new() }
    }

    /// Call from `apply`: a new graphics device cannot use old pictures.
    pub fn attach(&mut self, cx: &Cx) {
        if !self.gfx.as_ref().is_some_and(|g| Rc::ptr_eq(g, &cx.gfx)) {
            self.map.clear();
            self.gfx = Some(cx.gfx.clone());
        }
        self.loader.get_or_insert_with(|| (IconLoader::new(), cx.poster.clone()));
    }

    /// `target` is an app id or a path; `px` the size on screen.
    pub fn get(&mut self, target: &str, px: f32) -> Icon<'_> {
        // A few sizes only, so magnifying does not load each icon many times.
        let size = [32, 48, 64, 96, 128, 256].into_iter().find(|s| *s as f32 >= px).unwrap_or(256);
        let key = (target.to_string(), size);
        if !self.map.contains_key(&key) {
            if let Some((loader, poster)) = &self.loader {
                let (poster, component, answer) = (poster.clone(), self.component, key.clone());
                loader.request(target, size, move |image| poster.to(component, IconLoaded { key: answer, image }));
                self.map.insert(key.clone(), Entry::Loading);
            }
        }
        match self.map.get(&key) {
            Some(Entry::Ready(bitmap)) => Icon::Ready(bitmap),
            Some(Entry::Missing) => Icon::Missing,
            _ => Icon::Loading,
        }
    }

    pub fn loaded(&mut self, icon: IconLoaded) {
        let Some(gfx) = &self.gfx else { return };
        let entry = icon.image.and_then(|i| gfx.bitmap_from_bgra(i.width, i.height, &i.bgra).ok()).map_or(Entry::Missing, Entry::Ready);
        self.map.insert(icon.key, entry);
    }

    /// Forgets everything, for example when apps were installed or updated.
    pub fn clear(&mut self) {
        self.map.clear();
    }
}
