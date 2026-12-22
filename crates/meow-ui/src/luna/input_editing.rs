//! Shared Luna text-field key handling.
//!
//! Centralizes the editing chords that every Luna input (Composer, Settings,
//! Question Custom Answer, Proxy Draft, Skills Search, Human Vault fields)
//! should support: paste, word-delete backward, clear-line, backspace,
//! submit/escape, and printable input. Ctrl+C copy is handled at each call
//! site because it needs the owning window/app to write the system clipboard.
//!
//! Pure logic: zero `gpui` rendering, zero `tokio`.

use gpui::KeyDownEvent;

/// Outcome of applying a key to a text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldKeyResult {
    /// Buffer contents changed (caller should `notify` / redraw).
    Changed,
    /// User submitted the buffer (Enter, non-shift).
    Submit,
    /// User cancelled / dismissed (Escape).
    Escape,
    /// Key not relevant to this field; fall through to default handling.
    Ignored,
}

/// Apply a key event to a mutable text buffer.
///
/// `clipboard_text` is the current system clipboard string (only consumed on
/// paste). `multiline` controls whether Shift+Enter inserts a newline and
/// whether newlines in pasted text are preserved.
pub(crate) fn apply_field_key(
    buf: &mut String,
    event: &KeyDownEvent,
    clipboard_text: Option<String>,
    multiline: bool,
) -> FieldKeyResult {
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();
    let mods = &keystroke.modifiers;
    let ctrl = mods.control;
    let alt = mods.alt;
    let shift = mods.shift;
    let platform = mods.platform;

    // --- Modifier chords -----------------------------------------------
    if ctrl || alt || platform {
        // Paste: Ctrl+V / Cmd+V / Ctrl+Shift+V
        if (ctrl || platform) && !alt {
            let is_v = key.eq_ignore_ascii_case("v")
                || keystroke
                    .key_char
                    .as_deref()
                    .is_some_and(|c| c.eq_ignore_ascii_case("v"));
            if is_v {
                return do_paste(buf, clipboard_text, multiline);
            }
        }
        // Delete word backward: Ctrl+Backspace / Alt+Backspace
        if (ctrl || alt) && !platform && key == "backspace" {
            delete_word_backward(buf);
            return FieldKeyResult::Changed;
        }
        // Clear line: Ctrl+U
        if ctrl && !alt && !platform && key == "u" {
            buf.clear();
            return FieldKeyResult::Changed;
        }
        return FieldKeyResult::Ignored;
    }

    // --- No modifiers --------------------------------------------------
    match key {
        "backspace" => {
            if !buf.is_empty() {
                buf.pop();
            }
            return FieldKeyResult::Changed;
        }
        "enter" => {
            if !shift {
                return FieldKeyResult::Submit;
            }
            if multiline {
                buf.push('\n');
                return FieldKeyResult::Changed;
            }
            return FieldKeyResult::Submit;
        }
        "escape" => return FieldKeyResult::Escape,
        _ => {}
    }

    // Printable character (prefer key_char on Wayland/Linux).
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !key.starts_with('<')
    {
        buf.push_str(ch);
        return FieldKeyResult::Changed;
    }

    FieldKeyResult::Ignored
}

/// Paste `clipboard_text` into `buf`.
fn do_paste(buf: &mut String, clipboard_text: Option<String>, multiline: bool) -> FieldKeyResult {
    let Some(text) = clipboard_text.filter(|t| !t.is_empty()) else {
        return FieldKeyResult::Ignored;
    };

    // Cap a single paste at 64 KiB, cut on a UTF-8 char boundary.
    const CAP: usize = 64 * 1024;
    let text = cap_utf8_bytes(&text, CAP);

    // Note: order matters — `\r\n` must be collapsed before lone `\r`/`\n`.
    #[allow(clippy::collapsible_str_replace)]
    let insert = if multiline {
        text.to_string()
    } else {
        // Single line: collapse \r\n / \n / \r to single spaces, then trim
        // trailing whitespace (a trailing newline becomes a trailing space).
        text.replace("\r\n", " ")
            .replace('\r', " ")
            .replace('\n', " ")
            .trim_end()
            .to_string()
    };

    if insert.is_empty() {
        return FieldKeyResult::Ignored;
    }
    buf.push_str(&insert);
    FieldKeyResult::Changed
}

/// Cut `text` to at most `max_bytes` bytes on a UTF-8 character boundary.
fn cap_utf8_bytes(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut cut = 0usize;
    let mut acc = 0usize;
    for (i, c) in text.char_indices() {
        let b = c.len_utf8();
        if acc + b > max_bytes {
            break;
        }
        acc += b;
        cut = i + b;
    }
    &text[..cut]
}

/// Delete the word behind the cursor (end of `buf`), stripping trailing
/// whitespace first; if trailing whitespace was present, only that is
/// removed, otherwise the trailing non-whitespace run is removed on UTF-8
/// char boundaries.
fn delete_word_backward(buf: &mut String) {
    let trimmed = buf.trim_end();
    let ws_stripped = buf.len() != trimmed.len();
    if ws_stripped {
        *buf = trimmed.to_string();
        return;
    }
    let mut cut = trimmed.len();
    for (i, _) in trimmed.char_indices().rev() {
        if trimmed[i..].chars().next().unwrap().is_whitespace() {
            cut = i;
            break;
        }
        cut = i;
    }
    *buf = trimmed[..cut].to_string();
}

/// Read the current system clipboard as a string, if any.
pub(crate) fn read_clipboard_string(cx: &gpui::App) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
