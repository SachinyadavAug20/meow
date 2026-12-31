//! Source Control sidebar state.
//!
//! Holds the git panel snapshot (branch + staged/unstaged files), the commit
//! message input, and async refresh state. Pure UI state — all git process
//! calls live in `meow_engine::git_panel`.
use crate::focus_stack::UiLayer;
use crate::toast::ToastKind;
use crate::view::EditorView;
use gpui::ScrollHandle;
use gpui::prelude::*;
use meow_engine::git_panel::GitPanelSnapshot;
/// State for the Source Control sidebar (`Ctrl+Shift+G`).
#[allow(dead_code)]
pub(crate) struct GitSidebarState {
    /// Whether the sidebar is open.
    pub(crate) open: bool,
    /// Whether a background git refresh is in flight.
    pub(crate) loading: bool,
    /// Generation counter so stale async refreshes never overwrite newer state.
    pub(crate) refresh_gen: u64,
    pub(crate) snapshot: GitPanelSnapshot,
    /// Commit message being typed.
    pub(crate) commit_input: String,
    /// Whether the commit input currently has focus.
    pub(crate) focused_commit: bool,
    /// Async error from stage/unstage/commit/fetch, shown in the sidebar.
    pub(crate) error: Option<String>,
    /// Scroll handle for the file list.
    pub(crate) scroll: ScrollHandle,
    /// Whether a file diff view is currently open.
    pub(crate) diff_open: bool,
    /// Path whose diff is being shown.
    pub(crate) diff_path: Option<String>,
    /// Whether the open diff is the staged diff (true) or working-tree diff.
    pub(crate) diff_staged: bool,
    /// Cached diff text for the open diff view.
    pub(crate) diff_text: String,
    /// `true` renders the open diff side-by-side (old | new) instead of unified.
    pub(crate) diff_split_mode: bool,
    /// Path pending discard confirmation, if any.
    pub(crate) discard_confirm: Option<String>,
}
impl GitSidebarState {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            loading: false,
            refresh_gen: 0,
            snapshot: GitPanelSnapshot::default(),
            commit_input: String::new(),
            focused_commit: false,
            error: None,
            scroll: ScrollHandle::new(),
            diff_open: false,
            diff_path: None,
            diff_staged: false,
            diff_text: String::new(),
            diff_split_mode: false,
            discard_confirm: None,
        }
    }
}
impl Default for GitSidebarState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorView {
    /// Resolve the workspace root for git commands, falling back to the active    /// buffer's parent directory or current working directory.
    pub(crate) fn git_root_dir(&self) -> Option<std::path::PathBuf> {
        self.session
            .workspace
            .root_dir
            .clone()
            .or_else(|| {
                self.get_buffer()
                    .and_then(|b| b.path.as_ref())
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
            })
            .or_else(|| std::env::current_dir().ok())
    }
    /// Start an async git snapshot fetch on GPUI's background executor and    /// immediately notify the view when the result arrives.
    pub(crate) fn refresh_git_snapshot(&mut self, cx: &mut Context<Self>) {
        let Some(root_owned) = self.git_root_dir() else {
            self.git_sidebar.loading = false;
            self.git_sidebar.snapshot = GitPanelSnapshot::default();
            cx.notify();
            return;
        };
        self.git_sidebar.refresh_gen = self.git_sidebar.refresh_gen.wrapping_add(1);
        let refresh_gen = self.git_sidebar.refresh_gen;
        self.git_sidebar.loading = true;
        self.git_sidebar.error = None;
        cx.notify();
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { meow_engine::git_panel::fetch_git_snapshot(&root_owned) })
                .await;
            if let Some(view) = weak.upgrade() {
                view.update(cx, |view, cx| {
                    if view.git_sidebar.refresh_gen != refresh_gen {
                        return;
                    }
                    view.git_sidebar.loading = false;
                    match result {
                        Ok(snapshot) => {
                            view.git_sidebar.snapshot = snapshot;
                            view.git_sidebar.error = None;
                        }
                        Err(e) => {
                            view.git_sidebar.snapshot = GitPanelSnapshot::default();
                            view.git_sidebar.error = Some(e);
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
    /// Legacy hook retained as a no-op because `refresh_git_snapshot` now uses
    /// an evented `cx.spawn` task instead of polling.
    pub(crate) fn drain_git_snapshot(&mut self, _cx: &mut Context<Self>) {}
    /// Stage a single file and refresh the snapshot.
    pub(crate) fn git_stage_file(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let Some(root) = self.git_root_dir() else {
            return;
        };
        match meow_engine::git_panel::git_stage_file(&root, rel_path) {
            Ok(()) => {
                self.git_sidebar.error = None;
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                let msg = format!("Stage failed: {e}");
                self.git_sidebar.error = Some(msg.clone());
                self.git_sidebar.loading = false;
                self.push_toast(ToastKind::Error, msg, cx);
            }
        }
    }
    /// Unstage a single file and refresh the snapshot.
    pub(crate) fn git_unstage_file(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let Some(root) = self.git_root_dir() else {
            return;
        };
        match meow_engine::git_panel::git_unstage_file(&root, rel_path) {
            Ok(()) => {
                self.git_sidebar.error = None;
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                let msg = format!("Unstage failed: {e}");
                self.git_sidebar.error = Some(msg.clone());
                self.git_sidebar.loading = false;
                self.push_toast(ToastKind::Error, msg, cx);
            }
        }
    }
    #[allow(dead_code)]
    pub(crate) fn close_diff(&mut self, _cx: &mut Context<Self>) {
        self.git_sidebar.diff_open = false;
        self.git_sidebar.diff_path = None;
        self.focus_stack.pop();
        _cx.notify();
    }
    #[allow(dead_code)]
    pub(crate) fn cancel_discard(&mut self, cx: &mut Context<Self>) {
        self.git_sidebar.discard_confirm = None;
        self.focus_stack.pop();
        cx.notify();
    }
    /// Discard (restore) the confirmed path's working-tree changes.
    pub(crate) fn confirm_discard(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.git_sidebar.discard_confirm.take() else {
            return;
        };
        let Some(root) = self.git_root_dir() else {
            return;
        };
        let path = std::path::PathBuf::from(path);
        let rel = path
            .strip_prefix(&root)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.to_string_lossy().to_string());
        match meow_engine::git_panel::git_discard_file(&root, &rel) {
            Ok(()) => {
                self.git_sidebar.error = None;
                self.session.workspace.build_file_tree();
                if let Some(e) = &mut self.session.explorer {
                    e.refresh();
                }
                self.focus_stack.pop();
                self.session
                    .workspace
                    .set_status(format!("Discarded changes in {rel}"));
                cx.notify();
            }
            Err(e) => {
                let msg = format!("Discard failed: {e}");
                self.git_sidebar.error = Some(msg.clone());
                self.push_toast(ToastKind::Error, msg, cx);
            }
        }
    }
    /// Commit staged changes with the current commit input message.
    pub(crate) fn git_commit_local(&mut self, cx: &mut Context<Self>) {
        let message = self.git_sidebar.commit_input.trim().to_string();
        if message.is_empty() {
            self.push_toast(
                ToastKind::Warning,
                "Enter a commit message before committing",
                cx,
            );
            return;
        }
        if self.git_sidebar.snapshot.staged.is_empty() {
            self.push_toast(
                ToastKind::Warning,
                "Stage at least one file before committing",
                cx,
            );
            return;
        }
        let Some(root) = self.git_root_dir() else {
            return;
        };
        match meow_engine::git_panel::git_commit_local(&root, &message) {
            Ok(summary) => {
                let msg = format!("Committed: {summary}");
                self.git_sidebar.commit_input.clear();
                self.git_sidebar.error = None;
                self.git_sidebar.focused_commit = false;
                self.focus_stack.remove(UiLayer::GitCommit);
                self.session.workspace.set_status(msg.clone());
                self.push_toast(ToastKind::Success, msg, cx);
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                let msg = format!("Commit failed: {e}");
                self.git_sidebar.error = Some(msg.clone());
                self.git_sidebar.loading = false;
                self.push_toast(ToastKind::Error, msg, cx);
            }
        }
    }
    /// Open the unified diff view for a file (staged or working-tree).
    /// Handle keyboard input in the commit box while the git sidebar is open.
    pub(crate) fn handle_git_commit_input(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "enter" => {
                if !keystroke.modifiers.shift {
                    self.git_commit_local(cx);
                    return true;
                }
                false
            }
            "escape" => {
                self.pop_top_focus_layer(cx);
                true
            }
            "backspace" => {
                self.git_sidebar.commit_input.pop();
                cx.notify();
                true
            }
            "space" => {
                self.git_sidebar.commit_input.push(' ');
                cx.notify();
                true
            }
            _ if !keystroke.modifiers.control && !keystroke.modifiers.alt => {
                let text = keystroke
                    .key_char
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or_else(|| (key.chars().count() == 1).then_some(key));
                if let Some(t) = text {
                    for c in t.chars().filter(|c| !c.is_control()) {
                        self.git_sidebar.commit_input.push(c);
                    }
                    cx.notify();
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}
