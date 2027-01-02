//! Completion popup keyboard handling.
//!
//! When the completion popup is open, navigation and acceptance keys are
//! intercepted here *before* VimEngine sees them, so the popup never gets
//! stuck and keyboard navigation (↑/↓, C-n/C-p, Tab/Enter) works.
//!
//! Statement punctuation (`;`, `,`, `(`, `)`, `{`, `}`, `[`, `]`, `=`, `:`,
//! `Space`, `<`, `>`) dismisses the popup and falls through to VimEngine so
//! the typed character is inserted directly into the buffer.

use crate::view::EditorView;
use gpui::{Context, KeyDownEvent};
use meow_core::Mode;

/// Statement punctuation that must dismiss the completion popup and insert
/// the character directly into the buffer (never force-accept a completion).
///
/// Note: `:`, `.`, `/` are omitted here because they are completion trigger
/// characters — they are dismissed by `handle_insert_autocomplete` instead
/// (empty token → dismiss) so they don't immediately re-trigger a new popup.
const COMPLETION_DISMISS_KEYS: &[&str] =
    &[";", ",", "(", ")", "{", "}", "[", "]", "=", " ", "<", ">"];

/// Handle completion-popup keys when the popup is open.
///
/// Returns `true` if the key was consumed by the popup (escape, ↑/↓/C-n/C-p,
/// Tab/Enter accept in Insert mode). Returns `false` when the popup is closed
/// or the key is not a completion key, so the caller can fall through to
/// VimEngine / auto-pairs / etc.
pub(crate) fn handle_completion_popup_keys(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    if !view.session.completion_state.completion.is_open() {
        return false;
    }
    let key = event.keystroke.key.as_str();
    let ctrl = event.keystroke.modifiers.control;
    if key == "escape" {
        view.session.completion_state.completion.dismiss();
        cx.notify();
        return true;
    }
    if key == "down" || (ctrl && key == "n") {
        view.session.completion_state.completion.select_next();
        cx.notify();
        return true;
    }
    if key == "up" || (ctrl && key == "p") {
        view.session.completion_state.completion.select_prev();
        cx.notify();
        return true;
    }
    // Statement punctuation dismisses the popup and lets VimEngine insert the
    // character directly into the buffer — never force-accept a completion.
    if COMPLETION_DISMISS_KEYS.contains(&key) {
        view.session.completion_state.completion.dismiss();
        cx.notify();
        return false;
    }
    if view.session.vim.mode == Mode::Insert && (key == "tab" || key == "enter") {
        // `Tab` always accepts; `Enter` only after explicit navigation.
        if key == "enter" && !view.session.completion_state.completion.explicitly_selected {
            return false;
        }
        let cur_col = view
            .get_buffer()
            .map(|b| b.cursor_position().col)
            .unwrap_or(0);
        view.accept_completion(cx, cur_col);
        return true;
    }
    false
}

/// Auto-trigger / update / dismiss completion in Insert mode.
///
/// Runs after a key has been applied to the buffer. The caller continues with
/// the normal key-outcome flow. Never auto-triggers in prose languages
/// (Markdown / PlainText).
pub(crate) fn handle_insert_autocomplete(view: &mut EditorView, cx: &mut Context<EditorView>) {
    if view.session.vim.mode != Mode::Insert {
        return;
    }
    let is_prose = view.get_buffer().is_some_and(|buf| {
        matches!(
            buf.language,
            meow_core::Language::Markdown | meow_core::Language::PlainText
        )
    });
    let (should_trigger, comp_open, _start_col, _cur_col, token) =
        view.get_buffer()
            .map_or((false, false, 0, 0, String::new()), |buf| {
                let pos = buf.cursor_position();
                let line = buf.line_str(pos.line).unwrap_or_default();
                let comp_open = view.session.completion_state.completion.is_open();
                if line.is_empty() || pos.col == 0 {
                    return (false, comp_open, 0, 0, String::new());
                }
                let last = line.chars().nth(pos.col.saturating_sub(1)).unwrap_or(' ');
                let trigger_char = matches!(last, '.' | ':' | '/');
                let trigger_seq = pos.col >= 2 && {
                    let end = pos.col.min(line.chars().count());
                    let suffix: String = line.chars().skip(end.saturating_sub(2)).take(2).collect();
                    suffix == "::" || suffix == "->"
                };
                let mut start = pos.col.min(line.chars().count());
                let chars: Vec<char> = line.chars().collect();
                while start > 0 {
                    match chars.get(start - 1) {
                        Some(c) if c.is_alphanumeric() || *c == '_' => start -= 1,
                        _ => break,
                    }
                }
                let token_len = pos.col - start;
                let token: String = chars[start..].iter().take(token_len).collect();
                (
                    trigger_char || trigger_seq || token_len >= 2,
                    comp_open,
                    start,
                    pos.col,
                    token,
                )
            });
    if comp_open {
        // Dismiss when the cursor moved off the anchor line.
        if let Some(buf) = view.get_buffer() {
            if buf.cursor_position().line != view.session.completion_state.completion.anchor_line {
                view.session.completion_state.completion.dismiss();
            } else if token.is_empty() || matches!(token.chars().last(), Some(' ') | Some('\t')) {
                // Whitespace or an empty token closes the popup.
                view.session.completion_state.completion.dismiss();
            } else {
                view.session
                    .completion_state
                    .completion
                    .update_prefix(token);
            }
        }
    } else if should_trigger && !is_prose {
        view.request_completion_at_cursor(cx);
    }
}
