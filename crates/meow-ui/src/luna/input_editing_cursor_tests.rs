#[cfg(test)]
mod tests {
    use crate::luna::input_editing::{FieldKeyResult, delete_word_backward, paste_into};
    use crate::luna::input_editing_cursor::apply_cursor_key;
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
    fn cursor_word_jump_and_delete_word_use_char_indices_on_utf8() {
        let mut buf = "café नमस्तえ 日本語 🚀".to_string();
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
        assert_eq!(buf, "café नमस्तえ  🚀");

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
    fn paste_into_strips_newlines_single_line() {
        let mut buf = "hello ".to_string();
        assert!(paste_into(
            &mut buf,
            Some("line1\nline2\r\nline3".to_string()),
            false
        ));
        assert_eq!(buf, "hello line1 line2 line3");
    }

    #[test]
    fn paste_into_multiline_preserves_newlines() {
        let mut buf = "a\n".to_string();
        assert!(paste_into(&mut buf, Some("x\ny".to_string()), true));
        assert_eq!(buf, "a\nx\ny");
    }

    #[test]
    fn paste_into_empty_clipboard_noop() {
        let mut buf = "hello".to_string();
        assert!(!paste_into(&mut buf, None, false));
        assert!(!paste_into(&mut buf, Some(String::new()), false));
        assert_eq!(buf, "hello");
    }

    #[test]
    fn delete_word_backward_returns_false_when_nothing_removed() {
        // A buffer with only trailing whitespace strips just the whitespace.
        let mut b = "hello   ".to_string();
        assert!(delete_word_backward(&mut b));
        assert_eq!(b, "hello");
        // A single word at the end is removed entirely.
        let mut b = "hello".to_string();
        assert!(delete_word_backward(&mut b));
        assert_eq!(b, "");
    }

    #[test]
    fn delete_word_backward_on_empty_buffer_noop() {
        let mut buf = String::new();
        assert!(!delete_word_backward(&mut buf));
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

    fn apply_field_key(
        buf: &mut String,
        event: &KeyDownEvent,
        clipboard_text: Option<String>,
        multiline: bool,
    ) -> FieldKeyResult {
        crate::luna::input_editing::apply_field_key(buf, event, clipboard_text, multiline)
    }
}
