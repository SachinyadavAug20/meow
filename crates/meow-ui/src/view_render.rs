use crate::{
    activity_rail, canvas_painting, find_widget, luna, overlays, overlays_find, overlays_grep,
    status_bar, tab_bar, view::EditorView, view_layout, view_scroll, view_search_match,
    view_status_meta,
};
use gpui::{
    Background, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    Styled, Window, div, px,
};
use meow_core::Mode;
impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Re-bind keyboard focus whenever the window is active but the view
        // doesn't have focus (Wayland/Hyprland can lose focus after window
        // activation, so we check every render instead of a one-shot boolean).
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
        // Compute `[current/total]` match info for the floating find widget
        // when a search is active.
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

        // Derive `screen_rows` from the actual window/canvas height so the
        // editor canvas fills 100% of the vertical editor height at any
        // resolution (no more 29-line cap). Chrome = tab bar + breadcrumb +
        // status bar + outer window padding.
        let win_bounds = window.bounds();
        let win_h = win_bounds.size.height.to_f64() as f32;
        let win_w = win_bounds.size.width.to_f64() as f32;
        self.canvas_width = win_w;
        let has_breadcrumb = self
            .session
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .is_some();
        let breadcrumb_h = if has_breadcrumb { 24.0 } else { 0.0 };
        let chrome_h: f32 = tab_bar::TAB_BAR_HEIGHT + breadcrumb_h + status_bar::STATUS_BAR_HEIGHT;

        // Single source of truth for (cell_w, cell_h): measure once from the
        // active font size + line height multiplier, cached by
        // (font_size_bits, code_font, line_height_bits). Both view_render and
        // canvas.rs / canvas_editor.rs must use the exact same cell_h so the
        // row count the canvas paints matches the row count the viewport
        // expects (no blank strip below the last line).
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
        let main_panel_content = self.editor_or_home_content(
            window,
            cx,
            &theme,
            win_w,
            cell_w_measured,
            &mode_label,
            mode_color,
            cursor_visible,
        );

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

        // Root shell: top row (Activity Rail | optional File Explorer | Main Panel)
        // plus a continuous Status Bar row below it (spans x = 44..W).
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
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(activity_rail::render_activity_rail(
                        view_layout::rail_active(
                            &self.session.vim.mode,
                            self.session.workspace.sidebar_open,
                            self.get_buffer()
                                .map(|b| b.title() == "Tutor")
                                .unwrap_or(false),
                        ),
                        self.hovered_rail,
                        self.theme_picker_open,
                        self.session.workspace.sidebar_open || self.get_buffer().is_some(),
                        &theme,
                        cx,
                    ))
                    .child(if self.session.workspace.sidebar_open {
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
                    .child(main_panel_content)
                    .child(luna::render_luna_dock(self, cx, &theme)),
            )
            // Status Bar row: continuous from x = 44 (right of Activity Rail) to
            // x = window_width, directly below the Explorer + Editor + Dock.
            .child(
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
                            &theme,
                            cx,
                        )
                        .flex_1(),
                    ),
            )
            // Bottom console/tasks drawer (Ctrl+j to toggle).
            .child(if matches!(self.session.vim.mode, Mode::Command) {
                overlays::render_command_bar(&self.session.vim, &theme)
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::Search { .. }) {
                overlays::render_search_bar(&self.session.vim, &theme)
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::Search { .. }) {
                find_widget::render_find_widget(
                    &self.session.vim,
                    find_match_info.as_deref(),
                    find_case_sensitive,
                    &theme,
                    cx,
                )
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::FilePicker) {
                overlays_find::render_file_picker(
                    window,
                    &self.session.vim,
                    &self.session.workspace,
                    &self.palette,
                    &theme,
                    cx,
                    &self.file_picker_scroll_handle,
                )
            } else {
                div()
            })
            .child(if matches!(self.session.vim.mode, Mode::LiveGrep) {
                overlays_grep::render_grep(
                    window,
                    self.session.grep.as_ref(),
                    &self.session.workspace,
                    &theme,
                    cx,
                    self.is_grep_searching,
                    &self.grep_scroll_handle,
                )
            } else {
                div()
            })
            .child(if self.theme_picker_open {
                crate::theme::render_theme_picker(
                    &self.theme_engine,
                    cx,
                    self.theme_picker_selected,
                    &self.theme_picker_filter,
                    &self.theme_picker_scroll_handle,
                )
            } else {
                div()
            })
            .child(if self.palette_open {
                crate::overlays_palette::render_command_palette(
                    &self.palette,
                    &self.session.workspace,
                    &theme,
                    &self.theme_engine,
                    cx,
                    self.palette_selected,
                    &self.palette_filter,
                    &self.palette_scroll_handle,
                )
            } else {
                div()
            })
            // Transient toast notifications (bottom-right, above status bar).
            .child(self.toast_manager.render(&theme))
    }
}
