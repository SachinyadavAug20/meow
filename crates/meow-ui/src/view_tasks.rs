use crate::view::EditorView;
use gpui::{Context, Keystroke};
use meow_core::Mode;
use meow_engine::config::resolve_tasks;

impl EditorView {
    /// Load tasks from `.meow/tasks.toml` files and register them in the
    /// Command Palette under the `TASK` category.
    pub(crate) fn load_tasks(&mut self, cx: &mut Context<Self>) {
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        let task_config = resolve_tasks(&root);
        self.tasks = task_config.tasks.clone();
        self.palette.register_tasks(&self.tasks);
        cx.notify();
    }

    /// Execute a task by name asynchronously on the background executor.
    ///
    /// Spawns the task's command via `std::process::Command`, captures
    /// stdout/stderr, and writes the result into a read-only `[Task: <name>]`
    /// buffer.
    pub(crate) fn execute_task(&mut self, name: &str, cx: &mut Context<Self>) {
        let task = match self.tasks.iter().find(|t| t.name == name) {
            Some(t) => t.clone(),
            None => {
                self.session
                    .workspace
                    .set_status(format!("Task not found: {name}"));
                cx.notify();
                return;
            }
        };

        // Create or reuse the task output buffer.
        let buffer_title = format!("[Task: {name}]");
        let buf_idx = self
            .session
            .workspace
            .buffers
            .iter()
            .position(|b| b.title() == buffer_title.as_str());

        if let Some(idx) = buf_idx {
            self.session.workspace.active_buffer = idx;
        } else {
            let mut buf = meow_core::Buffer::empty();
            buf.display_title = Some(buffer_title.clone());
            buf.dirty = false;
            self.session.workspace.buffers.push(buf);
            self.session.workspace.active_buffer = self.session.workspace.buffers.len() - 1;
        }
        self.session.vim.mode = Mode::Normal;
        cx.notify();

        // Spawn the command on the background executor so long-running tasks
        // (e.g. `cargo build`, `cargo test`) never block the 120 FPS UI thread.
        // The blocking `std::process::Command::output()` runs on the background
        // executor; only the UI update (buffer write + status) runs on the UI
        // thread inside `view.update`.
        let task_name = name.to_string();
        let mut parts = task.command.split_whitespace();
        let program = match parts.next() {
            Some(p) => p.to_string(),
            None => {
                self.session
                    .workspace
                    .set_status("Task command is empty".to_string());
                cx.notify();
                return;
            }
        };
        let args: Vec<String> = parts.map(|s| s.to_string()).collect();

        cx.spawn(async move |this, cx| {
            let program = program.clone();
            let args = args.clone();
            let output = cx
                .background_executor()
                .spawn(async move { std::process::Command::new(&program).args(&args).output() })
                .await;

            match output {
                Ok(out) => {
                    let mut result = String::new();
                    result.push_str(&String::from_utf8_lossy(&out.stdout));
                    if !out.stderr.is_empty() {
                        result.push_str("\n--- STDERR ---\n");
                        result.push_str(&String::from_utf8_lossy(&out.stderr));
                    }
                    result.push_str(&format!(
                        "\n--- Exit status: {} ---",
                        out.status.code().unwrap_or(-1)
                    ));

                    if let Some(view) = this.upgrade() {
                        view.update(cx, |view, cx| {
                            if let Some(buf) = view.session.workspace.active_buffer_mut() {
                                buf.insert_str(meow_core::Position::origin(), &result);
                                buf.dirty = false;
                            }
                            view.session
                                .workspace
                                .set_status(format!("Task '{task_name}' finished"));
                            cx.notify();
                        })
                        .ok();
                    }
                }
                Err(e) => {
                    if let Some(view) = this.upgrade() {
                        view.update(cx, |view, cx| {
                            view.session
                                .workspace
                                .set_status(format!("Task '{task_name}' failed: {e}"));
                            cx.notify();
                        })
                        .ok();
                    }
                }
            }
        })
        .detach();
    }

    /// Returns true if the key is a paste (`p`/`P`) in Normal or Visual mode,
    /// which should check the OS clipboard for external content.
    pub(crate) fn should_read_clipboard_on_paste(&self, keystroke: &Keystroke) -> bool {
        let key = keystroke.key.as_str();
        matches!(key, "p" | "P")
            && matches!(
                self.session.vim.mode,
                Mode::Normal | Mode::Visual | Mode::VisualLine
            )
    }

    /// Execute a custom keymap command string.
    ///
    /// Supports: `w` (save), `theme` (picker), `config` (global config),
    /// `find_files`, `live_grep`, `toggle_explorer`, `command_palette`,
    /// `quit`, `help.tutor`, `buffer.new-file`, `buffer.close-tab`.
    pub(crate) fn execute_custom_command(&mut self, command: &str, cx: &mut Context<Self>) {
        match command {
            "w" => {
                self.close_buffer(cx);
            }
            "theme" => {
                self.theme_picker_open(cx);
            }
            "config" => {
                self.open_config_file(meow_engine::config::global_config_path(), cx);
            }
            "find_files" => {
                self.open_file_picker(cx);
            }
            "live_grep" => {
                self.open_live_grep(cx);
            }
            "toggle_explorer" => {
                self.toggle_sidebar(cx);
            }
            "command_palette" => {
                self.palette_open(cx);
            }
            "quit" => {
                cx.quit();
            }
            "help.tutor" => {
                self.open_tutor_buffer(cx);
            }
            "buffer.new-file" => {
                self.new_scratch(cx);
            }
            "buffer.close-tab" => {
                self.close_buffer(cx);
            }
            _ => {
                self.session
                    .workspace
                    .set_status(format!("Unknown command: {command}"));
            }
        }
    }
}
