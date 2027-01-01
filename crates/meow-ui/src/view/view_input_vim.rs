//! VimEngine key handling for `EditorView::handle_key_down`, split out of
//! `view_input.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use crate::view::view_editing;
use crate::view::view_pairs;
use gpui::{Context, KeyDownEvent, Window};
use meow_core::Mode;

/// Handle VimEngine key processing (Normal / Insert / Visual / VisualLine /
/// Replace). Called from `EditorView::handle_key_down` after all UI-layer
/// overlays and modal inputs have been processed.
pub(crate) fn handle_vim_engine_key(
    view: &mut EditorView,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) {
    if let Some(key_input) = crate::keymap::to_key_input(event) {
        // FIM ghost-completion keys (Insert mode only, only when a ghost is
        // active). These take priority so a ghost can be accepted/dismissed
        // before vim inserts the character.
        if view.session.vim.mode == Mode::Insert && view.luna.fim_ghost.is_some() {
            let key = event.keystroke.key.as_str();
            match key {
                "tab" => {
                    if let Some(buf) = view.session.workspace.active_buffer_mut() {
                        view.luna.accept_fim(buf);
                    }
                    cx.notify();
                    return;
                }
                "ctrl+right" => {
                    if let Some(buf) = view.session.workspace.active_buffer_mut() {
                        view.luna.accept_fim_word(buf);
                    }
                    cx.notify();
                    return;
                }
                "escape" => {
                    view.luna.dismiss_fim();
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }
        // Rename dialog: confirm on Enter, dismiss on Esc (before vim sees
        // the key so no newline is inserted).
        if view.session.completion_state.rename.visible {
            match event.keystroke.key.as_str() {
                "enter" => {
                    view.confirm_rename(cx, view.session.completion_state.rename.input.clone());
                    return;
                }
                "escape" => {
                    view.session.completion_state.rename.dismiss();
                    return;
                }
                _ => {}
            }
        }
        // SaveAs text input: route keys to edit the input path before vim
        // sees them (printable chars, Backspace, Delete, Left/Right,
        // Home/End, Enter, Esc).
        if matches!(
            view.session.dialog_state.dialog,
            Some(meow_engine::session_dialog::ConfirmDialog::SaveAs { .. })
        ) && view.handle_save_as_keystroke(&event.keystroke, cx)
        {
            return;
        }
        // Sync viewport_rows from the actual visible row count BEFORE
        // handling the key, so ViewportScroll math uses current rows.
        // Convert to a core key once; used both for auto-pairs and the engine.
        // `None` means the key is not a meaningful input (e.g. unknown
        // multi-character string) and must not insert a space.
        let Some(core_key) = key_input.to_core_key() else {
            cx.notify();
            return;
        };
        // Completion popup keys (escape / ↑↓ / C-n / C-p / Tab-Enter) are
        // handled before VimEngine so the popup never gets stuck.
        if crate::view::view_lsp_complete_keys::handle_completion_popup_keys(view, event, cx) {
            return;
        }
        // --- Live : ex-command suggestion dropdown (UI layer only) ---
        // Navigate the suggestion list with Up/Down/C-n/C-p, Tab to
        // complete. Enter and Escape fall through to VimEngine but reset
        // the suggestion index.
        if view.session.vim.mode == Mode::Command {
            let key_str = event.keystroke.key.as_str();
            let ctrl = event.keystroke.modifiers.control;
            if key_str == "down" || (ctrl && key_str == "n") {
                view.move_ex_suggest_idx(1);
                cx.notify();
                return;
            }
            if key_str == "up" || (ctrl && key_str == "p") {
                view.move_ex_suggest_idx(-1);
                cx.notify();
                return;
            }
            if key_str == "tab" {
                view.apply_ex_suggestion();
                cx.notify();
                return;
            }
            if key_str == "enter" || key_str == "escape" {
                view.ex_suggest_idx = 0;
            }
        }
        // --- Snippet tab-stop stepping (Insert mode only) ---
        if view.session.vim.mode == Mode::Insert
            && event.keystroke.key.as_str() == "tab"
            && view.snippet_session.is_some()
        {
            let shift = event.keystroke.modifiers.shift;
            if let Some(session) = view.snippet_session.as_mut() {
                if shift {
                    session.prev_stop();
                } else {
                    session.next_stop();
                }
            }
            if let Some(buf) = view.session.workspace.active_buffer_mut()
                && let Some((start, end)) = view
                    .snippet_session
                    .as_ref()
                    .and_then(|s| s.current_stop_range())
            {
                view.session.selection = crate::snippet_session::stop_selection(buf, start, end);
                buf.set_cursor_position(buf.char_to_pos(end));
            }
            cx.notify();
            return;
        }
        // --- Smart auto-pairs (Insert mode, UI layer only; VimEngine untouched) ---
        // Capture `o` / `O` in Normal mode BEFORE the engine runs, so we can
        // add smart indentation after the new line is opened (UI layer only;
        // nvim-oracle engine is untouched).
        let (is_o_below, open_target, open_text) = view.capture_open_line_context(&core_key);
        let prev_line_count = view
            .session
            .workspace
            .active_buffer()
            .map(|b| b.line_count())
            .unwrap_or(0);
        let outcome = if let Some(outcome) = view_pairs::handle_insert_pairs(view, core_key.clone())
        {
            outcome
        } else {
            view.session.handle_key(core_key)
        };
        // Smart auto-indent for `o` / `O` (UI layer only).
        // Only apply when the engine actually transitioned to Insert mode
        // and a new line was added (line count increased).
        if view.session.vim.mode == Mode::Insert
            && let (Some(target_line), Some(text)) = (open_target, open_text)
        {
            let buf = view.session.workspace.active_buffer();
            if let Some(b) = buf
                && b.line_count() > prev_line_count
            {
                view.apply_open_line_indent(is_o_below, target_line, &text);
            }
        }
        // Leaving Insert mode must never leave a ghost completion popup or an
        // active snippet tab-stop session.
        if view.session.vim.mode != Mode::Insert {
            view.session.completion_state.completion.dismiss();
            view.luna.dismiss_fim();
            view.snippet_session = None;
        }
        // Debounced FIM request on Insert-mode typing: request a ghost
        // suggestion after the user pauses typing (debounce), only when FIM is
        // opted in and no ghost is already active.
        if view.session.vim.mode == Mode::Insert
            && view.settings_fim_enabled
            && !crate::view::view_status_meta::active_buffer_large(view)
            && view.luna.fim_ghost.is_none()
        {
            let now = std::time::Instant::now();
            let paused = view.luna.fim_should_request(now);
            view.luna.fim_last_change = Some(now);
            if paused && let Some(buf) = view.session.workspace.active_buffer_mut() {
                let pos = buf.cursor_position();
                let line_text = buf.line_str(pos.line).unwrap_or_default();
                let prefix = line_text[..pos.col.min(line_text.len())].to_string();
                let suffix = line_text[pos.col.min(line_text.len())..].to_string();
                let language = "rust"; // TODO: derive from buffer language
                let _ = view.luna.request_fim(
                    std::path::Path::new(""), // path guard not available here
                    view.settings_fim_enabled,
                    &prefix,
                    &suffix,
                    language,
                    120,
                    0, // buffer_id placeholder
                    pos.line,
                    pos.col,
                );
            }
        }
        // Keep the shared dirty flag in sync for the OS window-close
        // handler (checked by `on_window_should_close`).
        view.session.dirty_flag.store(
            view.session.workspace.buffers.iter().any(|b| b.dirty),
            std::sync::atomic::Ordering::Relaxed,
        );
        // Signature help on '(' / ',' in Insert mode (char already inserted).
        let sig_ch = event
            .keystroke
            .key_char
            .as_deref()
            .unwrap_or(event.keystroke.key.as_str());
        if view.session.vim.mode == Mode::Insert && matches!(sig_ch, "(" | ",") {
            view.request_signature_at_cursor(cx);
        }
        view.lsp_sync_active_document();
        // Auto-trigger / update / dismiss completion in Insert mode
        // (handled in view_lsp_complete_keys so this file stays small).
        crate::view::view_lsp_complete_keys::handle_insert_autocomplete(view, cx);
        view.lsp_dispatch_pending(cx);
        EditorView::handle_key_outcome(view, outcome, window, cx);
        view_editing::sync_cursor_view(view, window);
        // --- Viewport scroll sync (Phase 3) ---
        if view.session.workspace.take_viewport_scroll_dirty() {
            view.session.workspace.scroll_top = view.session.workspace.viewport_top;
        } else {
            view.session.workspace.viewport_top = view.session.workspace.scroll_top;
        }
    }
}
