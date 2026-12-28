//! Where everything in Start goes. No drawing here: a scene is a list of
//! rectangles, which is also what the mouse and the arrow keys work on.
use super::entries::Entries;
use super::session::Power;
use crate::render::RectF;
use winthemr_theme::StartMenu;

/// Room around the panel for its shadow.
pub const EDGE: f32 = 24.0;
const PAD: f32 = 24.0;
const ROW: f32 = 46.0;
const FOOTER: f32 = 64.0;
const SEARCH: f32 = 44.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout { #[default] Grid, List, Launchpad, Tiles, Spotlight, Radial }

impl Layout {
    pub fn parse(name: &str) -> Self {
        match name {
            "list" => Self::List, "launchpad" => Self::Launchpad, "tiles" => Self::Tiles, "spotlight" => Self::Spotlight, "radial" => Self::Radial,
            _ => Self::Grid,
        }
    }
    pub fn covers_screen(self) -> bool { self == Self::Launchpad }
    /// How many search results it has room for.
    pub fn results(self) -> usize { match self { Self::Launchpad => 21, Self::Radial => 10, Self::Spotlight => 7, _ => 9 } }
}

#[derive(Debug, Clone, PartialEq)]
pub enum What {
    Entry(usize),
    Heading(String),
    /// Text that explains something, such as "Nothing found".
    Note(String),
    Search,
    User,
    /// Opens the power choices.
    PowerButton,
    Power(Power),
    Confirm(Power),
    Cancel,
    ToggleAll,
    /// Page dot of the launchpad.
    Page(usize),
    /// Background of the power choices.
    Card,
    /// The middle of the wheel: the chosen name or the typed text.
    Hub,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style { Icon, Row, Tile(usize), Orb, Plain }

#[derive(Debug, Clone, PartialEq)]
pub struct Node { pub rect: RectF, pub what: What, pub style: Style, pub scrolls: bool }

impl Node {
    pub fn can_focus(&self) -> bool {
        !matches!(self.what, What::Heading(_) | What::Note(_) | What::Search | What::Card | What::Hub | What::Page(_))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    /// Background panel; none for the launchpad and the wheel.
    pub panel: Option<RectF>,
    pub nodes: Vec<Node>,
    /// Scrolling content is cut off outside this.
    pub clip: RectF,
    /// How far it can scroll, and by how much per page (launchpad).
    pub max_scroll: f32,
    pub page: Option<f32>,
    /// Nodes from here on are a small dialog; the rest waits.
    pub dialog: Option<usize>,
}

pub struct Input<'a> {
    pub layout: Layout,
    pub menu: &'a StartMenu,
    pub entries: &'a Entries,
    /// `None` while nothing is typed.
    pub results: Option<&'a [usize]>,
    pub show_all: bool,
    pub scroll: f32,
    pub power_open: bool,
    pub confirm: Option<Power>,
}

/// Lays Start out in a window of `w` x `h` DIPs.
pub fn build(input: &Input, w: f32, h: f32) -> Scene {
    let mut s = Builder { scene: Scene::default(), input };
    match input.layout {
        Layout::Grid | Layout::Tiles | Layout::List => s.panel(w, h),
        Layout::Launchpad => s.launchpad(w, h),
        Layout::Spotlight => s.spotlight(w),
        Layout::Radial => s.radial(w, h),
    }
    s.power_dialog(w, h);
    s.scene
}

struct Builder<'a> { scene: Scene, input: &'a Input<'a> }

impl Builder<'_> {
    fn add(&mut self, rect: RectF, what: What, style: Style) { self.scene.nodes.push(Node { rect, what, style, scrolls: false }); }
    fn add_scrolling(&mut self, rect: RectF, what: What, style: Style) {
        self.scene.nodes.push(Node { rect: rect.offset(0.0, -self.input.scroll), what, style, scrolls: true });
    }

    fn panel(&mut self, w: f32, h: f32) {
        let menu = self.input.menu;
        let panel = RectF::new(EDGE, EDGE, w - 2.0 * EDGE, h - 2.0 * EDGE);
        self.scene.panel = Some(panel);
        let mut area = panel.inflate(-PAD);
        if menu.show_search {
            self.add(RectF::new(area.x, area.y, area.w, SEARCH), What::Search, Style::Plain);
            area = cut_top(area, SEARCH + 16.0);
        }
        let footer = RectF::new(area.x, area.bottom() - FOOTER + PAD, area.w, FOOTER - 20.0);
        if menu.show_user || menu.show_power { area.h -= FOOTER - 8.0; }
        self.content(area);
        // Last, so the Tab key reaches it after the apps.
        if menu.show_user { self.add(RectF::new(footer.x, footer.y, footer.w * 0.6, footer.h), What::User, Style::Plain); }
        if menu.show_power { self.add(RectF::new(footer.right() - footer.h, footer.y, footer.h, footer.h), What::PowerButton, Style::Plain); }
    }

    fn content(&mut self, area: RectF) {
        let (menu, input) = (self.input.menu, self.input);
        if let Some(results) = input.results { return self.results(area, results); }
        match input.layout {
            Layout::List => {
                let side = (area.w * 0.4).clamp(150.0, 280.0);
                self.all_apps(RectF::new(area.x, area.y, area.w - side - 16.0, area.h));
                self.side(RectF::new(area.right() - side, area.y, side, area.h));
            }
            _ if input.show_all => {
                self.header(area, "All apps");
                self.all_apps(cut_top(area, 40.0));
            }
            layout => {
                self.header(area, "Pinned");
                let mut body = cut_top(area, 40.0);
                let recent = input.entries.recent.clone().take(6);
                let height = 36.0 + recent.len().div_ceil(2) as f32 * ROW;
                // Pins matter more: recent files only get what is left.
                let show_recent = menu.show_recent && recent.len() > 0 && body.h - height > menu.icon_size + 60.0;
                let at = body.bottom() - height;
                if show_recent { body.h -= height + 8.0; }
                if layout == Layout::Tiles { self.tiles(body) } else { self.icons(body) }
                if show_recent {
                    self.add(RectF::new(area.x, at, area.w, 28.0), What::Heading("Recent".into()), Style::Plain);
                    let half = area.w / 2.0;
                    for (n, i) in recent.enumerate() {
                        self.add(RectF::new(area.x + (n % 2) as f32 * half, at + 34.0 + (n / 2) as f32 * ROW, half - 4.0, ROW - 2.0), What::Entry(i), Style::Row);
                    }
                }
            }
        }
    }

    fn header(&mut self, area: RectF, title: &str) {
        self.add(RectF::new(area.x, area.y, area.w * 0.6, 30.0), What::Heading(title.into()), Style::Plain);
        self.add(RectF::new(area.right() - 104.0, area.y, 104.0, 30.0), What::ToggleAll, Style::Plain);
    }

    fn scrolling(&mut self, clip: RectF, content: f32) {
        self.scene.clip = clip;
        self.scene.max_scroll = (content - clip.h).max(0.0);
    }

    fn icons(&mut self, area: RectF) {
        let columns = self.input.menu.columns.clamp(3, 10) as usize;
        let (cw, ch) = (area.w / columns as f32, self.input.menu.icon_size.clamp(24.0, 96.0) + 46.0);
        for (n, i) in self.input.entries.pinned.clone().enumerate() {
            self.add_scrolling(RectF::new(area.x + (n % columns) as f32 * cw, area.y + (n / columns) as f32 * ch, cw, ch), What::Entry(i), Style::Icon);
        }
        self.scrolling(area, self.input.entries.pinned.len().div_ceil(columns) as f32 * ch);
    }

    /// Mixed sizes, packed row by row into the first free place.
    fn tiles(&mut self, area: RectF) {
        const GAP: f32 = 8.0;
        let columns = self.input.menu.columns.clamp(4, 8) as usize;
        let unit = (area.w + GAP) / columns as f32;
        let mut taken: Vec<Vec<bool>> = vec![];
        let mut rows = 0;
        for (n, i) in self.input.entries.pinned.clone().enumerate() {
            let (tw, th) = match n % 11 { 0 => (2, 2), 3 | 8 => (2, 1), _ => (1, 1) };
            let (x, y) = first_free(&mut taken, columns, tw, th);
            rows = rows.max(y + th);
            let rect = RectF::new(area.x + x as f32 * unit, area.y + y as f32 * unit, tw as f32 * unit - GAP, th as f32 * unit - GAP);
            self.add_scrolling(rect, What::Entry(i), Style::Tile(n));
        }
        self.scrolling(area, rows as f32 * unit);
    }

    /// Every app under its first letter.
    fn all_apps(&mut self, area: RectF) {
        let mut y = area.y;
        let mut letter = None;
        for i in self.input.entries.apps.clone() {
            let first = first_letter(&self.input.entries.list[i].name);
            if letter != Some(first) {
                letter = Some(first);
                self.add_scrolling(RectF::new(area.x + 8.0, y, area.w - 8.0, 32.0), What::Heading(first.to_string()), Style::Plain);
                y += 32.0;
            }
            self.add_scrolling(RectF::new(area.x, y, area.w - 6.0, ROW - 4.0), What::Entry(i), Style::Row);
            y += ROW - 2.0;
        }
        self.scrolling(area, y - area.y);
    }

    /// The right half of the list layout.
    fn side(&mut self, area: RectF) {
        let entries = self.input.entries;
        let mut y = area.y;
        let recent = if self.input.menu.show_recent { entries.recent.len().min(4) } else { 0 };
        let room = area.h - if recent > 0 { 40.0 + recent as f32 * ROW } else { 0.0 };
        for (title, items, max) in [("Pinned", entries.pinned.clone(), ((room - 32.0) / ROW) as usize), ("Recent", entries.recent.clone(), recent)] {
            if items.is_empty() || max == 0 { continue; }
            self.add(RectF::new(area.x + 8.0, y, area.w, 28.0), What::Heading(title.into()), Style::Plain);
            y += 32.0;
            for i in items.take(max) {
                self.add(RectF::new(area.x, y, area.w, ROW - 4.0), What::Entry(i), Style::Row);
                y += ROW - 2.0;
            }
            y += 8.0;
        }
    }

    fn results(&mut self, area: RectF, results: &[usize]) {
        if results.is_empty() { return self.add(RectF::new(area.x, area.y + 40.0, area.w, 60.0), What::Note("Nothing found. Try fewer letters.".into()), Style::Plain); }
        self.add(RectF::new(area.x, area.y, area.w, 28.0), What::Heading("Best match".into()), Style::Plain);
        let mut y = area.y + 34.0;
        for (n, i) in results.iter().enumerate() {
            let height = if n == 0 { 64.0 } else { ROW };
            if y + height > area.bottom() { break; }
            self.add(RectF::new(area.x, y, area.w, height - 4.0), What::Entry(*i), Style::Row);
            y += height + if n == 0 { 6.0 } else { 0.0 };
        }
    }

    fn launchpad(&mut self, w: f32, h: f32) {
        let (menu, input) = (self.input.menu, self.input);
        let top = (h * 0.06).clamp(24.0, 72.0);
        if menu.show_search { self.add(RectF::new(w / 2.0 - 170.0, top, 340.0, SEARCH - 4.0), What::Search, Style::Plain); }
        let area = RectF::new(w * 0.08, top + SEARCH + 28.0, w * 0.84, h - top - SEARCH - 28.0 - 84.0);
        let icon = (menu.icon_size * 1.6).clamp(48.0, 128.0);
        let columns = (area.w / (icon + 56.0)).floor().clamp(3.0, menu.columns.max(7) as f32) as usize;
        let rows = (area.h / (icon + 58.0)).floor().max(1.0) as usize;
        let (cw, ch) = (area.w / columns as f32, area.h / rows as f32);
        let all = input.entries.pinned_first();
        let shown = input.results.unwrap_or(&all);
        if shown.is_empty() { self.add(RectF::new(0.0, h * 0.4, w, 60.0), What::Note("Nothing found. Try fewer letters.".into()), Style::Plain); }
        for (n, i) in shown.iter().enumerate() {
            let (page, n) = (n / (columns * rows), n % (columns * rows));
            let x = area.x + (n % columns) as f32 * cw + page as f32 * w - input.scroll;
            let rect = RectF::new(x, area.y + (n / columns) as f32 * ch, cw, ch);
            self.scene.nodes.push(Node { rect, what: What::Entry(*i), style: Style::Icon, scrolls: true });
        }
        let pages = shown.len().div_ceil(columns * rows).max(1);
        (self.scene.clip, self.scene.page, self.scene.max_scroll) = (RectF::new(0.0, area.y, w, area.h), Some(w), (pages - 1) as f32 * w);
        if pages > 1 {
            let x0 = w / 2.0 - pages as f32 * 10.0;
            for page in 0..pages { self.add(RectF::new(x0 + page as f32 * 20.0, h - 56.0, 20.0, 20.0), What::Page(page), Style::Plain); }
        }
        if menu.show_user { self.add(RectF::new(32.0, h - 72.0, 260.0, 44.0), What::User, Style::Plain); }
        if menu.show_power { self.add(RectF::new(w - 76.0, h - 72.0, 44.0, 44.0), What::PowerButton, Style::Plain); }
    }

    fn spotlight(&mut self, w: f32) {
        let input = self.input;
        let (x, width) = (EDGE, w - 2.0 * EDGE);
        self.add(RectF::new(x + 12.0, EDGE + 10.0, width - 24.0, 52.0), What::Search, Style::Plain);
        let mut y = EDGE + 76.0;
        match input.results {
            Some([]) => { self.add(RectF::new(x, y, width, 52.0), What::Note("Nothing found. Try fewer letters.".into()), Style::Plain); y += 60.0; }
            Some(results) => {
                for i in results.iter().take(Layout::Spotlight.results()) {
                    self.add(RectF::new(x + 10.0, y, width - 20.0, ROW), What::Entry(*i), Style::Row);
                    y += ROW + 2.0;
                }
                y += 8.0;
            }
            None => {
                let size = input.menu.icon_size.clamp(24.0, 64.0) + 46.0;
                let fit = ((width - 20.0) / (size + 6.0)).floor().max(1.0);
                let cell = (width - 20.0) / fit;
                for (n, i) in input.entries.pinned.clone().take(fit as usize).enumerate() {
                    self.add(RectF::new(x + 10.0 + n as f32 * cell, y, cell, size), What::Entry(i), Style::Icon);
                }
                if !input.entries.pinned.is_empty() { y += size + 8.0; }
            }
        }
        self.scene.panel = Some(RectF::new(x, EDGE, width, y - EDGE));
    }

    fn radial(&mut self, w: f32, h: f32) {
        let (menu, input) = (self.input.menu, self.input);
        let (cx, cy) = (w / 2.0, h / 2.0);
        let orb = (menu.icon_size * 1.75).clamp(48.0, 110.0);
        let radius = cx.min(cy) - orb / 2.0 - 26.0;
        let pinned: Vec<usize> = input.entries.pinned.clone().collect();
        let shown = input.results.unwrap_or(&pinned);
        let count = shown.len().min(((radius * std::f32::consts::TAU) / (orb + 12.0)) as usize).min(12);
        let hub = (radius - orb / 2.0 - 18.0) * 0.82;
        self.add(RectF::new(cx - hub, cy - hub, hub * 2.0, hub * 2.0), What::Hub, Style::Plain);
        for (n, i) in shown.iter().take(count).enumerate() {
            let angle = n as f32 / count as f32 * std::f32::consts::TAU;
            let (x, y) = (cx + angle.sin() * radius, cy - angle.cos() * radius);
            self.add(RectF::new(x - orb / 2.0, y - orb / 2.0, orb, orb), What::Entry(*i), Style::Orb);
        }
        if menu.show_power { self.add(RectF::new(cx - 20.0, cy + hub - 58.0, 40.0, 40.0), What::PowerButton, Style::Plain); }
    }

    /// The power choices, or the question before closing everything.
    fn power_dialog(&mut self, w: f32, h: f32) {
        let input = self.input;
        if !input.power_open && input.confirm.is_none() { return; }
        let anchor = self.scene.nodes.iter().find(|n| n.what == What::PowerButton).map(|n| n.rect);
        let choices: Vec<Power> = Power::ALL.into_iter().filter(|p| p.is_available()).collect();
        let (cw, ch) = if input.confirm.is_some() { (300.0, 150.0) } else { (180.0, choices.len() as f32 * 42.0 + 12.0) };
        let bounds = self.scene.panel.unwrap_or(RectF::new(0.0, 0.0, w, h));
        let (x, y) = match anchor {
            Some(a) if input.layout != Layout::Radial => (a.right() - cw, a.y - ch - 8.0),
            _ => (bounds.center().0 - cw / 2.0, if input.layout == Layout::Spotlight { bounds.y + 80.0 } else { h / 2.0 - ch / 2.0 }),
        };
        let card = RectF::new(x.clamp(8.0, (w - cw - 8.0).max(8.0)), y.clamp(8.0, (h - ch - 8.0).max(8.0)), cw, ch);
        self.scene.dialog = Some(self.scene.nodes.len());
        self.add(card, What::Card, Style::Plain);
        if let Some(power) = input.confirm {
            self.add(RectF::new(card.x + 18.0, card.y + 14.0, cw - 36.0, 24.0), What::Heading(format!("{}?", power.label())), Style::Plain);
            self.add(RectF::new(card.x + 18.0, card.y + 42.0, cw - 36.0, 44.0), What::Note("This closes your apps. They can still ask you to save.".into()), Style::Plain);
            let half = (cw - 46.0) / 2.0;
            self.add(RectF::new(card.x + 18.0, card.bottom() - 52.0, half, 36.0), What::Cancel, Style::Plain);
            self.add(RectF::new(card.x + 28.0 + half, card.bottom() - 52.0, half, 36.0), What::Confirm(power), Style::Plain);
        } else {
            for (n, power) in choices.into_iter().enumerate() {
                self.add(RectF::new(card.x + 6.0, card.y + 6.0 + n as f32 * 42.0, cw - 12.0, 40.0), What::Power(power), Style::Row);
            }
        }
    }
}

fn cut_top(r: RectF, by: f32) -> RectF { RectF::new(r.x, r.y + by, r.w, (r.h - by).max(0.0)) }

fn first_letter(name: &str) -> char {
    name.chars().next().filter(|c| c.is_alphabetic()).and_then(|c| c.to_uppercase().next()).unwrap_or('#')
}

fn first_free(taken: &mut Vec<Vec<bool>>, columns: usize, w: usize, h: usize) -> (usize, usize) {
    for y in 0.. {
        while taken.len() < y + h { taken.push(vec![false; columns]); }
        for x in 0..=columns - w {
            if (y..y + h).all(|r| taken[r][x..x + w].iter().all(|t| !t)) {
                (y..y + h).for_each(|r| taken[r][x..x + w].fill(true));
                return (x, y);
            }
        }
    }
    unreachable!()
}

impl Scene {
    /// Nodes that react now: all of them, or only the dialog's.
    fn live(&self) -> impl Iterator<Item = (usize, &Node)> { self.nodes.iter().enumerate().skip(self.dialog.unwrap_or(0)) }

    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.live().filter(|(_, n)| (n.can_focus() || matches!(n.what, What::Page(_))) && n.rect.contains(x, y) && (!n.scrolls || self.clip.contains(x, y))).map(|(i, _)| i).last()
    }

    pub fn first(&self) -> Option<usize> { self.live().find(|(_, n)| n.can_focus() && matches!(n.what, What::Entry(_) | What::Cancel | What::Power(_))).map(|(i, _)| i) }

    /// The nearest thing in a direction, preferring what is straight ahead.
    pub fn step(&self, from: usize, dx: f32, dy: f32) -> Option<usize> {
        let (fx, fy) = self.nodes.get(from)?.rect.center();
        self.live()
            .filter(|(i, n)| *i != from && n.can_focus())
            .filter_map(|(i, n)| {
                let a = self.nodes[from].rect;
                let (x, y) = n.rect.center();
                let ahead = (x - fx) * dx + (y - fy) * dy;
                // Things that overlap sideways count as straight ahead.
                let aside = if dx != 0.0 { gap(a.y, a.bottom(), n.rect.y, n.rect.bottom()) + (y - fy).abs() * 0.3 } else { gap(a.x, a.right(), n.rect.x, n.rect.right()) + (x - fx).abs() * 0.3 };
                (ahead > 1.0).then_some((ahead + aside * 3.0, i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    pub fn next(&self, from: Option<usize>, back: bool) -> Option<usize> {
        let all: Vec<usize> = self.live().filter(|(_, n)| n.can_focus()).map(|(i, _)| i).collect();
        let at = from.and_then(|f| all.iter().position(|i| *i == f));
        let to = match (at, back) { (None, false) => 0, (None, true) => all.len().checked_sub(1)?, (Some(a), false) => (a + 1) % all.len(), (Some(a), true) => (a + all.len() - 1) % all.len() };
        all.get(to).copied()
    }

    /// The scroll position that shows a node, given the current one.
    pub fn reveal(&self, node: usize, scroll: f32) -> f32 {
        let Some(n) = self.nodes.get(node).filter(|n| n.scrolls) else { return scroll };
        if let Some(width) = self.page { return (((n.rect.center().0 + scroll) / width).floor() * width).clamp(0.0, self.max_scroll); }
        let up = (self.clip.y - n.rect.y).max(0.0);
        let down = (n.rect.bottom() - self.clip.bottom()).max(0.0);
        (scroll - up + down).clamp(0.0, self.max_scroll)
    }
}

fn gap(a0: f32, a1: f32, b0: f32, b1: f32) -> f32 { (b0 - a1).max(a0 - b1).max(0.0) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{recent::Recent, App};
    use crate::dock::items::pin_for;

    fn entries() -> Entries {
        let apps: Vec<App> = (0..60).map(|i| App { id: format!("app{i}"), name: format!("{}{i} app", (b'A' + (i % 26) as u8) as char), exe: None }).collect();
        let mut apps = apps;
        apps.sort_by_key(|a| a.name.clone());
        let pins: Vec<_> = apps[..14].iter().map(pin_for).collect();
        let recent: Vec<_> = (0..5).map(|i| Recent { name: format!("file{i}.txt"), target: format!("C:\\{i}") }).collect();
        Entries::new(&pins, &[], &apps, &recent, None)
    }

    fn scene(layout: Layout, change: impl FnOnce(&mut Input)) -> Scene {
        let (menu, entries) = (StartMenu::default(), entries());
        let mut input = Input { layout, menu: &menu, entries: &entries, results: None, show_all: false, scroll: 0.0, power_open: false, confirm: None };
        change(&mut input);
        let (w, h) = if layout == Layout::Launchpad { (1280.0, 800.0) } else { (688.0, 768.0) };
        build(&input, w, h)
    }
    const ALL: [Layout; 6] = [Layout::Grid, Layout::List, Layout::Launchpad, Layout::Tiles, Layout::Spotlight, Layout::Radial];

    #[test]
    fn every_layout_shows_apps_without_overlap() {
        for layout in ALL {
            let s = scene(layout, |_| {});
            let shown: Vec<_> = s.nodes.iter().filter(|n| matches!(n.what, What::Entry(_))).collect();
            assert!(shown.len() >= 5, "{layout:?} shows {}", shown.len());
            for (i, a) in shown.iter().enumerate() {
                for b in &shown[i + 1..] {
                    let (x, y) = (a.rect.right().min(b.rect.right()) - a.rect.x.max(b.rect.x), a.rect.bottom().min(b.rect.bottom()) - a.rect.y.max(b.rect.y));
                    assert!(x < 0.5 || y < 0.5 || a.scrolls != b.scrolls, "{layout:?}: {a:?} over {b:?}");
                }
            }
        }
    }

    #[test]
    fn arrow_keys_reach_everything_visible() {
        for layout in ALL {
            let s = scene(layout, |_| {});
            let mut seen = std::collections::HashSet::from([s.first().unwrap()]);
            let mut open: Vec<usize> = seen.iter().copied().collect();
            while let Some(at) = open.pop() {
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    if let Some(to) = s.step(at, dx, dy) { if seen.insert(to) { open.push(to); } }
                }
            }
            for (i, n) in s.nodes.iter().enumerate().filter(|(_, n)| n.can_focus()) { assert!(seen.contains(&i), "{layout:?} cannot reach {n:?}"); }
        }
    }

    #[test]
    fn right_goes_to_the_neighbour() {
        let s = scene(Layout::Grid, |_| {});
        let first = s.first().unwrap();
        assert_eq!(s.step(first, 1.0, 0.0), Some(first + 1));
        assert_eq!(s.step(first, 0.0, 1.0), Some(first + 6));
    }

    #[test]
    fn a_question_blocks_the_rest() {
        let s = scene(Layout::Grid, |i| i.confirm = Some(Power::Restart));
        let first = s.first().unwrap();
        assert_eq!(s.nodes[first].what, What::Cancel, "the safe answer comes first");
        let entry = s.nodes.iter().find(|n| matches!(n.what, What::Entry(_))).unwrap().rect.center();
        assert_eq!(s.hit(entry.0, entry.1), None);
        assert!(s.nodes.iter().any(|n| n.what == What::Confirm(Power::Restart)));
    }

    #[test]
    fn scrolling_follows_the_keyboard() {
        let s = scene(Layout::List, |_| {});
        let last = s.nodes.iter().rposition(|n| n.scrolls).unwrap();
        assert!((s.reveal(last, 0.0) - s.max_scroll).abs() < 4.0);
        let s = scene(Layout::Launchpad, |_| {});
        let last = s.nodes.iter().rposition(|n| n.scrolls).unwrap();
        assert_eq!(s.reveal(last, 0.0) % 1280.0, 0.0);
    }
}
