//! Cursor-aware text-field key handling for the Luna composer.
//!
//! Centralizes the editing chords that operate on a text buffer with an
//! explicit cursor position (char index), so the composer caret can be placed
//! anywhere in the text, not just at the end.
//!
//! Pure logic: zero `gpui` rendering, zero `tokio`.

use gpui::KeyDownEvent;

use crate::luna::input_editing::FieldKeyResult;
use crate::luna::input_editing::{cap_utf8_bytes, collapse_newlines};

/// Apply a key event to a mutable text buffer with an explicit cursor position
/// (char index). This is used by the Luna composer so the caret can be placed
/// anywhere in the text, not just at the end.
///
/// `cursor` is updated in place: left/right/home/end/word jumps move it,
/// backspace/delete remove at it, and printable input is inserted at it.
pub(crate) fn apply_cursor_key(
    buf: &mut String,
    cursor: &mut usize,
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

    let len_chars = buf.chars().count();
    *cursor = (*cursor).min(len_chars);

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
                *cursor = do_paste_at(buf, *cursor, clipboard_text, multiline);
                return FieldKeyResult::Changed;
            }
        }
        // Delete word backward: Ctrl+Backspace / Alt+Backspace
        if (ctrl || alt) && !platform && key == "backspace" {
            delete_word_backward_at(buf, cursor);
            return FieldKeyResult::Changed;
        }
        // Clear line / move to start: Ctrl+U / Ctrl+A
        if ctrl && !alt && !platform {
            if key == "u" {
                buf.clear();
                *cursor = 0;
                return FieldKeyResult::Changed;
            }
            if key == "a" {
                *cursor = 0;
                return FieldKeyResult::Changed;
            }
        }
        return FieldKeyResult::Ignored;
    }

    // --- No modifiers --------------------------------------------------
    match key {
        "backspace" => {
            if *cursor > 0 {
                let byte = cursor_byte_offset(buf, *cursor);
                let prev_byte = cursor_byte_offset(buf, *cursor - 1);
                buf.replace_range(prev_byte..byte, "");
                *cursor -= 1;
            }
            return FieldKeyResult::Changed;
        }
        "delete" => {
            if *cursor < len_chars {
                let byte = cursor_byte_offset(buf, *cursor);
                let next_byte = cursor_byte_offset(buf, *cursor + 1);
                buf.replace_range(byte..next_byte, "");
            }
            return FieldKeyResult::Changed;
        }
        "enter" => {
            if !shift {
                return FieldKeyResult::Submit;
            }
            if multiline {
                insert_char_at(buf, cursor, '\n');
                return FieldKeyResult::Changed;
            }
            return FieldKeyResult::Submit;
        }
        "home" => {
            *cursor = 0;
            return FieldKeyResult::Changed;
        }
        "end" => {
            *cursor = buf.chars().count();
            return FieldKeyResult::Changed;
        }
        "left" => {
            *cursor = (*cursor).saturating_sub(1);
            return FieldKeyResult::Changed;
        }
        "right" => {
            *cursor = (*cursor + 1).min(buf.chars().count());
            return FieldKeyResult::Changed;
        }
        "escape" => return FieldKeyResult::Escape,
        _ => {}
    }

    // Ctrl+Left / Ctrl+Right: word jumps.
    if ctrl && !alt && !platform && !shift {
        match key {
            "left" => {
                *cursor = jump_word_left(buf, *cursor);
                return FieldKeyResult::Changed;
            }
            "right" => {
                *cursor = jump_word_right(buf, *cursor);
                return FieldKeyResult::Changed;
            }
            _ => {}
        }
    }

    // Printable character (prefer key_char on Wayland/Linux).
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !key.starts_with('<')
    {
        insert_str_at(buf, cursor, ch);
        return FieldKeyResult::Changed;
    }

    // Wayland/X11 fallback: some compositors don't set `key_char` for every
    // printable key. When no modifier is held and the key is a single
    // printable character, accept it.
    if !ctrl && !alt && !shift && !platform {
        if key == "space" {
            insert_char_at(buf, cursor, ' ');
            return FieldKeyResult::Changed;
        }
        let mut chars = key.chars();
        if let Some(ch) = chars.next()
            && chars.next().is_none()
            && !ch.is_control()
        {
            insert_char_at(buf, cursor, ch);
            return FieldKeyResult::Changed;
        }
    }

    FieldKeyResult::Ignored
}

