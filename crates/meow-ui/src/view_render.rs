use crate::view_lsp::language_id_string;
use crate::{
    activity_rail, canvas_painting, luna, outline_panel, overlays_git_hunk, overlays_keybindings,
    status_bar, tab_bar, view::EditorView, view_layout, view_scroll, view_status_meta, view_zen,
};
use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    Styled, Window, div, px,
};
use meow_core::Mode;
impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Drain any pending async git snapshot result (25ms-equivalent poll on
        // every render frame; zero overhead when no fetch is in flight).
        self.drain_git_snapshot(cx);

        // Poll the workspace/git fingerprint watcher and refresh affected UI.
        self.poll_workspace_watcher(cx);

        // Re-bind keyboard focus when window is active but view lacks focus
        // (Wayland/Hyprland can lose focus; checked every render).
        if !self.focus_handle.is_focused(window) && window.is_window_active() {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        let mode_label = self.session.vim.mode_label().to_string();
        let mode_color = self.theme.mode_color(self.session.vim.mode);
        let theme = self.theme.clone();
        // Clamp the active buffer's scroll to its bounds every frame (blank-black-canvas tab-close bug).
        self.session.workspace.clamp_scroll_for_active_buffer();
        let cursor_visible = matches!(
            self.session.vim.mode,
            Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine | Mode::Replace
        );
        // Keep the shared dirty flag accurate for the OS window-close handler.
        self.session.dirty_flag.store(
            self.session.workspace.buffers.iter().any(|b| b.dirty),
            std::sync::atomic::Ordering::Relaxed,
        );

        // Derive screen_rows from window/canvas height so editor canvas fills
        // 100% of vertical editor height at any resolution. Chrome = tab bar +
        // breadcrumb + status bar + outer window padding.
        let win_bounds = window.bounds();
        let win_h = win_bounds.size.height.to_f64() as f32;
        let win_w = win_bounds.size.width.to_f64() as f32;
        self.canvas_width = win_w;
        let breadcrumb_h = crate::breadcrumbs_bar::breadcrumb_height(self);
        let chrome_h: f32 = tab_bar::TAB_BAR_HEIGHT + breadcrumb_h + status_bar::STATUS_BAR_HEIGHT;
        // Single source of truth for (cell_w, cell_h): measure from active
        // font size + line height, cached by (font_size_bits, code_font,
        // line_height_bits). view_render and canvas editors share cell_h so
        // the painted row count matches the viewport row count (no blank strip
        // below the last line).
        let font_size_bits = self.font_size.to_bits();
        let line_height_bits = self.line_height.to_bits();
        let key = (
            font_size_bits,
            self.theme.code_font.clone(),
            line_height_bits,
        );
        let (cell_w_measured, cell_h_measured) = match &self.cell_metrics_cache {
            Some((cached_key, (w, h))) if cached_key == &key => (*w, *h),
            _ => {
                let (w, h) = canvas_painting::measure_cell_metrics(
                    window,
                    &self.theme.code_font,
                    self.font_size,
                    self.line_height,
                );
                self.cell_metrics_cache = Some((key.clone(), (w, h)));
                (w, h)
            }
        };
        self.cell_w = cell_w_measured;
        self.cell_h = cell_h_measured;

        let canvas_h = win_h - chrome_h;
        self.screen_rows = view_scroll::compute_screen_rows(canvas_h, self.cell_h);
        let mut main_panel_content = self.editor_or_home_content(
            window,
            cx,
            &theme,
            win_w,
            cell_w_measured,
            &mode_label,
            mode_color,
            cursor_visible,
        );

        // When Zen Mode is active, center the canvas with a max width so the
        // editor reads like a distraction-free document.
        if view_zen::zen_active(self) {
            main_panel_content = div()
                .flex()
                .justify_center()
                .flex_1()
                .min_w_0()
                .child(main_panel_content.w_full().min_w_0().max_w(px(960.0)));
        }

        // Status-bar metadata: derived from the active buffer when a file is
        // open, otherwise the simplified Home Screen status bar.
        let (
            status_filename,
            status_dirty,
            status_line,
            status_col,
            status_line_count,
            status_language,
            status_preview_meta,
        ) = view_status_meta::status_bar_metadata(self, window, &theme);

        // Diagnostic counts and active LSP server name for the status bar.
        let (status_errors, status_warnings) = self
            .get_buffer()
            .and_then(|buf| buf.path.as_ref())
            .map(|path| self.session.lsp_state.counts_for(path))
            .unwrap_or((0, 0));
        let status_server = self
            .get_buffer()
            .map(|buf| language_id_string(buf.language))
            .filter(|id| !id.is_empty())
            .and_then(|id| self.session.lsp_state.active_server(&id).cloned());

        // Line-ending indicator computed from the active buffer's first lines.
        let line_ending = crate::view_indent_detection::compute_line_ending(self);

        // Auto-detect the indentation style of the active buffer so the status
        // bar indentation cell stays current (Spaces: 4 / Tabs: 4, etc.).
        crate::view_indent_detection::auto_detect_indent_style(self);

        // Root shell: top row (rail | explorer | main panel) plus a continuous
        // Status Bar row below it (spans x = 44..W).
        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .relative()
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .bg(Background::from(gpui::rgb(theme.bg_editor)))
            .p(px(0.0))
            .gap(px(0.0))
            .flex()
            .flex_col()
            .min_h_0()
            .child(
                // Top row: rail | explorer | main panel body.
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(if view_zen::zen_active(self) {
                        div()
                    } else {
                        activity_rail::render_activity_rail(
                            view_layout::rail_active(
                                &self.session.vim.mode,
                                self.session.workspace.sidebar_open,
                                self.session.workspace.outline_open,
                                self.get_buffer()
                                    .map(|b| b.title() == "Tutor")
                                    .unwrap_or(false),
                                self.git_sidebar.open,
                            ),
                            self.hovered_rail,
                            self.theme_picker_open,
                            self.session.workspace.sidebar_open || self.get_buffer().is_some(),
                            &theme,
                            cx,
                        )
                    })
                    .child(if view_zen::zen_active(self) {
                        div()
                    } else if self.session.workspace.outline_open {
                        outline_panel::render_outline_panel(
                            &self.session.workspace,
                            self,
                            &theme,
                            cx,
                        )
                    } else if self.session.workspace.sidebar_open {
                        view_layout::explorer_panel(
                            &self.session.workspace,
                            self.session.explorer.as_ref(),
                            &self.git_status,
                            &theme,
                            &self.explorer_scroll_handle,
                            cx,
                        )
                    } else {
                        div()
                    })
                    .child(if view_zen::zen_active(self) || !self.git_sidebar.open {
                        div()
                    } else {
                        self.render_git_sidebar(&theme, cx)
                    })
                    .child(if self.split.enabled {
                        // Vertical split: primary canvas (left) | 1px divider |
                        // secondary pane (right), each flex_1 for a sharp 50/50 split.
                        div()
                            .flex()
                            .flex_row()
                            .flex_1()
                            .min_h_0()
                            .child(main_panel_content.flex_1().min_w_0())
                            .child(
                                div()
                                    .w(px(1.0))
                                    .flex_shrink_0()
                                    .bg(Background::from(gpui::rgb(theme.border_subtle))),
                            )
                            .child(
                                self.render_secondary_pane(
                                    window,
                                    cx,
                                    &theme,
                                    self.cell_w,
                                    self.cell_h,
                                    self.screen_rows,
                                )
                                .flex_1()
                                .min_w_0(),
                            )
                    } else {
                        main_panel_content
                    })
                    .child(if view_zen::zen_active(self) {
                        div()
                    } else {
                        luna::render_luna_dock(self, cx, &theme)
                    }),
            )
            // Status Bar row: continuous from x = 44 (right of Activity Rail) to
            // x = window_width, directly below the Explorer + Editor + Dock.
            // Hidden in Zen Mode (including its 44px RAIL_W spacer).
            .when(!view_zen::zen_active(self), |this| {
                this.child(
                    div()
                        .h(px(status_bar::STATUS_BAR_HEIGHT))
                        .flex()
                        .flex_row()
                        .min_h_0()
                        // Empty spacer aligned with the Activity Rail width so the
                        // status bar content starts at x = 44 and runs flush to the
                        // right window edge.
                        .child(div().w(px(crate::tokens::RAIL_W)).flex_shrink_0())
                        .child(
                            // Status bar content spanning x = 44..W.
                            status_bar::render_status_bar(
                                &mode_label,
                                mode_color,
                                self.session.workspace.git_branch.as_deref(),
                                self.session.workspace.wrap,
                                &status_filename,
                                status_dirty,
                                status_line,
                                status_col,
                                status_line_count,
                                status_language,
                                status_preview_meta.as_deref(),
                                status_errors,
                                status_warnings,
                                status_server.as_deref(),
                                self.session.workspace.status_message.as_deref(),
                                line_ending,
                                self.indent_style,
                                &theme,
                                cx,
                            )
                            .flex_1(),
                        ),
                )
            })
            // Transient overlays: command bar, search, find, file picker, live
            // grep, theme picker, command palette, toasts, confirm dialogs,
            // hover card.
            .child(self.render_overlays(window, cx, &theme))
            // Git hunk popover (`gp`) — floats above everything.
            .child(overlays_git_hunk::render_git_hunk_popover(
                self,
                &theme,
                window.bounds(),
            ))
            // Keybindings reference sheet (`F1`) — floats above everything.
            .child(overlays_keybindings::render_keybindings_sheet(
                self, cx, &theme,
            ))
    }
}
