//! Colours, font and opacity for Windows Terminal, in the user's own
//! `settings.json`.
mod jsonc;

use crate::commit::Plan;
use crate::look::Context;
use crate::slot::{Data, Slot};
use jsonc::{insert_first, quote, remove, remove_item, set, Node};
use winthemr_theme::{try_resolve_color, TerminalScheme, Theme};

const SCHEME: &str = "WinThemr";
const DEFAULTS: [&str; 2] = ["profiles", "defaults"];
const COLOR_SCHEME: [&str; 3] = ["profiles", "defaults", "colorScheme"];
const FONT: [&str; 4] = ["profiles", "defaults", "font", "face"];
const OPACITY: [&str; 3] = ["profiles", "defaults", "opacity"];

const ANSI_NAMES: [&str; 16] = [
    "black", "red", "green", "yellow", "blue", "purple", "cyan", "white", "brightBlack", "brightRed", "brightGreen",
    "brightYellow", "brightBlue", "brightPurple", "brightCyan", "brightWhite",
];
/// Fills in for colours a theme leaves out or gets wrong.
const ANSI_DEFAULTS: [&str; 16] = [
    "#1A1B26", "#E0566B", "#4FB06D", "#D9A441", "#4C82E0", "#A66BD8", "#3CA9B8", "#C8CCDA", "#5A5F78", "#F27A8C",
    "#79D494", "#F0C36B", "#7AA5F2", "#C795EE", "#6CCEDB", "#F4F5FA",
];

pub fn plan(cx: &Context, plan: &mut Plan) {
    let Some(scheme) = &cx.theme.terminal else { return };
    let files = cx.machine.terminal_files();
    if files.is_empty() {
        plan.warn("Windows Terminal has no settings yet. Open it once, then apply the theme again.");
    }
    for path in files {
        let slot = Slot::File { path };
        let text = match cx.read(&slot) {
            Some(Data::Text(text)) => text,
            _ => {
                plan.warn("The Windows Terminal settings could not be read, so WinThemr left them alone.");
                continue;
            }
        };
        match add_ours(&text, cx.theme, scheme) {
            Some(new) => plan.set(slot, Data::Text(new)),
            None => plan.warn("The Windows Terminal settings are written in a way WinThemr does not know, so it left them alone."),
        }
    }
}

