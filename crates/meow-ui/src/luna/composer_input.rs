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
    luna::input_editing::{FieldKeyResult, apply_field_key, read_clipboard_string},
    luna::input_editing_cursor::{apply_cursor_key, clamp_cursor},
    luna::mention_picker::{handle_mention_input, try_activate_mention},
    view::EditorView,
};
use meow_engine::luna::{
    ChatMessage, ContentPart, Role, WakeCallback, active_skills_section,
    engine_provider::start_turn, load_image_part,
};

pub(crate) use crate::luna::luna_question_input::handle_luna_question_input;

/// Send the current input to the Luna engine and start streaming.
pub(crate) fn send_luna_message(view: &mut EditorView, cx: &mut gpui::Context<EditorView>) {
    let text = std::mem::take(&mut view.luna_ui.chat_input);
    if text.trim().is_empty() {
        return;
    }
    // The input was consumed, so reset the cursor to the start.
    view.luna_ui.composer_cursor = 0;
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
        tool_calls: Vec::new(),
        tool_call_id: None,
        tool_name: None,
    };
    // Zero-polling wake bridge: the runtime invokes `wake` on every event;
    // the spawn task blocks on `wake_rx`, drains `poll_stream`, and notifies.
    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake_rx = Arc::new(std::sync::Mutex::new(wake_rx));
    let wake: WakeCallback = Arc::new(move || {
        let _ = wake_tx.send(());
    });

    // Inject enabled skills into the system prompt (~4KB budget) so they
    // power Luna's responses.
    view.luna.active_skills_section = active_skills_section(&view.luna_ui.skills);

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

/// Detect a copy chord: Ctrl+C or Cmd+C (platform key).
pub(crate) fn is_copy_key(keystroke: &gpui::Keystroke) -> bool {
    let key = keystroke.key.as_str();
    let ctrl =
        keystroke.modifiers.control && !keystroke.modifiers.platform && !keystroke.modifiers.alt;
    let platform =
        keystroke.modifiers.platform && !keystroke.modifiers.control && !keystroke.modifiers.alt;
    (ctrl || platform) && key.eq_ignore_ascii_case("c")
}

/// Route keyboard input to the focused settings field when the settings panel
/// is open. Returns `true` if the key was consumed by a settings field.
pub(crate) fn handle_luna_settings_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut gpui::Context<EditorView>,
) -> bool {
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();

    // Escape: close the settings panel.
    if key == "escape" {
        view.luna_ui.settings_open = false;
        cx.notify();
        return true;
    }

    // Ctrl+C: copy the focused settings field value.
    if is_copy_key(keystroke) {
        let value = match view.luna_ui.settings_focus {
            0 => &view.luna_ui.settings_model,
            1 => &view.luna_ui.settings_base_url,
            2 => &view.luna_ui.settings_api_key_env,
            3 => &view.luna_ui.settings_api_key,
            _ => "",
        };
        if !value.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
            cx.notify();
        }
        return true;
    }

    let clipboard = read_clipboard_string(cx);
    let buf = match view.luna_ui.settings_focus {
        0 => &mut view.luna_ui.settings_model,
        1 => &mut view.luna_ui.settings_base_url,
        2 => &mut view.luna_ui.settings_api_key_env,
        3 => &mut view.luna_ui.settings_api_key,
        _ => return false,
    };
    match apply_field_key(buf, event, clipboard, false) {
        FieldKeyResult::Escape => {
            view.luna_ui.settings_open = false;
        }
        FieldKeyResult::Submit => {}
        FieldKeyResult::Changed | FieldKeyResult::Ignored => {}
    }
    cx.notify();
    true
}

/// Route keyboard input to the Luna composer chat buffer.
///
/// Printable characters are inserted at `composer_cursor` (not just appended);
/// Enter sends the message; Escape clears it; Ctrl+C copies it. When the
/// message is non-empty and the loop is not already streaming, pressing Enter
/// starts a new turn.
///
/// While the `@`-mention picker is active, its keys take priority so the user
/// can navigate and confirm file suggestions before they reach the input.
///
/// The system clipboard is read ONLY on paste (Ctrl+V / Cmd+V) — never on
/// every keystroke.
pub(crate) fn handle_luna_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut gpui::Context<EditorView>,
) {
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();

    // Ctrl+C: copy the current composer input.
    if is_copy_key(keystroke) && !view.luna_ui.chat_input.is_empty() {
        cx.write_to_clipboard(ClipboardItem::new_string(view.luna_ui.chat_input.clone()));
        cx.notify();
        return;
    }

    // While the mention picker is active, its keys take priority.
    if view.luna_ui.mention_query.is_some() && handle_mention_input(view, event, cx) {
        return;
    }

    // Read the system clipboard ONLY on paste (Ctrl+V / Cmd+V), never on
    // every keystroke.
    let clipboard = if is_paste_key(keystroke) {
        read_clipboard_string(cx)
    } else {
        None
    };

    let mut buf = std::mem::take(&mut view.luna_ui.chat_input);
    let mut cursor = view.luna_ui.composer_cursor;
    match apply_cursor_key(&mut buf, &mut cursor, event, clipboard, true) {
        FieldKeyResult::Escape => {
            buf.clear();
            cursor = 0;
        }
        FieldKeyResult::Submit => {}
        FieldKeyResult::Changed | FieldKeyResult::Ignored => {}
    }
    // Clamp the cursor to the (possibly shortened) buffer.
    view.luna_ui.composer_cursor = clamp_cursor(&buf, cursor);
    view.luna_ui.chat_input = buf.clone();

    // Activate the `@`-mention picker when `@` ends the input (at start or
    // after whitespace). Allow `shift` because `@` is Shift+2 on US QWERTY.
    if !keystroke.modifiers.control
        && !keystroke.modifiers.alt
        && view.luna_ui.mention_query.is_none()
        && try_activate_mention(view, cx, true)
    {
        cx.notify();
        return;
    }

    // Enter: send the message (Shift+Enter inserts a newline via
    // apply_cursor_key with multiline=true). While streaming, Enter does
    // nothing so the user cannot double-submit an in-flight turn.
    if key == "enter" && !keystroke.modifiers.shift {
        if !view.luna.streaming && !view.luna_ui.chat_input.trim().is_empty() {
            send_luna_message(view, cx);
        } else {
            cx.notify();
        }
        return;
    }

    cx.notify();
}

/// True only for the paste chord (Ctrl+V / Cmd+V), mirroring
/// [`apply_cursor_key`](crate::luna::input_editing_cursor::apply_cursor_key).
fn is_paste_key(keystroke: &gpui::Keystroke) -> bool {
    let key = keystroke.key.as_str();
    let ctrl =
        keystroke.modifiers.control && !keystroke.modifiers.platform && !keystroke.modifiers.alt;
    let platform =
        keystroke.modifiers.platform && !keystroke.modifiers.control && !keystroke.modifiers.alt;
    let is_v = key.eq_ignore_ascii_case("v")
        || keystroke
            .key_char
            .as_deref()
            .is_some_and(|c| c.eq_ignore_ascii_case("v"));
    (ctrl || platform) && !keystroke.modifiers.alt && is_v
}
