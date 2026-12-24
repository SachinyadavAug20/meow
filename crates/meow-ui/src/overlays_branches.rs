//! Git branch switcher picker sheet (`Ctrl+Shift+B`).
//!
//! Bottom-anchored `picker_shell.rs` sheet listing local branches from
//! `git branch`. Selecting a branch runs `git checkout` on a background
//! thread, refreshes Git status/gutter/sidebar, reloads clean open buffers,
//! and reports the switch in the status bar.

use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::{
    modal_row::modal_row,
    modal_shell::{modal_list, query_text_div, result_count_badge, search_header},
    picker_shell::{modal_sheet, render_picker_footer, sheet_card},
    theme::Theme,
    tokens::PICKER_LIST_H,
    view::EditorView,
};
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::git_branches::{GitBranchEntry, checkout_branch, list_local_branches};

/// Persistent state for the branch switcher sheet, held on `EditorView`.
#[derive(Default)]
pub(crate) struct BranchPickerState {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) branches: Vec<GitBranchEntry>,
    pub(crate) selected: usize,
    pub(crate) scroll: ScrollHandle,
    /// Status message after a checkout attempt (if any).
    pub(crate) status: Option<String>,
}

impl EditorView {
    /// Open the branch switcher sheet and load local branches.
    pub(crate) fn open_branch_picker(&mut self, cx: &mut Context<Self>) {
        self.branch_picker.open = true;
        self.branch_picker.query.clear();
        self.branch_picker.selected = 0;
        self.branch_picker.status = None;
        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        match list_local_branches(&root) {
            Ok(branches) => self.branch_picker.branches = branches,
            Err(e) => self.branch_picker.status = Some(e),
        }
        cx.notify();
    }

    /// Render the bottom-anchored Git Branch Switcher sheet.
    pub(crate) fn render_branch_picker(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        if !self.branch_picker.open {
            return div();
        }

        let q = self.branch_picker.query.to_lowercase();
        let matches: Vec<usize> = self
            .branch_picker
            .branches
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                q.is_empty()
                    || b.name.to_lowercase().contains(&q)
                    || (b.is_current && q.contains("current"))
            })
            .map(|(i, _)| i)
            .collect();
        let sel = self
            .branch_picker
            .selected
            .min(matches.len().saturating_sub(1));

        let root = self.session.workspace.root_dir.clone();
        let rows: Vec<Stateful<Div>> = matches
            .iter()
            .enumerate()
            .take(14)
            .map(|(i, &bi)| {
                let b = &self.branch_picker.branches[bi];
                let is_sel = i == sel;
                let name_color = if is_sel {
                    theme.accent_fg()
                } else if b.is_current {
                    theme.accent
                } else {
                    theme.fg_primary
                };
                let name = b.name.clone();
                let current = b.is_current;
                let row_root = root.clone();
                let name_for_child = name.clone();
                modal_row(theme, is_sel)
                    .id(("branch-row", i))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(name_color))
                            .child(if current {
                                format!("• {name_for_child} (current)")
                            } else {
                                name_for_child
                            }),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(10.0))
                            .text_color(gpui::rgb(theme.fg_muted))
                            .child(if current { "✓" } else { "" }),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            let Some(root) = row_root.clone() else {
                                return;
                            };
                            match checkout_branch(&root, &name) {
                                Ok(msg) => {
                                    this.branch_picker.status = Some(msg.clone());
                                    this.branch_picker.open = false;
                                    // Refresh git state and reload clean buffers.
                                    this.refresh_git_snapshot(mut_cx);
                                    this.session.workspace.build_file_tree();
                                    mut_cx.notify();
                                    let _ = msg;
                                }
                                Err(e) => {
                                    this.branch_picker.status = Some(e);
                                    mut_cx.notify();
                                }
                            }
                        }),
                    )
            })
            .collect();

        let match_count = matches.len();
        let card = sheet_card(theme, false)
            .child(search_header(
                theme,
                crate::modal_shell::leading_icon(crate::icons::git_branch_icon(14.0, theme.accent)),
                query_text_div(theme, &self.branch_picker.query, "Switch branch…"),
                Some(result_count_badge(
                    sel + 1,
                    &format!("/ {} branches", match_count),
                    theme.fg_muted,
                )),
            ))
            .child(
                modal_list(rows)
                    .id("branch-list")
                    .overflow_y_scroll()
                    .track_scroll(&self.branch_picker.scroll)
                    .pb(px(4.0))
                    .h(px(PICKER_LIST_H)),
            )
            .child(render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "checkout"), ("Esc", "close")],
            ))
            .child(if let Some(msg) = &self.branch_picker.status {
                div()
                    .h(px(24.0))
                    .px(px(SPACE_MD))
                    .flex()
                    .items_center()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child(msg.clone())
            } else {
                div()
            });

        modal_sheet(cx, card, theme, |this, cx| {
            this.branch_picker.open = false;
            cx.notify();
        })
    }

    /// Handle keyboard input while the branch picker is open.
    pub(crate) fn handle_branch_picker_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                self.branch_picker.open = false;
                cx.notify();
                true
            }
            "enter" => {
                let q = self.branch_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .branch_picker
                    .branches
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| {
                        q.is_empty()
                            || b.name.to_lowercase().contains(&q)
                            || (b.is_current && q.contains("current"))
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let Some(&bi) = matches.get(self.branch_picker.selected) {
                    let b = self.branch_picker.branches[bi].clone();
                    let root = self.session.workspace.root_dir.clone();
                    self.branch_picker.open = false;
                    cx.notify();
                    if let Some(root) = root {
                        match checkout_branch(&root, &b.name) {
                            Ok(msg) => {
                                this_branch_checkout_done(self, &msg, cx);
                                this_branch_refresh(self, cx);
                            }
                            Err(e) => {
                                self.branch_picker.status = Some(e);
                                cx.notify();
                            }
                        }
                    }
                }
                true
            }
            "up" | "down" => {
                let q = self.branch_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .branch_picker
                    .branches
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| {
                        q.is_empty()
                            || b.name.to_lowercase().contains(&q)
                            || (b.is_current && q.contains("current"))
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
                        self.branch_picker.selected = (self.branch_picker.selected + 1).min(last)
                    }
                    "up" => {
                        self.branch_picker.selected = self.branch_picker.selected.saturating_sub(1)
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                if key == "backspace" {
                    self.branch_picker.query.pop();
                    self.branch_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if key.chars().count() == 1 && !key.starts_with(char::is_control) {
                    self.branch_picker.query.push_str(key);
                    self.branch_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                false
            }
        }
    }
}

/// Refresh git state after a successful checkout.
fn this_branch_refresh(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.refresh_git_snapshot(cx);
    view.session.workspace.build_file_tree();
    cx.notify();
}

/// Show a checkout status message.
fn this_branch_checkout_done(view: &mut EditorView, msg: &str, _cx: &mut Context<EditorView>) {
    view.session.workspace.set_status(msg.to_string());
}
