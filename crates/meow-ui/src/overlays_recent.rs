//! Recent Workspaces switcher (`Ctrl+Shift+R`).
//!
//! Bottom-anchored Command Sheet listing recently-opened workspaces from
//! `~/.config/meow/recent.json`. Fuzzy-filters by project name or path,
//! renders `name` (fg_primary) + home-shortened `~/...` path (fg_muted), and
//! switches the workspace root on Enter / click. Sharp `0px` grid throughout.

use crate::{
    modal_row::modal_row,
    modal_shell::{modal_list, query_text_div, result_count_badge, search_header},
    picker_shell::{modal_sheet, render_picker_footer, sheet_card},
    theme::Theme,
    tokens::{PICKER_LIST_H, SPACE_MD, TEXT_CHROME},
    view::EditorView,
};
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::recent_workspaces::{RecentWorkspace, load_recent, record_recent};
use meow_engine::workspace::Workspace;
use std::path::Path;

/// Persistent state for the Recent Workspaces sheet, held on `EditorView`.
#[derive(Default)]
pub(crate) struct RecentPickerState {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) workspaces: Vec<RecentWorkspace>,
    pub(crate) selected: usize,
    pub(crate) scroll: ScrollHandle,
}

impl EditorView {
    /// Open the Recent Workspaces sheet, loading the stored recents.
    pub(crate) fn open_recent_picker(&mut self, cx: &mut Context<Self>) {
        self.recent_picker.open = true;
        self.recent_picker.query.clear();
        self.recent_picker.selected = 0;
        self.recent_picker.workspaces = load_recent();
        cx.notify();
    }

