use gpui::KeyDownEvent;

pub struct KeyInputView {
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// Convert a GPUI `KeyDownEvent` into a `KeyInputView` suitable for the Vim engine.
///
/// On Wayland/Linux, `keystroke.key_char` reflects the actual typed character
/// (e.g. Shift+; → ":"), so we prefer it over the raw `key` for printable input.
pub fn to_key_input(event: &KeyDownEvent) -> Option<KeyInputView> {
    let keystroke = &event.keystroke;
    let mods = &keystroke.modifiers;

    let ctrl = mods.control;
    let alt = mods.alt;
    let shift = mods.shift;

    // Special keys — check these first.
    let special = match keystroke.key.as_str() {
        "escape" => Some(KeyInputView {
            key: "<Esc>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "enter" => Some(KeyInputView {
            key: "<CR>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "backspace" => Some(KeyInputView {
            key: "<BS>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "delete" => Some(KeyInputView {
            key: "<Del>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "tab" => Some(KeyInputView {
            key: "<Tab>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "space" => Some(KeyInputView {
            key: " ".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "left" => Some(KeyInputView {
            key: "<Left>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "right" => Some(KeyInputView {
            key: "<Right>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "up" => Some(KeyInputView {
            key: "<Up>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "down" => Some(KeyInputView {
            key: "<Down>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "home" => Some(KeyInputView {
            key: "<Home>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "end" => Some(KeyInputView {
            key: "<End>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "pageup" => Some(KeyInputView {
            key: "<PageUp>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "pagedown" => Some(KeyInputView {
            key: "<PageDown>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f1" => Some(KeyInputView {
            key: "<F1>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f2" => Some(KeyInputView {
            key: "<F2>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f3" => Some(KeyInputView {
            key: "<F3>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f4" => Some(KeyInputView {
            key: "<F4>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f5" => Some(KeyInputView {
            key: "<F5>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f6" => Some(KeyInputView {
            key: "<F6>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f7" => Some(KeyInputView {
            key: "<F7>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f8" => Some(KeyInputView {
            key: "<F8>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f9" => Some(KeyInputView {
            key: "<F9>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f10" => Some(KeyInputView {
            key: "<F10>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f11" => Some(KeyInputView {
            key: "<F11>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        "f12" => Some(KeyInputView {
            key: "<F12>".to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }),
        _ => None,
    };

    if let Some(s) = special {
        return Some(KeyInputView {
            key: s.key,
            ctrl,
            alt,
            shift,
        });
    }

    // Bare modifier-only press — ignore.
    if keystroke.key.is_empty() && keystroke.key_char.is_none() {
        return None;
    }

    // When ctrl or alt is held, use key_char for the base character so
    // shifted punctuation (:, >, <, ?, _, +, etc.) is preserved correctly
    // on Linux/Wayland.
    if ctrl || alt {
        let base = keystroke
            .key_char
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(keystroke.key.as_str());
        if base.len() == 1 {
            let c = base.chars().next().unwrap();
            let key = if c == '<' {
                "<lt>".to_string()
            } else if alt {
                format!("<A-{c}>")
            } else {
                format!("<C-{c}>")
            };
            return Some(KeyInputView {
                key,
                ctrl,
                alt,
                shift,
            });
        }
        return Some(KeyInputView {
            key: base.to_string(),
            ctrl,
            alt,
            shift,
        });
    }

    // Printable character with no ctrl/alt — prefer key_char on Wayland/Linux
    let ch = keystroke.key_char.as_deref().unwrap_or(&keystroke.key);

    if ch.len() == 1 {
        let c = ch.chars().next().unwrap();
        let key = if c == '<' {
            "<lt>".to_string()
        } else {
            c.to_string()
        };
        return Some(KeyInputView {
            key,
            ctrl,
            alt,
            shift,
        });
    }

    // Fallback: use the raw key string.
    Some(KeyInputView {
        key: keystroke.key.clone(),
        ctrl,
        alt,
        shift,
    })
}

impl KeyInputView {
    pub fn to_core_key(&self) -> meow_core::KeyInput {
        match self.key.as_str() {
            "<Esc>" => meow_core::KeyInput::Esc,
            "<CR>" => meow_core::KeyInput::Enter,
            "<BS>" => meow_core::KeyInput::Backspace,
            "<Del>" => meow_core::KeyInput::Delete,
            "<Tab>" => meow_core::KeyInput::Tab,
            "<Left>" => meow_core::KeyInput::Left,
            "<Right>" => meow_core::KeyInput::Right,
            "<Up>" => meow_core::KeyInput::Up,
            "<Down>" => meow_core::KeyInput::Down,
            "<Home>" => meow_core::KeyInput::Home,
            "<End>" => meow_core::KeyInput::End,
            "<PageUp>" => meow_core::KeyInput::PageUp,
            "<PageDown>" => meow_core::KeyInput::PageDown,
            " " => meow_core::KeyInput::Space,
            s if s.starts_with("<F") && s.ends_with('>') => {
                let n: u8 = s[2..s.len().saturating_sub(1)].parse().unwrap_or(1);
                meow_core::KeyInput::F(n)
            }
            s if s.starts_with("<C-") && s.ends_with('>') => {
                let c = &s[3..s.len().saturating_sub(1)];
                let ch = c.chars().next().unwrap_or(' ');
                meow_core::KeyInput::Ctrl(ch)
            }
            s if s.starts_with("<A-") && s.ends_with('>') => {
                let c = &s[3..s.len().saturating_sub(1)];
                let ch = c.chars().next().unwrap_or(' ');
                meow_core::KeyInput::Alt(ch)
            }
            s if s.len() == 1 => meow_core::KeyInput::Char(s.chars().next().unwrap()),
            _ => meow_core::KeyInput::Char(' '),
        }
    }
}
