use gpui::KeyDownEvent;

pub fn to_neovim_notation(event: &KeyDownEvent) -> Option<String> {
    let keystroke = &event.keystroke;
    let key = &keystroke.key;
    let mods = &keystroke.modifiers;

    let ctrl = mods.control;
    let alt = mods.alt;
    let shift = mods.shift;

    let special = match key.as_str() {
        "enter" => Some("<CR>".to_string()),
        "backspace" => Some("<BS>".to_string()),
        "tab" => Some("<Tab>".to_string()),
        "escape" => Some("<Esc>".to_string()),
        "delete" => Some("<Del>".to_string()),
        "space" => Some(" ".to_string()),
        "left" => Some("<Left>".to_string()),
        "right" => Some("<Right>".to_string()),
        "up" => Some("<Up>".to_string()),
        "down" => Some("<Down>".to_string()),
        "home" => Some("<Home>".to_string()),
        "end" => Some("<End>".to_string()),
        "pageup" => Some("<PageUp>".to_string()),
        "pagedown" => Some("<PageDown>".to_string()),
        "f1" => Some("<F1>".to_string()),
        "f2" => Some("<F2>".to_string()),
        "f3" => Some("<F3>".to_string()),
        "f4" => Some("<F4>".to_string()),
        "f5" => Some("<F5>".to_string()),
        "f6" => Some("<F6>".to_string()),
        "f7" => Some("<F7>".to_string()),
        "f8" => Some("<F8>".to_string()),
        "f9" => Some("<F9>".to_string()),
        "f10" => Some("<F10>".to_string()),
        "f11" => Some("<F11>".to_string()),
        "f12" => Some("<F12>".to_string()),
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
            return Some(s);
        }
        let inner = s.trim_start_matches('<').trim_end_matches('>');
        return Some(format!("<{}-{}>", prefix.join("-"), inner));
    }

    // Printable character
    if key.len() == 1 {
        let ch = key.chars().next().unwrap();
        if ch == '<' {
            return Some("<lt>".to_string());
        }
        if ctrl {
            return Some(format!("<C-{ch}>"));
        }
        if alt {
            return Some(format!("<M-{ch}>"));
        }
        if shift {
            // Shift+char: use the character as-is (it's already the shifted version)
            return Some(ch.to_string());
        }
        return Some(ch.to_string());
    }

    None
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
    let mut out = Vec::new();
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
}