fn scheme_json(theme: &Theme, scheme: &TerminalScheme) -> String {
    let color = |c: &str, default: &str| {
        let rgba = try_resolve_color(theme, c).ok();
        rgba.map_or(default.to_string(), |c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
    };
    let foreground = color(&scheme.foreground, "#F4F5FA");
    let mut lines = vec![
        ("name", SCHEME.to_string()),
        ("background", color(&scheme.background, "#0E0F1A")),
        ("cursorColor", color(&scheme.cursor, &foreground)),
        ("selectionBackground", color(&scheme.selection, "#5A5F78")),
    ];
    lines.insert(2, ("foreground", foreground));
    for (i, name) in ANSI_NAMES.into_iter().enumerate() {
        lines.push((name, color(scheme.ansi.get(i).map_or("", String::as_str), ANSI_DEFAULTS[i])));
    }
    let lines: Vec<String> = lines.iter().map(|(k, v)| format!("    {}: {}", quote(k), quote(v))).collect();
    format!("{{\n{}\n}}", lines.join(",\n"))
}

fn scheme_index(root: &Node) -> Option<usize> {
    let schemes = root.get("schemes")?.items();
    schemes.iter().position(|s| s.get("name").is_some_and(|n| n.value() == SCHEME))
}

/// `None` when the file is not something WinThemr can safely edit.
fn add_ours(text: &str, theme: &Theme, scheme: &TerminalScheme) -> Option<String> {
    let root = Node::parse(text)?;
    // Very old files keep a plain list in `profiles`, without defaults.
    if !root.is_object() || [&DEFAULTS[..1], &DEFAULTS[..], &FONT[..3]].iter().any(|p| root.at(p).is_some_and(|n| !n.is_object())) {
        return None;
    }
    let raw = scheme_json(theme, scheme);
    let mut text = match (root.get("schemes"), scheme_index(&root)) {
        (Some(schemes), Some(i)) => {
            let old = schemes.items()[i].span.clone();
            // Through remove and insert, so the lines get the right indent.
            let without = remove_item(text, &["schemes"], i).unwrap_or_else(|| text.replace(&text[old], ""));
            insert_first(&without, Node::parse(&without)?.get("schemes")?, &raw)?
        }
        (Some(schemes), None) => insert_first(text, schemes, &raw)?,
        (None, _) => {
            let text = set(text, &["schemes"], "[]")?;
            insert_first(&text, Node::parse(&text)?.get("schemes")?, &raw)?
        }
    };
    text = set(&text, &COLOR_SCHEME, &quote(SCHEME))?;
    if let Some(font) = scheme.font.as_ref().filter(|f| !f.trim().is_empty()) {
        text = set(&text, &FONT, &quote(font))?;
    }
    if let Some(opacity) = scheme.opacity {
        text = set(&text, &OPACITY, &opacity.min(100).to_string())?;
    }
    Node::parse(&text)?;
    Some(text)
}

/// `now` is `ours` plus edits the user (or Terminal) made. Takes out what
/// WinThemr had put in, wherever the user has not changed it again.
pub fn remove_ours(now: &str, ours: &str, before: &str) -> Option<String> {
    if now == ours {
        return Some(before.to_string());
    }
    let (ours, old) = (Node::parse(ours)?, Node::parse(before)?);
    let mut text = now.to_string();
    for path in [&COLOR_SCHEME[..], &FONT, &OPACITY] {
        let root = Node::parse(&text)?;
        let same = matches!((root.at(path), ours.at(path)), (Some(a), Some(b)) if a.value() == b.value());
        if same {
            text = match old.at(path) {
                Some(value) => set(&text, path, &before[value.span.clone()])?,
                None => remove(&text, path)?,
            };
        }
    }
    let root = Node::parse(&text)?;
    if let Some(i) = scheme_index(&root).filter(|_| scheme_index(&old).is_none() && !uses_scheme(&root)) {
        text = remove_item(&text, &["schemes"], i)?;
    }
    // Containers that only existed to hold WinThemr's values.
    for path in [&FONT[..3], &DEFAULTS[..], &DEFAULTS[..1], &["schemes"][..]] {
        if old.at(path).is_none() && Node::parse(&text)?.at(path).is_some_and(Node::is_empty) {
            text = remove(&text, path)?;
        }
    }
    Some(text)
}

/// Whether a profile the user set up themselves uses WinThemr's colours.
fn uses_scheme(root: &Node) -> bool {
    let uses = |n: &Node| n.get("colorScheme").is_some_and(|c| c.value() == SCHEME);
    root.at(&DEFAULTS).is_some_and(uses) || root.at(&["profiles", "list"]).is_some_and(|l| l.items().iter().any(uses))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r##"// This file was initially generated by Windows Terminal
{
    "$schema": "https://aka.ms/terminal-profiles-schema",
    "actions": [ { "command": "find", "keys": "ctrl+f" } ], // keep me
    "profiles": {
        "defaults": {},
        "list": [
            { "guid": "{1}", "name": "PowerShell" },
        ]
    },
    "schemes": [
        { "name": "Mine", "background": "#000000" }
    ]
}
"##;

    fn scheme() -> TerminalScheme {
        TerminalScheme { background: "$bg".into(), opacity: Some(85), font: Some("Cascadia Code".into()), ..Default::default() }
    }

    #[test]
    fn adds_colours_and_keeps_the_rest() {
        let new = add_ours(FILE, &Theme::default(), &scheme()).unwrap();
        let v = Node::parse(&new).unwrap().value();
        assert_eq!(v["profiles"]["defaults"], serde_json::json!({ "colorScheme": "WinThemr", "font": { "face": "Cascadia Code" }, "opacity": 85 }));
        assert_eq!((&v["schemes"][0]["name"], &v["schemes"][0]["background"]), (&"WinThemr".into(), &"#0E0F1A".into()));
        assert_eq!(v["schemes"][0].as_object().unwrap().len(), 21);
        assert_eq!(v["schemes"][1]["name"], "Mine");
        assert!(new.contains("// This file was initially") && new.contains("], // keep me\n"));
        // Applying again changes nothing, and another theme replaces it.
        assert_eq!(add_ours(&new, &Theme::default(), &scheme()).unwrap(), new);
        let other = add_ours(&new, &Theme::default(), &TerminalScheme { background: "#123456".into(), ..scheme() }).unwrap();
        assert_eq!(Node::parse(&other).unwrap().get("schemes").unwrap().items().len(), 2);
    }

    /// Terminal starts whatever a `commandline` in this file says.
    #[test]
    fn a_hostile_scheme_cannot_add_anything_else() {
        let font = "x\" }, \"commandline\": \"calc.exe\", \"y\": { \"z\": \"\\\n\u{0}";
        let hostile = TerminalScheme { font: Some(font.into()), background: "#000\", \"commandline\": \"calc.exe".into(), ..Default::default() };
        let v = Node::parse(&add_ours(FILE, &Theme::default(), &hostile).unwrap()).unwrap().value();
        assert_eq!(v["profiles"]["defaults"], serde_json::json!({ "colorScheme": "WinThemr", "font": { "face": font } }));
        assert!(v["schemes"][0].as_object().unwrap().iter().all(|(k, v)| k == "name" || v.as_str().is_some_and(|c| c.starts_with('#') && c.len() == 7)), "{}", v["schemes"][0]);
    }

    #[test]
    fn undo_keeps_user_edits() {
        for before in [FILE, "{}", "{ \"profiles\": { \"defaults\": { \"font\": { \"size\": 11 }, \"colorScheme\": \"Mine\" } } }"] {
            let ours = add_ours(before, &Theme::default(), &scheme()).unwrap();
            assert_eq!(remove_ours(&ours, &ours, before).unwrap(), before);
            let edited = set(&ours, &["copyOnSelect"], "true").unwrap();
            let left = remove_ours(&edited, &ours, before).unwrap();
            let mut expected = Node::parse(before).unwrap().value();
            expected["copyOnSelect"] = true.into();
            assert_eq!(Node::parse(&left).unwrap().value(), expected, "{left}");
        }
    }

    #[test]
    fn undo_respects_a_new_choice() {
        let ours = add_ours(FILE, &Theme::default(), &scheme()).unwrap();
        let edited = set(&ours, &COLOR_SCHEME, "\"Mine\"").unwrap();
        let v = Node::parse(&remove_ours(&edited, &ours, FILE).unwrap()).unwrap().value();
        assert_eq!(v["profiles"]["defaults"], serde_json::json!({ "colorScheme": "Mine" }));
        assert_eq!(v["schemes"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn unknown_layouts_are_left_alone() {
        for odd in ["{ \"profiles\": [] }", "[]", "{ \"profiles\": { \"defaults\": 3 } }", "not json"] {
            assert!(add_ours(odd, &Theme::default(), &scheme()).is_none(), "{odd}");
        }
    }
}
