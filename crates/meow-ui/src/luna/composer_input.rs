//! Luna composer input handling: Send/Stop, wake-driven streaming, and
//! settings-panel keyboard input.

use gpui::KeyDownEvent;
use std::sync::Arc;
use std::sync::mpsc;

use crate::view::EditorView;
use meow_engine::luna::WakeCallback;

/// Send the current input to the Luna engine and start streaming.
pub(crate) fn send_luna_message(view: &mut EditorView, cx: &mut gpui::Context<EditorView>) {
    let text = std::mem::take(&mut view.luna_ui.chat_input);
    if text.trim().is_empty() {
        return;
    }
    let prefixed = if view.luna_ui.context.is_empty() {
        text
    } else {
        let ctx: String = view
            .luna_ui
            .context
            .iter()
            .map(|p| format!("[context: {}]", p.label()))
            .collect::<Vec<_>>()
            .join(" ");
        format!("{ctx}\n{text}")
    };

    // Zero-polling wake bridge: the runtime invokes `wake` on every event;
    // the spawn task blocks on `wake_rx`, drains `poll_stream`, and notifies.
    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake_rx = Arc::new(std::sync::Mutex::new(wake_rx));
    let wake: WakeCallback = Arc::new(move || {
        let _ = wake_tx.send(());
    });
    view.luna.start_stream(&prefixed, wake);

    let weak = cx.entity().downgrade();
    let wake_rx_for_task = wake_rx.clone();
    cx.spawn(async move |_this, cx| {
        loop {
            let wake_rx_for_task = wake_rx_for_task.clone();
            let _ = cx
                .background_executor()
                .spawn(async move {
                    let guard = wake_rx_for_task.lock().unwrap_or_else(|e| e.into_inner());
                    let _ = guard.recv();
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
    let key = keystroke.key.as_str();
    let shift = keystroke.modifiers.shift;
    match key {
        "enter" if !shift => {
            if !view.luna_ui.chat_input.trim().is_empty() {
                send_luna_message(view, cx);
            }
        }
        "backspace" => {
            view.luna_ui.chat_input.pop();
            cx.notify();
        }
        "escape" => {
            view.luna_ui.luna_open = false;
            cx.notify();
        }
        _ => {}
    }
    // Printable character (from key_char on Wayland/Linux).
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !key.starts_with('<')
    {
        view.luna_ui.chat_input.push_str(ch);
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
    let key = keystroke.key.as_str();
    match key {
        "escape" => {
            view.luna_ui.settings_open = false;
            cx.notify();
            return true;
        }
        "tab" => {
            view.luna_ui.settings_focus = (view.luna_ui.settings_focus + 1) % 4;
            cx.notify();
            return true;
        }
        "backspace" => {
            match view.luna_ui.settings_focus {
                0 => {
                    view.luna_ui.settings_model.pop();
                }
                1 => {
                    view.luna_ui.settings_base_url.pop();
                }
                2 => {
                    view.luna_ui.settings_api_key_env.pop();
                }
                _ => {}
            };
            cx.notify();
            return true;
        }
        _ => {}
    }
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !key.starts_with('<')
    {
        match view.luna_ui.settings_focus {
            0 => view.luna_ui.settings_model.push_str(ch),
            1 => view.luna_ui.settings_base_url.push_str(ch),
            2 => view.luna_ui.settings_api_key_env.push_str(ch),
            _ => {}
        }
        cx.notify();
        return true;
    }
    false
}

/// Route keyboard input to a custom clarifying-answer text field while it is
/// focused. Returns `true` if the key was consumed.
pub(crate) fn handle_luna_question_input(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut gpui::Context<EditorView>,
) -> bool {
    let Some(qid) = view.luna_ui.custom_qid.clone() else {
        return false;
    };
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();
    match key {
        "escape" => {
            view.luna_ui.custom_qid = None;
            cx.notify();
            return true;
        }
        "enter" => {
            view.luna_ui.custom_qid = None;
            cx.notify();
            return true;
        }
        "backspace" => {
            if let Some(answer) = view.luna_ui.answers.get_mut(&qid)
                && !answer.is_empty()
            {
                answer.pop();
            }
            cx.notify();
            return true;
        }
        _ => {}
    }
    if let Some(ch) = keystroke.key_char.as_deref()
        && !ch.is_empty()
        && ch != "\n"
        && ch != "\r"
        && !key.starts_with('<')
    {
        view.luna_ui.answers.entry(qid).or_default().push_str(ch);
        cx.notify();
        return true;
    }
    false
}
