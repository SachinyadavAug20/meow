//! Ctrl+K inline quick-edit key handling for [`EditorView`](crate::view::EditorView).
//!
//! Extracted from `view_input.rs` to keep that coordinator under the file-size
//! cap. Pure handling logic: zero rendering, zero `tokio`.

use gpui::{ClipboardItem, Context, KeyDownEvent, Keystroke};

use crate::luna::composer_input::{is_copy_key, send_luna_message};
use crate::luna::dock_tabs::LunaTab;
use crate::luna::input_editing::{FieldKeyResult, apply_field_key, read_clipboard_string};
use crate::view::EditorView;
use meow_core::Mode;
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::luna::LunaMode;

/// Whether a text-input modal is open, in which case global chords should be
/// deferred to the modal. Shared by `handle_key_down` and `maybe_toggle_inline_edit`.
pub(crate) fn is_text_input_modal_open(view: &EditorView) -> bool {
    view.theme_picker_open
        || view.palette_open
        || view.keybindings_open
        || view.find_replace_open
        || view.luna_ui.inline_edit_open
        || view.goto_line_input.is_some()
        || view.session.vim.mode == Mode::FilePicker
        || view.session.vim.mode == Mode::LiveGrep
        || matches!(view.session.vim.mode, Mode::Command)
        || matches!(view.session.vim.mode, Mode::Search { .. })
        || view
            .session
            .explorer
            .as_ref()
            .is_some_and(|e| e.prompt.is_some())
        || view.symbol_picker.open
        || view.ws_symbol_picker.open
        || view.branch_picker.open
        || view.snippet_picker.open
        || view.recent_picker.open
}

/// Handle a `Ctrl+K` press: toggle the inline quick-edit bar open/closed and
/// clear its input. Returns `true` when the key was consumed (a `Ctrl+K`
/// with no modal dialog open).
pub(crate) fn maybe_toggle_inline_edit(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    keystroke: &Keystroke,
) -> bool {
    if is_text_input_modal_open(view)
        || !keystroke.modifiers.control
        || keystroke.modifiers.alt
        || keystroke.modifiers.shift
        || keystroke.key != "k"
    {
        return false;
    }
    view.luna_ui.inline_edit_open = !view.luna_ui.inline_edit_open;
    view.luna_ui.inline_edit_input.clear();
    if view.luna_ui.inline_edit_open {
        view.focus_stack
            .push(crate::focus_stack::UiLayer::InlineEdit);
        view.reset_composer_blink(cx);
    } else {
        view.focus_stack
            .remove(crate::focus_stack::UiLayer::InlineEdit);
    }
    cx.notify();
    true
}

/// Handle keys while the inline edit bar is open. Returns `true` when the key
/// was consumed (Escape closes, Enter submits, everything else edits the
/// instruction).
pub(crate) fn handle_inline_edit_key(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    let keystroke = &event.keystroke;
    let clipboard_text = read_clipboard_string(cx);

    // Ctrl+C: copy the inline edit instruction to the clipboard.
    if is_copy_key(keystroke) && !view.luna_ui.inline_edit_input.is_empty() {
        cx.write_to_clipboard(ClipboardItem::new_string(
            view.luna_ui.inline_edit_input.clone(),
        ));
        cx.notify();
        return true;
    }

    let result = apply_field_key(
        &mut view.luna_ui.inline_edit_input,
        event,
        clipboard_text,
        false, // single-line
    );
    match result {
        FieldKeyResult::Escape => {
            view.luna_ui.inline_edit_open = false;
            view.luna_ui.inline_edit_input.clear();
            view.focus_stack
                .remove(crate::focus_stack::UiLayer::InlineEdit);
            cx.notify();
            true
        }
        FieldKeyResult::Submit => {
            let instruction = view.luna_ui.inline_edit_input.trim().to_string();
            if !instruction.is_empty() {
                submit_inline_edit(view, cx, instruction);
            } else {
                view.luna_ui.inline_edit_open = false;
                view.luna_ui.inline_edit_input.clear();
                view.focus_stack
                    .remove(crate::focus_stack::UiLayer::InlineEdit);
                cx.notify();
            }
            true
        }
        FieldKeyResult::Changed | FieldKeyResult::Ignored => {
            cx.notify();
            true
        }
    }
}

/// Submit an inline edit instruction: snapshot the active buffer's selection
/// (or a 15 line cursor window) as a `Sel` context pill, open the Luna dock in
/// Controlled chat mode, and dispatch the instruction live.
pub(crate) fn submit_inline_edit(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    instruction: String,
) {
    let pill = inline_edit_context_pill(view);
    // Dedup against existing context pills by path + line range.
    let already = view
        .luna_ui
        .context
        .iter()
        .any(|p| p.path == pill.path && p.line_range == pill.line_range);
    if !already {
        view.luna_ui.context.push(pill);
    }
    view.luna_ui.luna_open = true;
    view.luna_ui.tab = LunaTab::Chat;
    view.luna.luna_mode = LunaMode::Controlled;
    view.luna_ui.chat_input = instruction;
    view.luna_ui.inline_edit_open = false;
    view.luna_ui.inline_edit_input.clear();
    view.focus_stack
        .remove(crate::focus_stack::UiLayer::InlineEdit);
    view.focus_luna_pane();
    send_luna_message(view, cx);
}

/// Build the context pill for the inline edit: the active buffer path with the
/// visual selection range, or 15 lines around the cursor as a fallback.
fn inline_edit_context_pill(view: &EditorView) -> ContextPill {
    let active_buf = view.session.workspace.active_buffer();
    let path = active_buf
        .and_then(|b| b.path.as_ref())
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "<buffer>".to_string());
    let line_count = active_buf.map(|b| b.line_count()).unwrap_or(1);
    let cursor_line = active_buf.map(|b| b.cursor.line).unwrap_or(0);
    let line_range = if let Some((start, end)) = view.session.vim.visual_range {
        Some((start.min(end), start.max(end)))
    } else {
        let start = cursor_line.saturating_sub(15);
        let end = (cursor_line + 15).min(line_count.saturating_sub(1));
        Some((start, end))
    };
    ContextPill {
        path,
        line_range,
        kind: ContextPillKind::Sel,
        pinned: false,
    }
}
