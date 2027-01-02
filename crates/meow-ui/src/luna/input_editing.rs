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
                if paste_into(buf, clipboard_text, multiline) {
                    return FieldKeyResult::Changed;
                }
                return FieldKeyResult::Ignored;
            }
        }
        // Delete word backward: Ctrl+Backspace / Alt+Backspace.
        // Recognizing the chord counts as handled even when the buffer is
        // empty (nothing to delete), matching the historical behavior.
        if (ctrl || alt) && !platform && key == "backspace" {
            let _ = delete_word_backward(buf);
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

    // Printable character (prefer key_char on Wayland/Linux). Only reject
    // multi-character Vim angle notation (e.g. `<Esc>`), never literal `<`.
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !(key.starts_with('<') && key.len() > 1)
    {
        buf.push_str(ch);
        return FieldKeyResult::Changed;
    }

    // Wayland/X11 fallback: some compositors (Hyprland, etc.) don't set
    // `key_char` for every printable key. When no modifier is held and the
    // key is a single printable character, accept it.
    if !ctrl && !alt && !shift && !platform {
        if key == "space" {
            buf.push(' ');
            return FieldKeyResult::Changed;
        }
        let mut chars = key.chars();
        if let Some(ch) = chars.next()
            && chars.next().is_none()
            && !ch.is_control()
        {
            buf.push(ch);
            return FieldKeyResult::Changed;
        }
    }

    FieldKeyResult::Ignored
}

/// Paste `clipboard_text` into `buf`, collapsing embedded `\r`/`\n` to single
/// spaces for single-line fields. Returns `true` if `buf` changed.
///
/// Caps a single paste at 64 KiB, cut on a UTF-8 character boundary. Order
/// matters: `\r\n` collapses before lone `\r`/`\n`.
pub(crate) fn paste_into(
    buf: &mut String,
    clipboard_text: Option<String>,
    multiline: bool,
) -> bool {
    let Some(text) = clipboard_text.filter(|t| !t.is_empty()) else {
        return false;
    };

    const CAP: usize = 64 * 1024;
    let text = cap_utf8_bytes(&text, CAP);

    let insert = if multiline {
        text.to_string()
    } else {
        collapse_newlines(text).trim_end().to_string()
    };

    if insert.is_empty() {
        return false;
    }
    buf.push_str(&insert);
    true
}

/// Replace `\r\n`, `\r`, and `\n` with single spaces so pasted multi-line text
/// stays on one line in a single-line field.
pub(crate) fn collapse_newlines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            // `\r\n` collapses to a single space; lone `\r`/`\n` to a space.
            '\r' => {
                out.push(' ');
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
            }
            '\n' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

/// Delete the word behind the cursor (end of `buf`), stripping trailing
/// whitespace first; if trailing whitespace was present, only that is
/// removed, otherwise the trailing non-whitespace run is removed on UTF-8
/// char boundaries. Returns `true` if `buf` changed.
pub(crate) fn delete_word_backward(buf: &mut String) -> bool {
    let trimmed = buf.trim_end();
    if trimmed.len() != buf.len() {
        *buf = trimmed.to_string();
        return true;
    }
    let mut cut = trimmed.len();
    for (i, _) in trimmed.char_indices().rev() {
        let Some(c) = trimmed[i..].chars().next() else {
            break;
        };
        if c.is_whitespace() {
            cut = i;
            break;
        }
        cut = i;
    }
    if cut == trimmed.len() {
        return false;
    }
    *buf = trimmed[..cut].to_string();
    true
}

/// Cut `text` to at most `max_bytes` bytes on a UTF-8 character boundary.
pub(crate) fn cap_utf8_bytes(text: &str, max_bytes: usize) -> &str {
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

/// Read the current system clipboard as a string, if any.
pub(crate) fn read_clipboard_string(cx: &gpui::App) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

// Unit tests live in [`crate::luna::input_editing_tests`].
