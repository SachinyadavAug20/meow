//! Key input conversion: `KeyInputView` → `meow_core::KeyInput`.
//!
//! `to_key_input` (GPUI event → `KeyInputView`) lives in `keymap_input.rs`.

pub struct KeyInputView {
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl KeyInputView {
    /// Convert this `KeyInputView` into a `meow_core::KeyInput` for the Vim
    /// engine. Returns `None` for keys that do not map to a meaningful core
    /// key (e.g. unknown multi-character strings) so the caller can skip them
    /// instead of silently inserting a space.
    pub fn to_core_key(&self) -> Option<meow_core::KeyInput> {
        match self.key.as_str() {
            "<Esc>" => Some(meow_core::KeyInput::Esc),
            "<CR>" => Some(meow_core::KeyInput::Enter),
            "<BS>" => Some(meow_core::KeyInput::Backspace),
            "<Del>" => Some(meow_core::KeyInput::Delete),
            "<Tab>" => Some(meow_core::KeyInput::Tab),
            "<Left>" => Some(meow_core::KeyInput::Left),
            "<Right>" => Some(meow_core::KeyInput::Right),
            "<Up>" => Some(meow_core::KeyInput::Up),
            "<Down>" => Some(meow_core::KeyInput::Down),
            "<Home>" => Some(meow_core::KeyInput::Home),
            "<End>" => Some(meow_core::KeyInput::End),
            "<PageUp>" => Some(meow_core::KeyInput::PageUp),
            "<PageDown>" => Some(meow_core::KeyInput::PageDown),
            "<lt>" => Some(meow_core::KeyInput::Char('<')),
            " " => Some(meow_core::KeyInput::Space),
            s if s.starts_with("<F") && s.ends_with('>') => {
                let n: u8 = s[2..s.len().saturating_sub(1)].parse().unwrap_or(1);
                Some(meow_core::KeyInput::F(n))
            }
            s if s.starts_with("<C-") && s.ends_with('>') => {
                let c = &s[3..s.len().saturating_sub(1)];
                let ch = c.chars().next().unwrap_or(' ');
                Some(meow_core::KeyInput::Ctrl(ch))
            }
            s if s.starts_with("<A-") && s.ends_with('>') => {
                let c = &s[3..s.len().saturating_sub(1)];
                let ch = c.chars().next().unwrap_or(' ');
                Some(meow_core::KeyInput::Alt(ch))
            }
            s if s.chars().count() == 1 => {
                Some(meow_core::KeyInput::Char(s.chars().next().unwrap()))
            }
            _ => None,
        }
    }
}

/// Re-export `to_key_input` from `keymap_input` so `crate::keymap::to_key_input`
/// keeps working.
pub use crate::keymap_input::to_key_input;

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::KeyInput;

    fn view(key: &str) -> KeyInputView {
        KeyInputView {
            key: key.to_string(),
            ctrl: false,
            alt: false,
            shift: false,
        }
    }

    #[test]
    fn lt_maps_to_char_less_than() {
        assert_eq!(view("<lt>").to_core_key(), Some(KeyInput::Char('<')));
    }

    #[test]
    fn gt_maps_to_char_greater_than() {
        assert_eq!(view(">").to_core_key(), Some(KeyInput::Char('>')));
    }

    #[test]
    fn punctuation_maps_to_exact_char() {
        assert_eq!(view(":").to_core_key(), Some(KeyInput::Char(':')));
        assert_eq!(view("{").to_core_key(), Some(KeyInput::Char('{')));
        assert_eq!(view("}").to_core_key(), Some(KeyInput::Char('}')));
        assert_eq!(view("[").to_core_key(), Some(KeyInput::Char('[')));
        assert_eq!(view("]").to_core_key(), Some(KeyInput::Char(']')));
        assert_eq!(view("&").to_core_key(), Some(KeyInput::Char('&')));
        assert_eq!(view("|").to_core_key(), Some(KeyInput::Char('|')));
        assert_eq!(view("~").to_core_key(), Some(KeyInput::Char('~')));
    }

    #[test]
    fn multi_byte_utf8_never_becomes_space() {
        assert_eq!(view("é").to_core_key(), Some(KeyInput::Char('é')));
        assert_eq!(view("→").to_core_key(), Some(KeyInput::Char('→')));
        assert_eq!(view("₹").to_core_key(), Some(KeyInput::Char('₹')));
    }

    #[test]
    fn unknown_multi_char_returns_none_not_space() {
        assert_eq!(view("shift").to_core_key(), None);
        assert_eq!(view("control").to_core_key(), None);
        assert_eq!(view("<C-x>").to_core_key(), Some(KeyInput::Ctrl('x')));
    }

    #[test]
    fn key_name_mappings_to_core_key() {
        // Mapped key names (as produced by to_key_input) convert to exact chars.
        assert_eq!(view(";").to_core_key(), Some(KeyInput::Char(';')));
        assert_eq!(view(",").to_core_key(), Some(KeyInput::Char(',')));
        assert_eq!(view(".").to_core_key(), Some(KeyInput::Char('.')));
        assert_eq!(view("/").to_core_key(), Some(KeyInput::Char('/')));
        assert_eq!(view("\\").to_core_key(), Some(KeyInput::Char('\\')));
        assert_eq!(view("=").to_core_key(), Some(KeyInput::Char('=')));
        assert_eq!(view("-").to_core_key(), Some(KeyInput::Char('-')));
        assert_eq!(view("`").to_core_key(), Some(KeyInput::Char('`')));
        assert_eq!(view("[").to_core_key(), Some(KeyInput::Char('[')));
        assert_eq!(view("]").to_core_key(), Some(KeyInput::Char(']')));
        assert_eq!(view("'").to_core_key(), Some(KeyInput::Char('\'')));
    }
}
