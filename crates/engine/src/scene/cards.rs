//! Actors made of widget layers: labels, tiles, clocks. Drawn by the widgets'
//! own code, so everything a widget can show works on a stage too.
use super::show::Around;
use crate::{render::*, sources, widgets::{draw, place, values::{LayerValues, Shown}}};
use std::collections::BTreeSet;
use windows_numerics::Matrix3x2;
use winthemr_theme::{binding::{Refresh, Template}, scene::{Actor, Look}, Action, Content, Widget};

pub struct Card {
    widget: Widget,
    values: Vec<LayerValues>,
    pub refresh: Refresh,
    pub glass: bool,
    /// Changes when it looks different.
    pub version: u32,
    /// How far it draws past its box, in stage units.
    pub overflow: f32,
}

impl Card {
    pub fn new(a: &Actor) -> Option<Self> {
        let Look::Layers { layers } = &a.look else { return None };
        let widget = Widget { id: a.id.clone(), name: a.name.clone(), width: a.width, height: a.height, layers: layers.iter().take(100).cloned().collect(), ..Default::default() };
        let values: Vec<_> = widget.layers.iter().map(LayerValues::new).collect();
        let refresh = values.iter().zip(&widget.layers).map(|(v, l)| v.refresh(l)).fold(Refresh::Never, Refresh::max);
        let reach = widget.layers.iter().map(place::reach).reduce(|a, b| a.union(&b)).unwrap_or_default();
        let overflow = (-reach.x).max(-reach.y).max(reach.right() - a.width).max(reach.bottom() - a.height).max(0.0);
        Some(Self { refresh, glass: draw::uses_glass(&widget), values, version: 0, overflow, widget })
    }
    pub fn sources(&self, all: &mut BTreeSet<String>) { all.extend(self.values.iter().flat_map(|v| v.sources()).map(String::from)); }
    pub fn has_launcher(&self) -> bool { self.widget.layers.iter().any(|l| matches!(l.content, Content::Launcher { .. })) }
    pub fn hears(&self) -> bool { self.widget.layers.iter().any(|l| matches!(l.content, Content::Visualizer { .. })) }
    pub fn moves(&self, hover: bool) -> bool { self.widget.layers.iter().zip(&self.values).any(|(l, v)| v.shown != Shown::Hidden && draw::moves(l, hover)) }

    pub fn update(&mut self, look: &Around, tick: bool) -> bool {
        let mut changed = false;
        for (l, v) in self.widget.layers.iter().zip(&mut self.values) { changed |= v.update(l, look, tick); }
        if changed { self.version += 1; }
        changed
    }

    /// `k` is DIPs per stage unit; `center` is in DIPs.
    pub fn draw(&self, p: &Painter, center: (f32, f32), k: (f32, f32), rotation: f32, around: &Surroundings, hover: bool) {
        let scene = draw::Scene { time: around.time, hover, hour: sources::local_now().hour, bands: around.bands, note: &|_| None, icon: around.icon };
        let place = Matrix3x2::scale(k.0, k.1) * Matrix3x2::rotation(rotation) * Matrix3x2::translation(center.0, center.1);
        p.with_transform(place, |p| draw::widget(p, &self.widget, &self.values, &scene, (0.0, 0.0)));
    }

    /// The layers that can be seen at a place in stage units from the top left.
    fn layers_at(&self, x: f32, y: f32) -> impl Iterator<Item = &winthemr_theme::Layer> {
        self.widget.layers.iter().zip(&self.values).rev().filter(move |(l, v)| v.shown != Shown::Hidden && l.opacity > 0.05 && RectF::new(l.x, l.y, l.width, l.height).contains(x, y)).map(|(l, _)| l)
    }
    pub fn is_solid(&self, x: f32, y: f32) -> bool { self.layers_at(x, y).next().is_some() }
    pub fn action_at(&self, x: f32, y: f32) -> Option<Action> {
        self.layers_at(x, y).find_map(|l| {
            if let Content::Launcher { items, icon_size, columns } = &l.content {
                let area = RectF::new(l.x, l.y, l.width, l.height);
                if let Some((i, _)) = draw::launcher_cells(items, *icon_size, *columns, area).into_iter().find(|(_, r)| r.inflate(4.0).contains(x, y)) { return Some(i.action.clone()); }
            }
            l.on_click.clone().filter(|a| *a != Action::None)
        })
    }
}

/// What the cards of one frame share.
pub struct Surroundings<'a> { pub time: f32, pub bands: Option<[f32; sources::audio::BANDS]>, pub icon: &'a dyn Fn(&str, f32) -> Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap1> }

/// `Actor::visible`, parsed once.
pub fn condition(a: &Actor) -> Option<Template> { a.visible.as_deref().filter(|v| !v.trim().is_empty()).map(Template::parse_or_plain) }
