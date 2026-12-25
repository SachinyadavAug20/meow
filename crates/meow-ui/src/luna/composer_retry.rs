//! Luna composer "Retry last turn" action.
//!
//! Re-runs the last user turn via [`crate::luna::engine_provider::retry_last_turn`]
//! and drives the stream with the same zero-polling wake bridge used by
//! [`crate::luna::composer_input::send_luna_message`].

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use crate::luna::composer_context::drain_and_reload_modified_files;
use crate::view::EditorView;
use gpui::Context;
use meow_engine::luna::{WakeCallback, engine_provider};

/// Retry the last user turn: re-invoke the live loop (Controlled) or
/// single-turn runtime (DirectChat) on the last user message, then drain the
/// stream until it completes.
pub(crate) fn retry_last_turn(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake_rx = Arc::new(std::sync::Mutex::new(wake_rx));
    let wake: WakeCallback = Arc::new(move || {
        let _ = wake_tx.send(());
    });
    engine_provider::retry_last_turn(&mut view.luna, wake);
    cx.notify();

    let weak = cx.entity().downgrade();
    let wake_rx_for_task = wake_rx.clone();
    cx.spawn(async move |_this, mut_cx| {
        loop {
            mut_cx
                .background_executor()
                .timer(Duration::from_millis(25))
                .await;
            let wake_rx_for_task = wake_rx_for_task.clone();
            let _ = mut_cx
                .background_executor()
                .spawn(async move {
                    let guard = wake_rx_for_task.lock().unwrap_or_else(|e| e.into_inner());
                    while guard.try_recv().is_ok() {}
                })
                .await;
            let view = match weak.upgrade() {
                Some(v) => v,
                None => return,
            };
            let mut changed = false;
            let mut should_stop = false;
            view.update(mut_cx, |view, cx| {
                changed = view.luna.poll_stream();
                should_stop = !view.luna.streaming;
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
