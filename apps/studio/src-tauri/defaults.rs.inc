{
    use winthemr_theme::{audio::*, model::*, scene::*};
    macro_rules! defaults { ($($t:ident),* $(,)?) => {{
        let mut m = std::collections::BTreeMap::new();
        $( m.insert(stringify!($t), serde_json::from_str::<serde_json::Value>(&serde_json::to_string(&$t::default()).unwrap()).unwrap()); )*
        m
    }} }
    defaults!(Theme, Meta, DayNight, OtherSide, WallpaperSlot, Wallpaper, Particles, Widget, Layer, Content, Fill, TextStyle, Stroke, Shadow,
        Animation, LaunchItem, Action, Taskbar, StyleRule, StartMenu, Dock, Mouse, CursorSet, Trail, ClickEffect, WindowStyle, Arrange, WindowMove,
        Icons, Sounds, LockScreen, TerminalScheme, Hotkey, Performance,
        IconPack, Audio, Playlist, Scene, Zone, Light, Actor, Look, Frames, Hover, Grab, Rule, Step, Do, Turn, Reveal)
}
