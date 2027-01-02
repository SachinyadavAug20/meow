#[cfg(test)]
mod tests {
    use crate::luna::input_editing::{FieldKeyResult, apply_field_key};
    use gpui::KeyDownEvent;

    fn key_down(key: &str, ctrl: bool, alt: bool, shift: bool, ch: Option<&str>) -> KeyDownEvent {
        KeyDownEvent {
            keystroke: gpui::Keystroke {
                key: key.to_string(),
                key_char: ch.map(|c| c.to_string()),
                modifiers: gpui::Modifiers {
                    control: ctrl,
                    alt,
                    shift,
                    platform: false,
                    function: false,
                },
            },
            is_held: false,
        }
    }

    #[test]
    fn paste_single_line_normalizes_newlines() {
        let mut buf = "hello ".to_string();
        let ev = key_down("v", true, false, false, Some("v"));
        let res = apply_field_key(
            &mut buf,
            &ev,
            Some("line1\nline2\r\nline3".to_string()),
            false,
        );
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "hello line1 line2 line3");
    }

    #[test]
    fn paste_multiline_preserves_newlines() {
        let mut buf = "a\n".to_string();
        let ev = key_down("v", true, false, false, Some("v"));
        let res = apply_field_key(&mut buf, &ev, Some("x\ny".to_string()), true);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "a\nx\ny");
    }

    #[test]
    fn paste_caps_at_64kib() {
        let big = "x".repeat(200_000);
        let mut buf = String::new();
        let ev = key_down("v", true, false, false, Some("v"));
        let res = apply_field_key(&mut buf, &ev, Some(big.clone()), false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf.len(), 64 * 1024);
        assert!(buf.is_char_boundary(buf.len()));
    }

    #[test]
    fn delete_word_backward_strips_word() {
        let mut buf = "hello world".to_string();
        let ev = key_down("backspace", true, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "hello");
    }

    #[test]
    fn delete_word_backward_utf8() {
        let mut buf = "héllo wörld".to_string();
        let ev = key_down("backspace", true, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "héllo");
    }

    #[test]
    fn ctrl_u_clears() {
        let mut buf = "some text".to_string();
        let ev = key_down("u", true, false, false, Some("u"));
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert!(buf.is_empty());
    }

    #[test]
    fn enter_without_shift_submits() {
        let mut buf = "abc".to_string();
        let ev = key_down("enter", false, false, false, None);
        assert_eq!(
            apply_field_key(&mut buf, &ev, None, false),
            FieldKeyResult::Submit
        );
    }

    #[test]
    fn shift_enter_inserts_newline_when_multiline() {
        let mut buf = "a".to_string();
        let ev = key_down("enter", false, false, true, None);
        let res = apply_field_key(&mut buf, &ev, None, true);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "a\n");
    }

    #[test]
    fn escape_returns_escape() {
        let mut buf = "abc".to_string();
        let ev = key_down("escape", false, false, false, None);
        assert_eq!(
            apply_field_key(&mut buf, &ev, None, false),
            FieldKeyResult::Escape
        );
    }

    #[test]
    fn wayland_fallback_space_when_key_char_none() {
        let mut buf = "hello".to_string();
        let ev = key_down("space", false, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "hello ");
    }

    #[test]
    fn wayland_fallback_printable_when_key_char_none() {
        let mut buf = "a".to_string();
        let ev = key_down("a", false, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "aa");
    }

    #[test]
    fn wayland_fallback_ignores_control_chars() {
        let mut buf = "x".to_string();
        let ev = key_down("ctrl", false, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Ignored);
        assert_eq!(buf, "x");
    }

    #[test]
    fn cursor_word_jump_and_delete_word_use_char_indices_on_utf8() {
        use crate::luna::input_editing_cursor::apply_cursor_key;

        let mut buf = "café नमस्ते 日本語 🚀".to_string();
        let total = buf.chars().count();
        let mut cursor = total;

        // Ctrl+Left steps back over "🚀" (char index, NOT byte offset).
        let res = apply_cursor_key(
            &mut buf,
            &mut cursor,
            &key_down("left", true, false, false, None),
            None,
            true,
        );
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(cursor, total - 1);

        // Ctrl+Left steps back over "日本語 ".
        let _ = apply_cursor_key(
            &mut buf,
            &mut cursor,
            &key_down("left", true, false, false, None),
            None,
            true,
        );
        assert_eq!(buf.chars().skip(cursor).collect::<String>(), "日本語 🚀");

        // Ctrl+Right jumps to end of "日本語".
        let _ = apply_cursor_key(
            &mut buf,
            &mut cursor,
            &key_down("right", true, false, false, None),
            None,
            true,
        );
        assert_eq!(buf.chars().skip(cursor).collect::<String>(), " 🚀");

        // Ctrl+Backspace removes "日本語" cleanly on char boundaries.
        let _ = apply_cursor_key(
            &mut buf,
            &mut cursor,
            &key_down("backspace", true, false, false, None),
            None,
            true,
        );
        assert_eq!(buf, "café नमस्ते  🚀");

        // Home -> Delete removes 'c'; End -> Shift+Enter appends newline.
        let _ = apply_cursor_key(
            &mut buf,
            &mut cursor,
            &key_down("home", false, false, false, None),
            None,
            true,
        );
        assert_eq!(cursor, 0);
        let _ = apply_cursor_key(
            &mut buf,
            &mut cursor,
            &key_down("delete", false, false, false, None),
            None,
            true,
        );
        assert!(buf.starts_with("afé"));
    }

    #[test]
    fn cursor_key_accepts_all_95_printable_ascii_including_shifted_symbols() {
        use crate::luna::input_editing_cursor::apply_cursor_key;

        let mut buf = String::new();
        let mut cursor = 0usize;
        for b in 0x20u8..=0x7Eu8 {
            let ch = b as char;
            let s = ch.to_string();
            let shift =
                "<>{}[]()|\\/?~`!@#$%^&*_+-=:;\"',.".contains(ch) || ch.is_ascii_uppercase();
            let res = apply_cursor_key(
                &mut buf,
                &mut cursor,
                &key_down(&s, false, false, shift, Some(&s)),
                None,
                true,
            );
            assert_eq!(res, FieldKeyResult::Changed, "dropped {ch:?}");
        }
        let expected: String = (0x20u8..=0x7Eu8).map(|b| b as char).collect();
        assert_eq!(buf, expected);
        assert_eq!(cursor, 95);
    }

    #[test]
    fn delete_word_backward_on_empty_buffer_does_not_panic() {
        let mut buf = String::new();
        let ev = key_down("backspace", true, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "");
    }

    #[test]
    fn delete_word_backward_on_all_whitespace_trims_to_empty() {
        let mut buf = "   \t   ".to_string();
        let ev = key_down("backspace", true, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "");
    }

    #[test]
    fn delete_word_backward_single_word_empties_buffer() {
        let mut buf = "hello".to_string();
        let ev = key_down("backspace", true, false, false, None);
        let res = apply_field_key(&mut buf, &ev, None, false);
        assert_eq!(res, FieldKeyResult::Changed);
        assert_eq!(buf, "");
    }
}
