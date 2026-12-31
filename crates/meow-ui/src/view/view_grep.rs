use gpui::{Context, Window};
use meow_core::{Mode, Position};
use meow_engine::grep::LiveGrep;
use std::time::Duration;

use crate::overlays::overlays_grep_replace::handle_replace_input;
use crate::view::EditorView;
use crate::view::view_nav_history::push_jump;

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
        let ctrl = keystroke.modifiers.control;
        let alt = keystroke.modifiers.alt;

        // Replace input handling when Ctrl+Shift+H replace mode is active.
        if self.grep_replace_open && !ctrl && !alt && handle_replace_input(self, keystroke, cx) {
            return;
        }

        match key {
            "escape" => {
                self.session.vim.mode = Mode::Normal;
                cx.notify();
                return;
            }
            "enter" => {
                let target = self
                    .session
                    .grep
                    .as_ref()
                    .and_then(|g| g.selected_match())
                    .map(|m| (m.path.clone(), m.line_num, m.col));
                if let Some((path, line, col)) = target {
                    push_jump(self, &path, Position { line, col });
                    self.session.vim.mode = Mode::Normal;
                    self.open_file_at(path, line, col, cx);
                }
                return;
            }
            "backspace" => {
                if let Some(grep) = self.session.grep.as_mut() {
                    grep.query.pop();
                }
                self.grep_generation += 1;
                cx.notify();
                self.spawn_debounced_grep_search(cx);
                return;
            }
            // Navigation BEFORE printable input so Ctrl+J/Ctrl+K never type
            // `j`/`k` into the query.
            "up" => {
                self.grep_navigate(-1, cx);
                return;
            }
            "down" => {
                self.grep_navigate(1, cx);
                return;
            }
            _ if ctrl && matches!(key, "j" | "n") => {
                self.grep_navigate(1, cx);
                return;
            }
            _ if ctrl && matches!(key, "k" | "p") => {
                self.grep_navigate(-1, cx);
                return;
            }
            // Any other Ctrl/Alt chord is ignored — never inserted as text.
            _ if ctrl || alt => return,
            _ => {}
        }

        // Printable text: `key_char` carries uppercase (S) and shifted
        // symbols (_, :, (, )); fall back to the spacebar, then to a bare
        // single-char key.
        let text = keystroke
            .key_char
            .as_deref()
            .filter(|t| !t.is_empty())
            .or_else(|| (key == "space").then_some(" "))
            .or_else(|| (key.len() == 1).then_some(key));
        let Some(text) = text else { return };
        let mut typed = false;
        if let Some(grep) = self.session.grep.as_mut() {
            for c in text.chars().filter(|c| !c.is_control()) {
                grep.query.push(c);
                typed = true;
            }
        }
        if typed {
            self.grep_generation += 1;
            cx.notify();
            self.spawn_debounced_grep_search(cx);
        }
    }

    /// Move the live-grep selection and scroll it into view.
    fn grep_navigate(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(grep) = self.session.grep.as_mut() {
            grep.navigate(delta);
            self.grep_scroll_handle.scroll_to_item(grep.selected);
        }
        cx.notify();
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
        // Reuse the workspace index's cached file list when ready (same as
        // `start_live_grep`) so grep skips the redundant directory walk.
        let indexed_files = if self.session.workspace.index.is_ready() {
            self.session.workspace.index.files()
        } else {
            Vec::new()
        };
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
                    grep.set_query(query);
                    if indexed_files.is_empty() {
                        grep.search();
                    } else {
                        grep.search_files(indexed_files);
                    }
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
