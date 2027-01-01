//! Transient overlay rendering for the editor view.
//!
//! Groups the command bar, search bar, find widget, file picker, live grep,
//! theme picker, command palette, toasts, confirm dialogs, and LSP hover card
//! into a single container layer so `view_render.rs` stays under the file-size
//! cap.

use crate::overlays::overlays_confirm;
use crate::overlays::overlays_ex_suggest;
use crate::overlays::overlays_find;
use crate::overlays::overlays_goto_line;
use crate::overlays::overlays_grep;
use crate::overlays::overlays_hover;
use crate::overlays::overlays_replace;
use crate::overlays::overlays_which_key;
use crate::theme::Theme;
use crate::view::EditorView;
use crate::view::view_search_match;
use crate::view::view_zen;
use crate::{find_widget, overlays};
use gpui::{Context, IntoElement, ParentElement, Styled, Window, div};

impl EditorView {
    /// Render all transient overlays as one container layer.
    ///
    /// Each overlay is conditionally rendered (empty `div()` when inactive) so
    /// the layer is a no-op when no overlay is open.
    pub fn render_overlays(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &Theme,
    ) -> impl IntoElement {
        // Compute `[current/total]` match info for the floating find widget.
        let find_match_info: Option<String> = match self.session.vim.mode {
            meow_core::Mode::Search { .. } => {
                let pattern = if !self.session.vim.search_buf.is_empty() {
                    self.session.vim.search_buf.as_str()
                } else {
                    self.session
                        .vim
                        .last_search
                        .as_ref()
                        .map(|(p, _)| p.as_str())
                        .unwrap_or("")
                };
                if !pattern.is_empty() {
                    if let Some(buf) = self.get_buffer() {
                        view_search_match::search_match_info(
                            buf,
                            buf.line_count(),
                            pattern,
                            buf.cursor_position(),
                        )
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };
        let find_case_sensitive = self
            .session
            .vim
            .search_force_ic
            .unwrap_or(self.session.workspace.ignorecase);

        let win_bounds = window.bounds();
        let win_h = win_bounds.size.height.to_f64() as f32;
        let win_w = self.canvas_width;

        let breadcrumb_h = crate::breadcrumb::breadcrumbs_bar::breadcrumb_height(self);
        let canvas_top = crate::tokens::TAB_BAR_H + breadcrumb_h;
        let status_line_count = self.get_buffer().map(|b| b.line_count()).unwrap_or(1);
        let gutter_w = {
            let digits = status_line_count.to_string().len().max(4);
            (digits as f32 + 1.0) * self.cell_w + 8.0
        };

        div()
            .absolute()
            .inset_0()
            .size_full()
            .child(
                if matches!(self.session.vim.mode, meow_core::Mode::Command) {
                    overlays::render_command_bar(&self.session.vim, theme)
                } else {
                    div()
                },
            )
            .child(
                if matches!(self.session.vim.mode, meow_core::Mode::Command) {
                    overlays_ex_suggest::render_ex_suggest(self, theme)
                } else {
                    div()
                },
            )
            .child(
                if matches!(self.session.vim.mode, meow_core::Mode::Search { .. }) {
                    overlays::render_search_bar(&self.session.vim, theme)
                } else {
                    div()
                },
            )
            .child(
                if matches!(self.session.vim.mode, meow_core::Mode::Search { .. }) {
                    find_widget::render_find_widget(
                        &self.session.vim,
                        find_match_info.as_deref(),
                        find_case_sensitive,
                        theme,
                        cx,
                    )
                } else {
                    div()
                },
            )
            .child(if self.find_replace_open {
                overlays_replace::render_find_replace_bar(self, cx, theme)
            } else {
                div()
            })
            .child(
                if matches!(self.session.vim.mode, meow_core::Mode::FilePicker) {
                    overlays_find::render_file_picker(
                        window,
                        &self.session.vim,
                        &self.session.workspace,
                        &self.palette,
                        theme,
                        cx,
                        &self.file_picker_scroll_handle,
                    )
                } else {
                    div()
                },
            )
            .child(
                if matches!(self.session.vim.mode, meow_core::Mode::LiveGrep) {
                    overlays_grep::render_grep(
                        self.session.grep.as_ref(),
                        &self.session.workspace,
                        theme,
                        cx,
                        self.is_grep_searching,
                        &self.grep_scroll_handle,
                        if self.grep_replace_open {
                            Some(&self.grep_replace_query)
                        } else {
                            None
                        },
                        win_w,
                        win_h,
                    )
                } else {
                    div()
                },
            )
            .child(if self.theme_picker_open {
                crate::theme::render_theme_picker(
                    &self.theme_engine,
                    cx,
                    self.theme_picker_selected,
                    &self.theme_picker_filter,
                    &self.theme_picker_scroll_handle,
                    win_w,
                    win_h,
                )
            } else {
                div()
            })
            .child(if self.settings_open {
                crate::view_settings::render_settings_modal(self, cx, theme, &self.theme_engine)
            } else {
                div()
            })
            .child(if self.palette_open {
                crate::overlays::overlays_palette::render_command_palette(
                    &self.palette,
                    &self.session.workspace,
                    theme,
                    &self.theme_engine,
                    cx,
                    self.palette_selected,
                    &self.palette_filter,
                    &self.palette_scroll_handle,
                    win_w,
                    win_h,
                )
            } else {
                div()
            })
            .child(if self.symbol_picker.open {
                crate::overlays::overlays_symbols::render_symbol_sheet(
                    theme,
                    cx,
                    &self.symbol_picker.query,
                    &self.symbol_picker.items,
                    self.symbol_picker.selected,
                    &self.symbol_picker.scroll,
                    win_w,
                    win_h,
                )
            } else {
                div()
            })
            .child(if self.ws_symbol_picker.open {
                self.render_ws_symbol_picker(theme, cx)
            } else {
                div()
            })
            .child(if self.recent_picker.open {
                self.render_recent_picker(theme, cx)
            } else {
                div()
            })
            .child(if self.branch_picker.open {
                self.render_branch_picker(theme, cx)
            } else {
                div()
            })
            .child(if self.snippet_picker.open {
                Self::render_snippet_picker(
                    theme,
                    cx,
                    &self.snippet_picker.query,
                    &self.snippet_picker.snippets,
                    self.snippet_picker.selected,
                    &self.snippet_picker.scroll,
                    win_w,
                    win_h,
                )
            } else {
                div()
            })
            .child(if let Some(cd) = self.compare_diff.clone() {
                self.render_compare_diff(cx, theme, &cd)
            } else {
                div()
            })
            .child(if self.goto_line_input.is_some() {
                overlays_goto_line::render_goto_line_modal(self, cx, theme)
            } else {
                div()
            })
            .child(if view_zen::zen_active(self) || !self.runner.open {
                div()
            } else {
                self.render_runner_drawer(theme, cx)
            })
            .child(self.toast_manager.render(theme, cx))
            .child(crate::overlays::overlays_inline_edit::render_inline_edit_bar(self, cx, theme))
            .child(if let Some(dlg) = &self.session.dialog_state.dialog {
                overlays_confirm::render_confirm_dialog(
                    Some(dlg),
                    theme,
                    cx,
                    self.viewport_w,
                    self.viewport_h,
                )
            } else {
                div()
            })
            .child({
                overlays_hover::hover_anchor(self, self.cell_w, self.cell_h, gutter_w, canvas_top)
                    .and_then(|(anchor_x, anchor_y)| {
                        overlays_hover::render_hover_card(
                            self,
                            theme,
                            anchor_x,
                            anchor_y,
                            win_w,
                            win_h,
                            self.cell_w,
                            self.cell_h,
                        )
                    })
                    .unwrap_or_else(|| div())
            })
            .child(crate::view::view_lsp_overlays::render_lsp_overlays(
                self,
                theme,
                crate::view::view_lsp_overlays::LayoutCtx {
                    cell_w: self.cell_w,
                    cell_h: self.cell_h,
                    gutter_w,
                    canvas_top,
                    win_w,
                    win_h,
                },
            ))
            .child(overlays_which_key::render_which_key(
                self,
                &self.session.vim,
                theme,
            ))
    }
}
