//! Reads shortcuts such as "Ctrl+Alt+T".
use windows::Win32::UI::Input::KeyboardAndMouse::{VkKeyScanW, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combo {
    pub modifiers: u32,
    pub key: u32,
}

impl Combo {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut combo = Combo { modifiers: 0, key: 0 };
        // A trailing "+" is the plus key itself: "Ctrl++".
        let (body, plus) = match text.trim().strip_suffix('+') {
            Some(rest) if rest.is_empty() || rest.ends_with('+') => (rest.trim_end_matches('+'), true),
            _ => (text.trim(), false),
        };
        for part in body.split('+').map(str::trim).filter(|p| !p.is_empty()).chain(plus.then_some("plus")) {
            let modifier = match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => MOD_CONTROL,
                "alt" => MOD_ALT,
                "shift" => MOD_SHIFT,
                "win" | "windows" | "super" => MOD_WIN,
                name => {
                    if combo.key != 0 {
                        return Err(format!("\"{text}\" has more than one main key. Use one, such as Ctrl+Alt+T."));
                    }
                    combo.key = key_code(name).ok_or_else(|| format!("\"{part}\" in \"{text}\" is not a key WinThemr knows."))?;
                    continue;
                }
            };
            combo.modifiers |= modifier.0;
        }
        if combo.key == 0 {
            return Err(format!("\"{text}\" needs a main key, such as Ctrl+Alt+T."));
        }
        // A bare letter would swallow normal typing everywhere.
        let stands_alone = matches!(combo.key, 0x70..=0x87 | 0xA6..=0xB7 | 0x13 | 0x2C | 0x91);
        if combo.modifiers & !MOD_SHIFT.0 == 0 && !stands_alone {
            return Err(format!("\"{text}\" would get in the way of typing. Add Ctrl, Alt or Win."));
        }
        Ok(combo)
    }

    pub fn uses_win(&self) -> bool {
        self.modifiers & MOD_WIN.0 != 0
    }
}

fn key_code(name: &str) -> Option<u32> {
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return (1..=24).contains(&n).then_some(0x6F + n);
    }
    if let Some(n) = name.strip_prefix("num").and_then(|n| n.parse::<u32>().ok()) {
        return (n < 10).then_some(0x60 + n);
    }
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return match c {
            'a'..='z' | '0'..='9' => Some(c.to_ascii_uppercase() as u32),
            // Punctuation sits on different keys in different layouts.
            _ => match unsafe { VkKeyScanW(c as u16) } {
                -1 => None,
                code => Some(code as u32 & 0xff),
            },
        };
    }
    Some(match name {
        "space" => 0x20,
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "esc" | "escape" => 0x1B,
        "backspace" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" | "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdn" => 0x22,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "pause" => 0x13,
        "scrolllock" => 0x91,
        "printscreen" | "prtsc" => 0x2C,
        "plus" => 0xBB,
        "minus" => 0xBD,
        "comma" => 0xBC,
        "period" => 0xBE,
        "volumemute" => 0xAD,
        "volumedown" => 0xAE,
        "volumeup" => 0xAF,
        "medianext" => 0xB0,
        "mediaprevious" => 0xB1,
        "mediaplaypause" => 0xB3,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_shortcuts() {
        let ctrl_alt = MOD_CONTROL.0 | MOD_ALT.0;
        assert_eq!(Combo::parse("Ctrl+Alt+T"), Ok(Combo { modifiers: ctrl_alt, key: 0x54 }));
        assert_eq!(Combo::parse(" win + shift + F5 "), Ok(Combo { modifiers: MOD_WIN.0 | MOD_SHIFT.0, key: 0x74 }));
        assert_eq!(Combo::parse("Ctrl++"), Ok(Combo { modifiers: MOD_CONTROL.0, key: 0xBB }));
        assert_eq!(Combo::parse("F13"), Ok(Combo { modifiers: 0, key: 0x7C }));
    }

    #[test]
    fn refuses_shortcuts_that_would_hurt() {
        assert!(Combo::parse("T").unwrap_err().contains("typing"));
        assert!(Combo::parse("Shift+Space").unwrap_err().contains("typing"));
        assert!(Combo::parse("Ctrl+Alt").unwrap_err().contains("main key"));
        assert!(Combo::parse("Ctrl+A+B").unwrap_err().contains("more than one"));
        assert!(Combo::parse("Ctrl+Banana").unwrap_err().contains("Banana"));
        assert!(Combo::parse("").is_err());
    }
}
