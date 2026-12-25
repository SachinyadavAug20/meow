//! Luna composer input handling: Send/Stop, wake-driven streaming, and
//! settings-panel keyboard input.
//!
//! Context-pill resolution and live-loop buffer reloading live in
//! `composer_context`.

use gpui::{ClipboardItem, KeyDownEvent};
use std::sync::Arc;
use std::sync::mpsc;

use crate::{
    luna::composer_context::{
        CONTEXT_PILL_MAX_BYTES, drain_and_reload_modified_files, resolve_context_pill,
    },
    luna::diff_review::accept_pending_diff,
    luna::input_editing::{FieldKeyResult, apply_field_key, read_clipboard_string},
    view::EditorView,
};
use meow_engine::luna::engine_provider::start_turn;
use meow_engine::luna::{ChatMessage, ContentPart, Role, WakeCallback, load_image_part};

pub(crate) use crate::luna::luna_question_input::handle_luna_question_input;

/// Send the current input to the Luna engine and start streaming.
pub(crate) fn send_luna_message(view: &mut EditorView, cx: &mut gpui::Context<EditorView>) {
    let text = std::mem::take(&mut view.luna_ui.chat_input);
    if text.trim().is_empty() {
        return;
    }
    // Record the submitted prompt in history (dedupes consecutive repeats).
    view.prompt_history.push(text.clone());
    view.prompt_history.reset_navigation();
    // Slash commands are handled locally and never forwarded to the LLM.
    if text.trim_start().starts_with('/') {
        crate::luna::slash_commands::dispatch(view, cx, &text);
        return;
    }

    // Assemble the user prompt text, prepending resolved context pill content
    // (File / Sel / Diag) ahead of the user's text. Each pill resolves at send
    // time to real, bounded content rather than just its label.
    let context_blocks: String = view
        .luna_ui
        .context
        .iter()
        .filter_map(|p| resolve_context_pill(view, p, CONTEXT_PILL_MAX_BYTES))
        .collect::<Vec<_>>()
        .join("\n---\n");
    let prompt = if context_blocks.is_empty() {
        text
    } else {
        format!("{context_blocks}\n\n---\n\n{text}")
    };

    // Clear only unpinned context pills so they don't stay stuck above the
    // composer on subsequent turns; pinned pills survive across turns.
    view.luna_ui.context.retain(|p| p.pinned);

    // Build multimodal parts: text first, then each attached image as
    // `ContentPart::ImageBase64`. Non-fatal image errors surface as a status
    // message instead of aborting the send.
    let mut parts: Vec<ContentPart> = vec![ContentPart::Text(prompt)];
    let mut image_errors: Vec<String> = Vec::new();
    for img_path in std::mem::take(&mut view.luna_ui.attached_images) {
        match load_image_part(std::path::Path::new(&img_path)) {
            Ok(part) => parts.push(part),
            Err(e) => image_errors.push(e),
        }
    }
    if !image_errors.is_empty() {
        view.session.workspace.set_status(image_errors.join("; "));
    }

    let user_msg = ChatMessage {
        role: Role::User,
        parts,
    };

    // Zero-polling wake bridge: the runtime invokes `wake` on every event;
    // the spawn task blocks on `wake_rx`, drains `poll_stream`, and notifies.
    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake_rx = Arc::new(std::sync::Mutex::new(wake_rx));
    let wake: WakeCallback = Arc::new(move || {
        let _ = wake_tx.send(());
    });
    start_turn(&mut view.luna, user_msg, wake);

    let weak = cx.entity().downgrade();
    let wake_rx_for_task = wake_rx.clone();
    cx.spawn(async move |_this, cx| {
        loop {
            // Non-blocking wake bridge: use a GPUI timer (never blocks a
            // background executor thread on a synchronous std::mpsc::recv())
            // combined with try_recv() to drain all queued wake signals.
            cx.background_executor()
                .timer(std::time::Duration::from_millis(25))
                .await;
            let wake_rx_for_task = wake_rx_for_task.clone();
            let _ = cx
                .background_executor()
                .spawn(async move {
                    let guard = wake_rx_for_task.lock().unwrap_or_else(|e| e.into_inner());
                    // Drain all queued wake signals without blocking.
                    while guard.try_recv().is_ok() {}
                })
                .await;
            let view = match weak.upgrade() {
                Some(v) => v,
                None => return,
            };
            let mut changed = false;
            let mut should_stop = false;
            view.update(cx, |view, cx| {
                changed = view.luna.poll_stream();
                should_stop = !view.luna.streaming;
                // Reload any open buffers the live loop wrote to disk.
                drain_and_reload_modified_files(view, cx);
                if changed {
                    cx.notify();
                }
            })
            .ok();
            if should_stop {
                return;
            }
        }
    })
    .detach();
}

