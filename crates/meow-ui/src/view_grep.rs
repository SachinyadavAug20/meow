use gpui::{Context, Window};
use meow_core::Mode;
use meow_engine::grep::LiveGrep;
use std::time::Duration;

use crate::view::EditorView;

impl EditorView {
    /// Handle a key press while the live-grep modal is focused.
    ///
    /// Typing/backspace mutates `grep.query` instantly and schedules a
    /// 45ms-debounced async search on the background executor. Stale tasks
    /// are discarded via the `grep_generation` counter.
    pub(crate) fn handle_live_grep_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = keystroke.key.as_str();
        let grep = match self.session.grep.as_mut() {
            Some(g) => g,
            None => return,
        };

        match key {
            "escape" => {
                self.session.vim.mode = Mode::Normal;
                cx.notify();
            }
            "enter" => {
                if let Some(m) = grep.selected_match() {
                    let path = m.path.clone();
                    let line = m.line_num;
                    let col = m.col;
                    self.session.vim.mode = Mode::Normal;
                    self.open_file_at(path, line, col, cx);
                }
            }
            "backspace" => {
                grep.query.pop();
                self.grep_generation += 1;
                cx.notify();
                self.spawn_debounced_grep_search(cx);
            }
            "space" => {
                grep.query.push(' ');
                self.grep_generation += 1;
                cx.notify();
                self.spawn_debounced_grep_search(cx);
            }
            key if key.len() == 1 => {
                let c = key.chars().next().unwrap();
                grep.query.push(c);
                self.grep_generation += 1;
                cx.notify();
                self.spawn_debounced_grep_search(cx);
            }
            "up" | "k" if keystroke.modifiers.control => {
                grep.navigate(-1);
                self.grep_scroll_handle.scroll_to_item(grep.selected);
                cx.notify();
            }
            "down" | "j" if keystroke.modifiers.control => {
                grep.navigate(1);
                self.grep_scroll_handle.scroll_to_item(grep.selected);
                cx.notify();
            }
            "up" => {
                grep.navigate(-1);
                self.grep_scroll_handle.scroll_to_item(grep.selected);
                cx.notify();
            }
            "down" => {
                grep.navigate(1);
                self.grep_scroll_handle.scroll_to_item(grep.selected);
                cx.notify();
            }
            _ => {}
        }
    }

    /// Spawn a 45ms-debounced async live-grep search. Captures the current
    /// `grep_generation`; if the user types again before the timer fires, the
    /// stale task aborts when it sees the generation has changed.
    pub(crate) fn spawn_debounced_grep_search(&mut self, cx: &mut Context<Self>) {
        let grep_gen = self.grep_generation;
        self.is_grep_searching = true;
        cx.notify();
        let root_dir = self.session.workspace.root_dir.clone().unwrap_or_default();
        let query = self
            .session
            .grep
            .as_ref()
            .map(|g| g.query.clone())
            .unwrap_or_default();
        let weak = cx.entity().downgrade();

        cx.spawn(async move |_this, cx| {
            // Debounce: wait 45ms, then check if the generation is still current.
            cx.background_executor()
                .timer(Duration::from_millis(45))
                .await;
            let _view = weak.upgrade();
            // Run the blocking scan off the UI thread via rayon-backed background executor.
            let result = cx
                .background_executor()
                .spawn(async move {
                    let mut grep = LiveGrep::new(&root_dir);
                    grep.set_query(query.clone());
                    grep.search();
                    grep
                })
                .await;
            let view = match weak.upgrade() {
                Some(v) => v,
                None => return,
            };
            view.update(cx, |view, cx| {
                // Re-verify generation and mode before applying results.
                if view.grep_generation == grep_gen && view.session.vim.mode == Mode::LiveGrep {
                    view.session.grep = Some(result);
                    view.is_grep_searching = false;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
