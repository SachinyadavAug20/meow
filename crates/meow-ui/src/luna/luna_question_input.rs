//! Custom clarifying-question input handling for the Luna composer.
//!
//! Routes keyboard input to a custom clarifying-answer text field while it is
//! focused.

use crate::luna::composer_input::is_copy_key;
use crate::luna::input_editing::{FieldKeyResult, apply_field_key, read_clipboard_string};
use crate::view::EditorView;
use gpui::Context;
use gpui::{ClipboardItem, KeyDownEvent};

/// Route keyboard input to a custom clarifying-answer text field while it is
/// focused. Returns `true` if the key was consumed.
pub(crate) fn handle_luna_question_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    let Some(qid) = view.luna_ui.custom_qid.clone() else {
        return false;
    };
    let keystroke = &event.keystroke;

    let clipboard_text = read_clipboard_string(cx);

    // Ctrl+C: copy the custom answer.
    if is_copy_key(keystroke)
        && let Some(answer) = view.luna_ui.answers.get(&qid)
        && !answer.is_empty()
    {
        cx.write_to_clipboard(ClipboardItem::new_string(answer.clone()));
        cx.notify();
        return true;
    }

    let answer = match view.luna_ui.answers.get_mut(&qid) {
        Some(a) => a,
        None => return false,
    };
    let result = apply_field_key(answer, event, clipboard_text, false);
    match result {
        FieldKeyResult::Escape => {
            view.luna_ui.custom_qid = None;
            cx.notify();
            true
        }
        FieldKeyResult::Changed | FieldKeyResult::Submit | FieldKeyResult::Ignored => {
            cx.notify();
            true
        }
    }
}
