//! Rendering for the Luna composer input text, including the cursor-aware
//! blinking caret.
//!
//! The caret paints at `composer_cursor` (a UTF-8 char index into
//! `chat_input`), splitting the text into `before | caret | after` so the
//! insertion point is visible anywhere in the buffer, not just at the end.
//! Pure rendering: no state mutation here.

use crate::luna::input_editing_cursor::cursor_byte_offset;
use crate::{theme::Theme, view::EditorView};
use gpui::{Div, ParentElement, Styled, div, px};

/// Render the composer input text with an optional blinking caret.
///
/// When empty AND focused: shows a blinking 2px×14px caret to the left of the
/// muted placeholder so the insertion point is unmistakable even before the
/// first character is typed.
/// When non-empty: shows the text lines with a blinking caret at the
/// `composer_cursor` split point on the cursor's line (`before | caret |
/// after`). The placeholder is invisible when blink is off so layout never
/// jitters.
pub(crate) fn render_composer_input(
    view: &EditorView,
    focused: bool,
    blink_on: bool,
    theme: &Theme,
) -> Div {
    if view.luna_ui.chat_input.is_empty() {
        return render_empty_input(focused, blink_on, theme);
    }

    let cursor = view
        .luna_ui
        .composer_cursor
        .min(view.luna_ui.chat_input.chars().count());
    let lines: Vec<&str> = view.luna_ui.chat_input.lines().collect();

    // Locate the line and char offset containing `cursor`.
    let (mut cursor_line, mut cursor_char) = (0usize, 0usize);
    let mut remaining = cursor;
    for (i, line) in lines.iter().enumerate() {
        let line_chars = line.chars().count() + 1; // +1 for the newline
        if remaining < line_chars {
            cursor_line = i;
            cursor_char = remaining;
            break;
        }
        remaining -= line_chars;
    }

    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .children(lines.into_iter().enumerate().map(move |(_i, line)| {
            render_input_line(
                line,
                _i == cursor_line,
                cursor_char,
                focused,
                blink_on,
                theme,
            )
        }))
}

/// Empty input: blinking caret before the muted placeholder.
fn render_empty_input(focused: bool, blink_on: bool, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .child(if focused {
            render_caret(blink_on, theme)
        } else {
            div()
        })
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Ask luna about your code…"),
        )
}

/// One input line: plain text, or `before | caret | after` on the cursor line.
fn render_input_line(
    line: &str,
    is_cursor_line: bool,
    cursor_char: usize,
    focused: bool,
    blink_on: bool,
    theme: &Theme,
) -> Div {
    let mut row = div().flex().flex_row().items_center();
    if is_cursor_line && focused {
        let byte = cursor_byte_offset(line, cursor_char.min(line.chars().count()));
        let before = &line[..byte];
        let after = &line[byte..];
        row = row.child(div().child(before.to_string()));
        row = row.child(render_caret(blink_on, theme));
        row = row.child(div().child(after.to_string()));
    } else {
        row = row.child(div().child(line.to_string()));
        row = row.child(if is_cursor_line && focused && blink_on {
            // Caret at end of line when cursor sits past the text.
            render_caret(true, theme)
        } else {
            div()
        });
    }
    row
}

/// Blinking 2px × 16px caret in `theme.accent`.
fn render_caret(blink_on: bool, theme: &Theme) -> Div {
    div()
        .w(px(2.0))
        .h(px(16.0))
        .flex_shrink_0()
        .rounded_none()
        .bg(if blink_on {
            gpui::Background::from(gpui::rgb(theme.accent))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
}