/// Insert `ch` into `buf` at the current cursor, advancing the cursor.
fn insert_char_at(buf: &mut String, cursor: &mut usize, ch: char) {
    let byte = cursor_byte_offset(buf, *cursor);
    buf.insert(byte, ch);
    *cursor += 1;
}

/// Insert `s` into `buf` at the current cursor, advancing the cursor.
fn insert_str_at(buf: &mut String, cursor: &mut usize, s: &str) {
    let byte = cursor_byte_offset(buf, *cursor);
    buf.insert_str(byte, s);
    *cursor += s.chars().count();
}

/// Paste `clipboard_text` into `buf` at the cursor, advancing the cursor.
fn do_paste_at(
    buf: &mut String,
    cursor: usize,
    clipboard_text: Option<String>,
    multiline: bool,
) -> usize {
    let Some(text) = clipboard_text.filter(|t| !t.is_empty()) else {
        return cursor;
    };
    const CAP: usize = 64 * 1024;
    let text = cap_utf8_bytes(&text, CAP);
    let insert = if multiline {
        text.to_string()
    } else {
        collapse_newlines(text).trim_end().to_string()
    };
    if insert.is_empty() {
        return cursor;
    }
    let byte = cursor_byte_offset(buf, cursor);
    buf.insert_str(byte, &insert);
    cursor + insert.chars().count()
}

/// Delete the word before the cursor, updating the cursor.
fn delete_word_backward_at(buf: &mut String, cursor: &mut usize) {
    let len_chars = buf.chars().count();
    let c = (*cursor).min(len_chars);
    if c == 0 {
        return;
    }
    let byte = cursor_byte_offset(buf, c);
    let prefix = &buf[..byte];
    let trimmed = prefix.trim_end();
    let ws_stripped = prefix.len() != trimmed.len();
    let new_cursor = if ws_stripped {
        // Only strip trailing whitespace.
        trimmed.chars().count()
    } else {
        // Delete the trailing non-whitespace run.
        let mut cut = trimmed.len();
        for (i, _) in trimmed.char_indices().rev() {
            if trimmed[i..].chars().next().unwrap().is_whitespace() {
                cut = i;
                break;
            }
            cut = i;
        }
        cut
    };
    let del_byte = cursor_byte_offset(buf, new_cursor);
    buf.replace_range(del_byte..byte, "");
    *cursor = new_cursor;
}

/// Byte offset of the `char_cursor`-th character (0-based) in `buf`.
pub(crate) fn cursor_byte_offset(buf: &str, char_cursor: usize) -> usize {
    buf.char_indices()
        .map(|(i, _)| i)
        .nth(char_cursor)
        .unwrap_or(buf.len())
}

/// Clamp a char-index cursor into valid range for `buf`.
pub(crate) fn clamp_cursor(buf: &str, cursor: usize) -> usize {
    cursor.min(buf.chars().count())
}

/// Move the cursor to the start of the previous word (Ctrl+Left).
pub(crate) fn jump_word_left(buf: &str, cursor: usize) -> usize {
    if cursor == 0 {
        return 0;
    }
    let chars: Vec<char> = buf.chars().collect();
    let mut i = cursor;
    while i > 0 && chars[i - 1].is_whitespace() {
        i -= 1;
    }
    if i == 0 {
        return 0;
    }
    while i > 0 && !chars[i - 1].is_whitespace() {
        i -= 1;
    }
    cursor_byte_offset(buf, i)
}

/// Move the cursor to the start of the next word (Ctrl+Right).
pub(crate) fn jump_word_right(buf: &str, cursor: usize) -> usize {
    let chars: Vec<char> = buf.chars().collect();
    let len = chars.len();
    if cursor >= len {
        return len;
    }
    let mut i = cursor;
    while i < len && chars[i].is_whitespace() {
        i += 1;
    }
    if i >= len {
        return len;
    }
    while i < len && !chars[i].is_whitespace() {
        i += 1;
    }
    cursor_byte_offset(buf, i)
}
