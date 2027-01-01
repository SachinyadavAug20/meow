//! Case/text transform actions for the Command Palette.
//!
//! The pure-Rust transforms live in [`crate::meow_core::text_transforms`]
//! (`CaseTransform`, `transform_case`, `deduplicate_lines`, `word_at_cursor`).
//! Each action performs a single `Buffer::replace_range` so the whole
//! transformation is one undoable edit.

use crate::view::EditorView;
use gpui::Context;
use meow_core::indent_detection::IndentStyle;
use meow_core::{CaseTransform, Position, Selection};

/// Apply `mode` to the active selection, or to the word under the cursor when
/// there is no selection, as a single undoable buffer edit.
pub(crate) fn transform_selection_case(
    view: &mut EditorView,
    mode: meow_core::CaseTransform,
    cx: &mut Context<EditorView>,
) {
    let Some(buf) = view.session.workspace.active_buffer_mut() else {
        return;
    };
    let sel = view.session.selection;

    if !sel.is_empty() {
        let start = buf.pos_to_char(sel.start());
        let end = buf.pos_to_char(sel.end());
        let text = buf
            .rope
            .get_slice(start..end)
            .map(|s| s.to_string())
            .unwrap_or_default();
        if text.is_empty() {
            return;
        }
        let transformed = meow_core::transform_case(&text, mode);
        buf.replace_range(start, end, &transformed);
        view.session.selection =
            Selection::caret(buf.char_to_pos(start + transformed.chars().count()));
        cx.notify();
        return;
    }

    // No selection: transform the word under the cursor.
    let cursor_line = buf.cursor.line;
    let cursor_col = buf.cursor.col;
    let line_start_char = buf.pos_to_char(Position {
        line: cursor_line,
        col: 0,
    });
    let line_text = buf.line_str(cursor_line).unwrap_or_default();
    let (word, start_col, end_col) = match meow_core::word_at_cursor(&line_text, cursor_col) {
        Some(w) => w,
        None => return,
    };
    let transformed = meow_core::transform_case(word, mode);
    if transformed == word {
        return;
    }
    let char_start = line_start_char + start_col;
    let char_end = line_start_char + end_col;
    buf.replace_range(char_start, char_end, &transformed);
    view.session.selection =
        Selection::caret(buf.char_to_pos(char_start + transformed.chars().count()));
    cx.notify();
}

/// Deduplicate the selected lines, or the entire buffer when there is no
/// selection, as a single undoable buffer edit.
pub(crate) fn deduplicate_selection_lines(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let Some(buf) = view.session.workspace.active_buffer_mut() else {
        return;
    };
    let sel = view.session.selection;

    let (char_start, char_end, text) = if !sel.is_empty() {
        let start = buf.pos_to_char(sel.start());
        let end = buf.pos_to_char(sel.end());
        let text = buf
            .rope
            .get_slice(start..end)
            .map(|s| s.to_string())
            .unwrap_or_default();
        (start, end, text)
    } else {
        let len = buf.rope.len_chars();
        let text = buf
            .rope
            .get_slice(0..len)
            .map(|s| s.to_string())
            .unwrap_or_default();
        (0, len, text)
    };

    if text.is_empty() {
        return;
    }
    let deduped = meow_core::deduplicate_lines(&text);
    if deduped == text {
        return;
    }
    buf.replace_range(char_start, char_end, &deduped);
    view.session.selection =
        Selection::caret(buf.char_to_pos(char_start + deduped.chars().count()));
    cx.notify();
}

/// Dispatch `edit.*` palette commands (sort, snippet, indent conversion, case
/// transforms, deduplicate) as a single entry point so `view_palette_actions`
/// stays small. Returns `true` when `id` was handled.
pub(crate) fn handle_edit_command(
    view: &mut EditorView,
    id: &str,
    cx: &mut Context<EditorView>,
) -> bool {
    use crate::view::view_indent_commands::convert_indentation_command;

    match id {
        "edit.sort-lines" => {
            view.sort_selection_lines(cx);
            true
        }
        "edit.sort-lines-descending" => {
            view.sort_selection_lines_descending(cx);
            true
        }
        "edit.trim-trailing-whitespace" => {
            view.trim_trailing_whitespace_selection(cx);
            true
        }
        "edit.insert-snippet" => {
            view.open_snippet_picker(cx);
            true
        }
        "edit.transform-snake" => {
            transform_selection_case(view, CaseTransform::Snake, cx);
            true
        }
        "edit.transform-camel" => {
            transform_selection_case(view, CaseTransform::Camel, cx);
            true
        }
        "edit.transform-pascal" => {
            transform_selection_case(view, CaseTransform::Pascal, cx);
            true
        }
        "edit.transform-upper-case" => {
            transform_selection_case(view, CaseTransform::Upper, cx);
            true
        }
        "edit.transform-kebab" => {
            transform_selection_case(view, CaseTransform::Kebab, cx);
            true
        }
        "edit.deduplicate-lines" => {
            deduplicate_selection_lines(view, cx);
            true
        }
        "edit.convert-indent-spaces-4"
        | "edit.convert-indent-spaces-2"
        | "edit.convert-indent-tabs" => {
            let target = match id {
                "edit.convert-indent-spaces-4" => IndentStyle::Spaces(4),
                "edit.convert-indent-spaces-2" => IndentStyle::Spaces(2),
                _ => IndentStyle::Tabs(4),
            };
            convert_indentation_command(view, target, cx);
            true
        }
        _ => false,
    }
}
