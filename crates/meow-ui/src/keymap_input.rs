//! Convert a GPUI `KeyDownEvent` into a `KeyInputView` suitable for the Vim
//! engine.
//!
//! On Wayland/Linux, `keystroke.key_char` reflects the actual typed character
//! (e.g. Shift+; → ":"), so we prefer it over the raw `key` for printable input.

use crate::keymap::KeyInputView;
use gpui::KeyDownEvent;

/// Convert a GPUI `KeyDownEvent` into a `KeyInputView` suitable for the Vim engine.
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
        if base.chars().count() == 1 {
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

    if ch.chars().count() == 1 {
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

    // Fallback: map known GPUI key names to their character, then accept
    // any single-char key. Unknown multi-char strings (e.g. "shift",
    // "control") return None so they never silently insert a space.
    let key = keystroke.key.clone();
    let key = match key.as_str() {
        "semicolon" => ";",
        "comma" => ",",
        "period" => ".",
        "slash" => "/",
        "backslash" => "\\",
        "equal" => "=",
        "minus" => "-",
        "backquote" => "`",
        "bracketleft" => "[",
        "bracketright" => "]",
        "quote" => "'",
        _ => &key,
    };
    if key.chars().count() == 1 {
        return Some(KeyInputView {
            key: key.to_string(),
            ctrl,
            alt,
            shift,
        });
    }
    None
}

/// Extract printable text from a `Keystroke`, preferring `key_char` for
/// shifted/Wayland characters, mapping `"space"` to `" "`, and falling back
/// to single-character `key` values. Returns `None` when Ctrl/Alt is held.
pub fn keystroke_printable_text(keystroke: &gpui::Keystroke) -> Option<&str> {
    if keystroke.modifiers.control || keystroke.modifiers.alt {
        return None;
    }
    let key = keystroke.key.as_str();
    keystroke
        .key_char
        .as_deref()
        .filter(|s| !s.is_empty())
        .or_else(|| (key == "space").then_some(" "))
        .or_else(|| (key.chars().count() == 1).then_some(key))
}
