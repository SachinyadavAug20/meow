use gpui::KeyDownEvent;

pub fn to_neovim_notation(event: &KeyDownEvent) -> Option<String> {
    keystroke_to_neovim(
        &event.keystroke.key,
        event.keystroke.key_char.as_deref(),
        event.keystroke.modifiers.control,
        event.keystroke.modifiers.alt,
        event.keystroke.modifiers.shift,
    )
}

/// Core key-to-Neovim-notation logic, extracted for testing.
///
/// `key` is the raw key string (e.g. `"a"`, `";"`, `"escape"`).
/// `key_char` is the typed character (e.g. `Some(":")` for Shift+; on Wayland).
pub fn keystroke_to_neovim(
    key: &str,
    key_char: Option<&str>,
    ctrl: bool,
    alt: bool,
    shift: bool,
) -> Option<String> {
    // Special keys — check these first.
    let special = match key {
        "enter" => Some("<CR>"),
        "backspace" => Some("<BS>"),
        "tab" => Some("<Tab>"),
        "escape" => Some("<Esc>"),
        "delete" => Some("<Del>"),
        "space" => Some(" "),
        "left" => Some("<Left>"),
        "right" => Some("<Right>"),
        "up" => Some("<Up>"),
        "down" => Some("<Down>"),
        "home" => Some("<Home>"),
        "end" => Some("<End>"),
        "pageup" => Some("<PageUp>"),
        "pagedown" => Some("<PageDown>"),
        "f1" => Some("<F1>"),
        "f2" => Some("<F2>"),
        "f3" => Some("<F3>"),
        "f4" => Some("<F4>"),
        "f5" => Some("<F5>"),
        "f6" => Some("<F6>"),
        "f7" => Some("<F7>"),
        "f8" => Some("<F8>"),
        "f9" => Some("<F9>"),
        "f10" => Some("<F10>"),
        "f11" => Some("<F11>"),
        "f12" => Some("<F12>"),
        _ => None,
    };

    if let Some(s) = special {
        let mut prefix = Vec::new();
        if ctrl {
            prefix.push("C");
        }
        if alt {
            prefix.push("M");
        }
        if shift {
            prefix.push("S");
        }
        if prefix.is_empty() {
            return Some(s.to_string());
        }
        let inner = s.trim_start_matches('<').trim_end_matches('>');
        return Some(format!("<{}-{}>", prefix.join("-"), inner));
    }

    // Bare modifier-only press — ignore.
    if key.is_empty() && key_char.is_none() {
        return None;
    }

    // When ctrl or alt is held, use the base `key` name for the notation
    // (e.g. `<C-s>`, not `<C-S>`).
    if ctrl || alt {
        let base = if key.is_empty() {
            key_char.unwrap_or("")
        } else {
            key
        };
        if base.len() == 1 {
            let c = base.chars().next().unwrap();
            let mut prefix = Vec::new();
            if ctrl {
                prefix.push("C");
            }
            if alt {
                prefix.push("M");
            }
            if shift {
                prefix.push("S");
            }
            if c == '<' {
                return Some(format!("<{}-lt>", prefix.join("-")));
            }
            return Some(format!("<{}-{}>", prefix.join("-"), c));
        }
        // Multi-character key with modifiers — unlikely but handle it.
        let mut prefix = Vec::new();
        if ctrl {
            prefix.push("C");
        }
        if alt {
            prefix.push("M");
        }
        if shift {
            prefix.push("S");
        }
        return Some(format!("<{}-{}>", prefix.join("-"), base));
    }

    // Printable character with no ctrl/alt — prefer key_char on Wayland/Linux
    // so that Shift+; produces ":", Shift+a produces "A", etc.
    let ch = key_char.unwrap_or(key);

    if ch.len() == 1 {
        let c = ch.chars().next().unwrap();
        if c == '<' {
            return Some("<lt>".to_string());
        }
        return Some(c.to_string());
    }

    // Fallback: use the raw key string.
    Some(key.to_string())
}

pub fn format_key(mods: u32, key: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if mods & 0x1 != 0 {
        parts.push("C");
    }
    if mods & 0x2 != 0 {
        parts.push("M");
    }
    if mods & 0x4 != 0 {
        parts.push("S");
    }
    let escaped = key.replace('<', "\\<");
    if parts.is_empty() {
        escaped
    } else {
        format!("<{}-{}>", parts.join("-"), escaped)
    }
}

pub fn parse_modifiers(mods: u32) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if mods & 0x1 != 0 {
        out.push("C");
    }
    if mods & 0x2 != 0 {
        out.push("M");
    }
    if mods & 0x4 != 0 {
        out.push("S");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_lt_escaping() {
        assert_eq!(format_key(0, "<"), "\\<");
    }

    #[test]
    fn test_format_shifted_symbol() {
        assert_eq!(format_key(0x4, "1"), "<S-1>");
    }

    #[test]
    fn test_format_ctrl_w() {
        assert_eq!(format_key(0x1, "w"), "<C-w>");
    }

    #[test]
    fn test_format_ctrl_shift_w() {
        assert_eq!(format_key(0x1 | 0x4, "w"), "<C-S-w>");
    }

    #[test]
    fn test_format_alt_x() {
        assert_eq!(format_key(0x2, "x"), "<M-x>");
    }

    #[test]
    fn test_format_shift_tab() {
        assert_eq!(format_key(0x4, "tab"), "<S-tab>");
    }

    #[test]
    fn test_to_neovim_notation_plain_char() {
        assert_eq!(
            keystroke_to_neovim("a", Some("a"), false, false, false),
            Some("a".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_shifted_semicolon_wayland() {
        // On Wayland, Shift+; gives key=";" key_char=":"
        assert_eq!(
            keystroke_to_neovim(";", Some(":"), false, false, true),
            Some(":".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_shifted_a() {
        // Shift+A gives key="A" key_char="A"
        assert_eq!(
            keystroke_to_neovim("A", Some("A"), false, false, true),
            Some("A".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_ctrl_f() {
        assert_eq!(
            keystroke_to_neovim("f", Some("f"), true, false, false),
            Some("<C-f>".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_ctrl_shift_f() {
        assert_eq!(
            keystroke_to_neovim("f", Some("f"), true, false, true),
            Some("<C-S-f>".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_alt_x() {
        assert_eq!(
            keystroke_to_neovim("x", Some("x"), false, true, false),
            Some("<M-x>".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_escape() {
        assert_eq!(
            keystroke_to_neovim("escape", None, false, false, false),
            Some("<Esc>".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_lt_key() {
        assert_eq!(
            keystroke_to_neovim("<", Some("<"), false, false, false),
            Some("<lt>".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_bare_modifier() {
        assert_eq!(keystroke_to_neovim("", None, true, false, false), None);
    }

    #[test]
    fn test_to_neovim_notation_enter() {
        assert_eq!(
            keystroke_to_neovim("enter", None, false, false, false),
            Some("<CR>".to_string())
        );
    }

    #[test]
    fn test_to_neovim_notation_ctrl_less_than() {
        // Ctrl+< should produce <C-lt>
        assert_eq!(
            keystroke_to_neovim("<", Some("<"), true, false, false),
            Some("<C-lt>".to_string())
        );
    }
}