/// Route keyboard input to the Luna composer while the dock is open.
pub(crate) fn handle_luna_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut gpui::Context<EditorView>,
) {
    let keystroke = &event.keystroke;

    // Mention picker takes priority over normal input while active (checked
    // before prompt-history navigation so @-picker Up/Down is never hijacked).
    if view.luna_ui.mention_query.is_some()
        && crate::luna::mention_picker::handle_mention_input(view, event, cx)
    {
        return;
    }

    // Up/Down navigate the composer prompt history for single-line input. The
    // first Up preserves the in-progress draft; Down restores it past the
    // newest entry.
    if keystroke.key == "up" && !view.luna_ui.chat_input.contains('\n') {
        let _ = view
            .prompt_history
            .navigate_up(&view.luna_ui.chat_input)
            .map(|prev| view.luna_ui.chat_input = prev);
        cx.notify();
        return;
    }
    if keystroke.key == "down" && !view.luna_ui.chat_input.contains('\n') {
        let _ = view.prompt_history.navigate_down().map(|next| {
            view.luna_ui.chat_input = next;
        });
        cx.notify();
        return;
    }

    // Ctrl+Enter: accept an active PendingDiff without touching the mouse.
    if keystroke.key == "enter"
        && keystroke.modifiers.control
        && (view.luna.pending_diff.is_some() || view.luna_ui.pending_diff.is_some())
    {
        accept_pending_diff(view, cx);
        return;
    }

    // Read the system clipboard once for paste (Ctrl+V / Cmd+V).
    let clipboard_text = read_clipboard_string(cx);

    let result = apply_field_key(
        &mut view.luna_ui.chat_input,
        event,
        clipboard_text,
        true, // multiline
    );
    let was_changed = matches!(result, FieldKeyResult::Changed);
    // Restart the composer blink caret on every keystroke so the caret stays
    // solid while actively typing and blinks smoothly once idle.
    if was_changed {
        view.reset_composer_blink(cx);
    }
    match result {
        FieldKeyResult::Submit => {
            if !view.luna_ui.chat_input.trim().is_empty() {
                send_luna_message(view, cx);
            }
        }
        FieldKeyResult::Escape => {
            // When the composer has focus, Escape returns focus to the code
            // editor instead of closing the whole dock. Otherwise dismiss only
            // the innermost active layer: History Drawer -> Prompt Proxy -> Luna Dock.
            if view.luna_ui.composer_focused {
                view.luna_ui.composer_focused = false;
                cx.notify();
            } else if view.luna_ui.history_open {
                view.luna_ui.history_open = false;
            } else if view.luna_ui.proxy_open {
                view.luna_ui.proxy_open = false;
            } else {
                view.luna_ui.luna_open = false;
            }
            cx.notify();
        }
        FieldKeyResult::Changed | FieldKeyResult::Ignored => cx.notify(),
    }

    // Activate the `@`-mention picker when `@` is typed at input start or
    // after whitespace.
    let _ = crate::luna::mention_picker::try_activate_mention(view, cx, was_changed);

    // Ctrl+C: copy the focused composer text to the system clipboard.
    if is_copy_key(keystroke) && !view.luna_ui.chat_input.is_empty() {
        cx.write_to_clipboard(ClipboardItem::new_string(view.luna_ui.chat_input.clone()));
        cx.notify();
    }
}

/// Route keyboard input to the Luna settings panel while it is open.
pub(crate) fn handle_luna_settings_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut gpui::Context<EditorView>,
) -> bool {
    if !view.luna_ui.settings_open {
        return false;
    }
    let keystroke = &event.keystroke;

    let clipboard_text = read_clipboard_string(cx);

    // Tab / Shift+Tab: cycle through settings fields.
    if keystroke.key == "tab" && !keystroke.modifiers.control && !keystroke.modifiers.alt {
        let next = if keystroke.modifiers.shift {
            view.luna_ui.settings_focus = view.luna_ui.settings_focus.saturating_sub(1).min(2);
            view.luna_ui.settings_focus
        } else {
            view.luna_ui.settings_focus = (view.luna_ui.settings_focus + 1).min(2);
            view.luna_ui.settings_focus
        };
        let _ = next;
        cx.notify();
        return true;
    }

    // Ctrl+C: copy the focused settings field.
    if is_copy_key(keystroke) {
        let text = match view.luna_ui.settings_focus {
            0 => &view.luna_ui.settings_model,
            1 => &view.luna_ui.settings_base_url,
            2 => &view.luna_ui.settings_api_key_env,
            _ => &String::new(),
        };
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            cx.notify();
            return true;
        }
    }

    let field = match view.luna_ui.settings_focus {
        0 => &mut view.luna_ui.settings_model,
        1 => &mut view.luna_ui.settings_base_url,
        2 => &mut view.luna_ui.settings_api_key_env,
        _ => return false,
    };
    let result = apply_field_key(field, event, clipboard_text, false);
    match result {
        FieldKeyResult::Escape => {
            view.luna_ui.settings_open = false;
            cx.notify();
            true
        }
        FieldKeyResult::Changed | FieldKeyResult::Submit | FieldKeyResult::Ignored => {
            cx.notify();
            true
        }
    }
}

/// `true` when the event is Ctrl+C (or Cmd+C on macOS) with no other
/// modifiers, used to copy a focused Luna field to the system clipboard.
pub(crate) fn is_copy_key(keystroke: &gpui::Keystroke) -> bool {
    keystroke.key == "c"
        && (keystroke.modifiers.control || keystroke.modifiers.platform)
        && !keystroke.modifiers.alt
        && !keystroke.modifiers.shift
}
