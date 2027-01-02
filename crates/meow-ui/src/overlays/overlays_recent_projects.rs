//! Recent Projects switcher (`Ctrl+R` / `File: Open Recent Project`).
//!
//! Bottom-anchored Command Sheet listing recently-opened workspaces from the
//! pure `meow_engine::recent_projects::RecentProjects` store
//! (`$XDG_STATE_HOME/meow/recent_projects.json`). Fuzzy-filters by project
//! name or path, renders `name` (fg_primary) + home-shortened `~/...` path
//! (fg_muted), and switches the workspace root on Enter / click. Sharp `0px`
//! grid throughout.

use crate::{
    focus_stack::{ModalKind, UiLayer},
    modal_row::modal_row,
    modal_shell::{modal_list, picker_count_badge, query_text_div, search_header},
    picker_shell::{modal_sheet, render_picker_footer, sheet_card},
    theme::Theme,
    tokens::{PICKER_LIST_H, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_core::list_nav::move_selection_wrap;
use meow_engine::recent_projects::RecentProject;
use std::path::Path;

/// Persistent state for the Recent Projects sheet, held on `EditorView`.
#[derive(Default)]
pub(crate) struct RecentProjectsPickerState {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) projects: Vec<RecentProject>,
    pub(crate) selected: usize,
    pub(crate) scroll: ScrollHandle,
}

impl EditorView {
    /// Open the Recent Projects sheet, loading the stored recents.
    pub(crate) fn open_recent_projects_picker(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.recent_projects_picker.open = true;
        self.recent_projects_picker.query.clear();
        self.recent_projects_picker.selected = 0;
        self.recent_projects_picker.projects = meow_engine::recent_projects::RecentProjects::load()
            .projects()
            .to_vec();
        self.focus_stack
            .push(UiLayer::Modal(ModalKind::RecentWorkspaces));
        cx.notify();
    }

    /// Render the bottom-anchored Recent Projects Command Sheet.
    pub(crate) fn render_recent_projects_picker(
        &mut self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        if !self.recent_projects_picker.open {
            return div();
        }
        let q = self.recent_projects_picker.query.to_lowercase();
        let matches: Vec<usize> = self
            .recent_projects_picker
            .projects
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                q.is_empty()
                    || p.name.to_lowercase().contains(&q)
                    || p.path.to_string_lossy().to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        let sel = self
            .recent_projects_picker
            .selected
            .min(matches.len().saturating_sub(1));

        let rows: Vec<Stateful<Div>> = matches
            .iter()
            .enumerate()
            .take(14)
            .map(|(i, &pi)| {
                let p = &self.recent_projects_picker.projects[pi];
                let is_sel = i == sel;
                let name_color = if is_sel {
                    theme.accent_fg()
                } else {
                    theme.fg_primary
                };
                let path = p.path.clone();
                let name = p.name.clone();
                modal_row(theme, is_sel)
                    .id(("recent-project-row", i))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(name_color))
                            .child(name),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(TEXT_MICRO))
                            .text_color(if is_sel {
                                theme.accent_fg_muted()
                            } else {
                                gpui::rgb(theme.fg_muted)
                            })
                            .child(shorten_home(&p.path)),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            mut_cx.stop_propagation();
                            this.switch_to_project(&path, mut_cx);
                        }),
                    )
            })
            .collect();

        let viewport_w = self.viewport_w;
        let viewport_h = self.viewport_h;
        let card = sheet_card(theme, false, viewport_w, viewport_h)
            .child(search_header(
                theme,
                crate::modal_shell::leading_icon(crate::icons::code_icon(14.0, theme.accent)),
                query_text_div(
                    theme,
                    &self.recent_projects_picker.query,
                    "Project name or path…",
                ),
                Some(picker_count_badge(
                    sel,
                    matches.len(),
                    "projects",
                    theme.fg_muted,
                )),
            ))
            .child(
                modal_list(rows)
                    .id("recent-projects-list")
                    .overflow_y_scroll()
                    .track_scroll(&self.recent_projects_picker.scroll)
                    .pb(px(4.0))
                    .h(px(PICKER_LIST_H)),
            )
            .child(render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "open"), ("Esc", "close")],
            ));

        modal_sheet(cx, card, theme, |this, cx| {
            this.recent_projects_picker.open = false;
            cx.notify();
        })
    }

    /// Handle keyboard input while the Recent Projects sheet is open.
    #[allow(dead_code)]
    pub(crate) fn handle_recent_projects_picker_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                self.recent_projects_picker.open = false;
                cx.notify();
                true
            }
            "enter" => {
                let q = self.recent_projects_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .recent_projects_picker
                    .projects
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        q.is_empty()
                            || p.name.to_lowercase().contains(&q)
                            || p.path.to_string_lossy().to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let Some(&pi) = matches.get(self.recent_projects_picker.selected) {
                    let path = self.recent_projects_picker.projects[pi].path.clone();
                    self.switch_to_project(&path, cx);
                }
                true
            }
            "up" | "down" => {
                let q = self.recent_projects_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .recent_projects_picker
                    .projects
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        q.is_empty()
                            || p.name.to_lowercase().contains(&q)
                            || p.path.to_string_lossy().to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                let n = matches.len();
                if n == 0 {
                    return true;
                }
                match key {
                    "down" => {
                        self.recent_projects_picker.selected =
                            move_selection_wrap(self.recent_projects_picker.selected, n, 1);
                    }
                    "up" => {
                        self.recent_projects_picker.selected =
                            move_selection_wrap(self.recent_projects_picker.selected, n, -1);
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                if key == "backspace" {
                    self.recent_projects_picker.query.pop();
                    self.recent_projects_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if key.chars().count() == 1 && !key.starts_with(char::is_control) {
                    self.recent_projects_picker.query.push_str(key);
                    self.recent_projects_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                false
            }
        }
    }
}

/// Switch to (open) the project at `path`, recording it as recent.
impl EditorView {
    pub(crate) fn switch_to_project(&mut self, path: &Path, cx: &mut Context<Self>) {
        // Record as recent so it survives restart.
        let mut store = meow_engine::recent_projects::RecentProjects::load();
        store.record(path);
        store.save();
        self.recent_projects_picker.open = false;
        self.focus_stack
            .remove(UiLayer::Modal(ModalKind::RecentWorkspaces));
        self.switch_to_recent_workspace(path, cx);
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