    /// Render the bottom-anchored Recent Workspaces Command Sheet.
    pub(crate) fn render_recent_picker(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let q = self.recent_picker.query.to_lowercase();
        let matches: Vec<usize> = self
            .recent_picker
            .workspaces
            .iter()
            .enumerate()
            .filter(|(_, w)| {
                q.is_empty()
                    || w.name.to_lowercase().contains(&q)
                    || w.path.to_string_lossy().to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        let sel = self
            .recent_picker
            .selected
            .min(matches.len().saturating_sub(1));

        let rows: Vec<Stateful<Div>> = matches
            .iter()
            .enumerate()
            .take(14)
            .map(|(i, &wi)| {
                let w = &self.recent_picker.workspaces[wi];
                let is_sel = i == sel;
                let name_color = if is_sel {
                    theme.accent_fg()
                } else {
                    theme.fg_primary
                };
                let path_short = shorten_home(&w.path);
                let path = w.path.clone();
                modal_row(theme, is_sel)
                    .id(("recent-row", i))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(name_color))
                            .child(w.name.clone()),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(SPACE_MD))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child(path_short),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            mut_cx.stop_propagation();
                            this.switch_to_recent_workspace(&path, mut_cx);
                        }),
                    )
            })
            .collect();

        let card = sheet_card(theme, false)
            .child(search_header(
                theme,
                crate::modal_shell::leading_icon(crate::icons::code_icon(14.0, theme.accent)),
                query_text_div(theme, &self.recent_picker.query, "Workspace name or path…"),
                Some(result_count_badge(
                    sel + 1,
                    &format!("/ {} workspaces", matches.len()),
                    theme.fg_muted,
                )),
            ))
            .child(
                modal_list(rows)
                    .id("recent-list")
                    .overflow_y_scroll()
                    .track_scroll(&self.recent_picker.scroll)
                    .pb(px(4.0))
                    .h(px(PICKER_LIST_H)),
            )
            .child(render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "switch"), ("Esc", "close")],
            ));

        modal_sheet(cx, card, theme, |this, cx| {
            this.recent_picker.open = false;
            cx.notify();
        })
    }

    /// Switch to the selected recent workspace: persist the outgoing session,
    /// replace the workspace root, rebuild the file tree / git state, restore
    /// the target workspace's saved session, record the switch, and notify.
    pub(crate) fn switch_to_recent_workspace(&mut self, path: &Path, cx: &mut Context<Self>) {
        // Persist the outgoing workspace's session first.
        self.persist_workspace_session();
        let root = path.to_path_buf();
        // Rebuild the workspace from scratch for the new root.
        let mut ws = Workspace::new();
        ws.root_dir = Some(root.clone());
        ws.build_file_tree();
        ws.home_screen = true;
        // Clear stale buffers / git state / scroll from the old workspace.
        self.session.workspace = ws;
        self.git_status = meow_engine::git_status::GitStatus::default();
        self.session.workspace.buffer_scroll.clear();
        self.git_blame_info = None;
        self.git_hunk_popover_open = false;
        self.git_hunk_lines.clear();
        // Restore the target workspace's saved session (tabs, cursor, scroll).
        self.restore_workspace_session_if_empty(cx);
        // Record this workspace as most recent.
        let _ = record_recent(&root);
        // Restart the workspace watcher so it tracks the new workspace's
        // filesystem/git changes instead of the old one.
        self.restart_workspace_watcher(&root);
        // Refresh the cached project-rules source so the composer badge
        // reflects the new workspace.
        self.luna_ui.rules_source =
            meow_engine::luna::load_project_rules(&root).map(|r| r.source_rel);
        self.session
            .workspace
            .set_status(format!("Switched workspace to {}", root.display()));
        self.recent_picker.open = false;
        cx.notify();
    }

    /// Handle keyboard input while the Recent Workspaces sheet is open.
    ///
    /// `↑`/`↓` navigate, `Enter` switches to the selected workspace, `Esc`
    /// closes. Printable chars type into the filter query. Returns `true` when
    /// the key was consumed.
    #[allow(dead_code)]
    pub(crate) fn handle_recent_picker_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                self.recent_picker.open = false;
                cx.notify();
                true
            }
            "enter" => {
                let q = self.recent_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .recent_picker
                    .workspaces
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| {
                        q.is_empty()
                            || w.name.to_lowercase().contains(&q)
                            || w.path.to_string_lossy().to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let Some(&wi) = matches.get(self.recent_picker.selected) {
                    let path = self.recent_picker.workspaces[wi].path.clone();
                    self.switch_to_recent_workspace(&path, cx);
                }
                true
            }
            "up" | "down" => {
                let q = self.recent_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .recent_picker
                    .workspaces
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| {
                        q.is_empty()
                            || w.name.to_lowercase().contains(&q)
                            || w.path.to_string_lossy().to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                let n = matches.len();
                if n == 0 {
                    return true;
                }
                let last = n.saturating_sub(1);
                match key {
                    "down" => {
                        self.recent_picker.selected = (self.recent_picker.selected + 1).min(last)
                    }
                    "up" => {
                        self.recent_picker.selected = self.recent_picker.selected.saturating_sub(1)
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                if key == "backspace" {
                    self.recent_picker.query.pop();
                    self.recent_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if key.chars().count() == 1 && !key.starts_with(char::is_control) {
                    self.recent_picker.query.push_str(key);
                    self.recent_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                false
            }
        }
    }
}

/// Shorten `$HOME` to `~` in `path`'s display.
fn shorten_home(path: &Path) -> String {
    let Ok(home) = std::env::var("HOME") else {
        return path.to_string_lossy().to_string();
    };
    let display = path.to_string_lossy();
    if display == home {
        return "~".to_string();
    }
    if let Some(rel) = display.strip_prefix(format!("{home}/").as_str()) {
        return format!("~/{rel}");
    }
    display.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorten_home_collapses_to_tilde() {
        let home = std::env::var("HOME").unwrap_or_default();
        let p = std::path::PathBuf::from(format!("{home}/src/meow"));
        assert_eq!(shorten_home(&p), "~/src/meow");
    }
}
