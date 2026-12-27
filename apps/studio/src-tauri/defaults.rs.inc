{
    use winthemr_theme::model::*;
    macro_rules! defaults { ($($t:ident),* $(,)?) => {{
        let mut m = std::collections::BTreeMap::new();
        $( m.insert(stringify!($t), serde_json::from_str::<serde_json::Value>(&serde_json::to_string(&$t::default()).unwrap()).unwrap()); )*
        m
    }} }
    defaults!(Theme, Meta, WallpaperSlot, Wallpaper, Particles, Widget, Layer, Content, Fill, TextStyle, Stroke, Shadow,
        Animation, LaunchItem, Action, Taskbar, StyleRule, StartMenu, Dock, Mouse, CursorSet, Trail, ClickEffect, WindowStyle,
        Icons, Sounds, LockScreen, TerminalScheme, Hotkey, Performance)
}
