use crate::{
    activity_rail, canvas_painting, find_widget, overlays, overlays_find, overlays_grep,
    status_bar, tab_bar, view::EditorView, view_bottom_panel, view_layout,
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
        let cursor_visible = matches!(
            self.session.vim.mode,
            Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine | Mode::Replace
        );
        let status_msg: String = self
            .session
            .workspace
            .status_message
            .as_deref()
            .unwrap_or("")
            .to_string();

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
                        view_layout::search_match_info(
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
        let chrome_h: f32 = tab_bar::TAB_BAR_HEIGHT + 24.0 + status_bar::STATUS_BAR_HEIGHT + 12.0;
        let viewport_h = (win_h - chrome_h).max(self.cell_h);
        self.screen_rows = ((viewport_h / self.cell_h).ceil() as usize).max(1) + 1;

        let win_w = win_bounds.size.width.to_f64() as f32;
        // Cache cell metrics keyed by (font_size_bits, code_font,
        // line_height_bits). Cursor-movement frames (`j`/`k`/`h`/`l`, scroll)
        // change none of these, so they hit the cache and skip repeated font
        // shaping/measurement.
        let font_size_bits = self.font_size.to_bits();
        let line_height_bits = self.line_height.to_bits();
        let key = (
            font_size_bits,
            self.theme.code_font.clone(),
            line_height_bits,
        );
        let cell_w_measured = match &self.cell_metrics_cache {
            Some((cached_key, (w, _))) if cached_key == &key => *w,
            _ => {
                let (w, h) = canvas_painting::measure_cell_metrics(window, win_w, win_h);
                self.cell_metrics_cache = Some((key.clone(), (w, h)));
                w
            }
        };
        let main_panel_content = self.editor_or_home_content(
            window,
            cx,
            &theme,
            win_w,
            cell_w_measured,
            &mode_label,
            mode_color,
            cursor_visible,
            &status_msg,
        );

        // Root shell: top row (Activity Rail | optional File Explorer | Main Panel)
        // plus optional bottom console drawer. Modals are absolute-positioned
        // backdrops rendered dead-center on top of everything.
        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(Self::handle_scroll_wheel))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .relative()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.bg_app)))
            .p(px(6.0))
            .gap(px(6.0))
            .flex()
            .flex_col()
            .min_h_0()
            .child(
                // Top row: rail | explorer | main panel.
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(activity_rail::render_activity_rail(
                        view_layout::rail_active(&self.session.vim.mode),
                        self.hovered_rail,
                        &theme,
                        cx,
                    ))
                    .child(if self.session.workspace.sidebar_open {
                        view_layout::explorer_panel(
                            &self.session.workspace,
                            self.session.explorer.as_ref(),
                            &self.git_status,
                            &theme,
                            cx,
                        )
                    } else {
                        div()
                    })
                    .child(main_panel_content),
            )
            // Bottom console/tasks drawer (Ctrl+j to toggle).
            .child(view_bottom_panel::render_bottom_panel(
                self, cx, &theme, window,
            ))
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
                )
            } else {
                div()
            })
            // Transient toast notifications (bottom-right, above status bar).
            .child(self.toast_manager.render(&theme))
    }
}
