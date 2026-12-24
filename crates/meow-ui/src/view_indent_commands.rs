//! Indentation conversion commands for the Command Palette.
//!
//! Pure presentation logic over [`crate::view::EditorView`]: converts the
//! active buffer's leading indentation to a target style.

use crate::view::EditorView;
use gpui::Context;
use meow_core::indent_detection::IndentStyle;

/// Convert the active buffer's leading indentation to `target`.
///
/// Rebuilds the buffer text line-by-line (leading whitespace only), converts
/// it via [`meow_core::indent_detection::convert_indentation`], and rewrites the buffer
/// when the result differs. Updates `view.indent_style` and shows a status
/// message.
pub(crate) fn convert_indentation_command(
    view: &mut EditorView,
    target: IndentStyle,
    cx: &mut Context<EditorView>,
) {
    let Some(buf) = view.session.workspace.active_buffer_mut() else {
        return;
    };
    let line_count = buf.line_count();
    if line_count == 0 {
        return;
    }
    let text: String = (0..line_count)
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    let converted = meow_core::indent_detection::convert_indentation(&text, target);
    if converted != text {
        let len = buf.len_chars();
        buf.replace_range(0, len, &converted);
        buf.dirty = true;
    }
    view.indent_style = target;
    view.session
        .workspace
        .set_status(format!("Indentation: {}", target.status_label()));
    cx.notify();
}
