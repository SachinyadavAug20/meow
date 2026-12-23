//! Background TODO scan for the bottom-drawer TODOs tab.
//!
//! Kicks off a workspace TODO scan on a plain `std::thread`, draining results
//! into `runner.todos` via a non-blocking 25ms GPUI timer so the UI never
//! blocks.

use crate::view::EditorView;
use gpui::Context;

impl EditorView {
    /// Kick off a background TODO scan of the workspace root on a plain
    /// `std::thread`, draining results into `runner.todos` via a non-blocking
    /// 25ms timer so the UI never blocks.
    pub(crate) fn start_todo_scan(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        self.runner.todos_loading = true;
        self.runner.todos.clear();
        let (tx, rx) = std::sync::mpsc::channel::<Vec<meow_engine::todo_scanner::TodoItem>>();
        let root_clone = root.clone();
        std::thread::spawn(move || {
            let items = meow_engine::todo_scanner::scan_workspace_todos(&root_clone, 500);
            let _ = tx.send(items);
        });
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(25))
                    .await;
                let view = match weak.upgrade() {
                    Some(v) => v,
                    None => return,
                };
                let done = view
                    .update(cx, |view, _cx| {
                        if let Some(rx) = view.runner.todos_rx.take() {
                            match rx.try_recv() {
                                Ok(items) => {
                                    view.runner.todos = items;
                                    view.runner.todos_loading = false;
                                    true
                                }
                                Err(std::sync::mpsc::TryRecvError::Empty) => {
                                    view.runner.todos_rx = Some(rx);
                                    false
                                }
                                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                    view.runner.todos_loading = false;
                                    true
                                }
                            }
                        } else {
                            false
                        }
                    })
                    .ok();
                if done == Some(true) {
                    return;
                }
            }
        })
        .detach();
        self.runner.todos_rx = Some(rx);
    }
}
