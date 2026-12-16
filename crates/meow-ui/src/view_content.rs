use crate::{canvas_painting, tab_bar, view::EditorView, view_layout};
use gpui::{Background, Context, Div, ParentElement, Styled, Window, div, px};
use meow_core::buffer_kind::PreviewMode;

impl EditorView {
    /// Build the main-panel content: the editor canvas when a buffer is active,
    /// otherwise the Home Screen.
    ///
    /// Every open file renders inside the same unified Main Panel
    /// (`Tab Bar` -> `Breadcrumb` -> `Content` -> `Status Bar`), so the Tab Bar
    /// and Status Bar are never hidden — even for Image, SVG, PDF, Binary, or
    /// Markdown Preview/Split views.
    ///
    /// `win_w` and `cell_w_measured` are derived from the window bounds in
    /// [`EditorView::render`] and passed in so this helper stays pure over the
    /// snapshot/mode state.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn editor_or_home_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        win_w: f32,
        cell_w_measured: f32,
        mode_label: &str,
        mode_color: u32,
        cursor_visible: bool,
    ) -> Div {
        let gutter_w = canvas_painting::LINE_NUMBER_WIDTH;
        let sidebar_w = if self.session.workspace.sidebar_open {
            crate::sidebar::SIDEBAR_WIDTH + 6.0
        } else {
            0.0
        };
        let show_minimap = win_w > 960.0 && self.session.workspace.minimap;
        let minimap_w = if show_minimap { 56.0 } else { 0.0 };
        let avail_w =
            (win_w - 12.0 - 44.0 - 6.0 - sidebar_w - minimap_w - gutter_w - 24.0).max(40.0);
        let max_cols = if self.session.workspace.wrap {
            ((avail_w / cell_w_measured).floor() as usize).max(20)
        } else {
            0
        };
        let scroll_left = self.session.workspace.scroll_left;
        let wrap = self.session.workspace.wrap;
        let effective_scroll_left = if wrap { 0 } else { scroll_left };

        match self.snapshot(window) {
            Some(s) => {
                // Content area: code canvas or a rich preview.
                let content: Div = if !s.kind.is_editable() {
                    // Image / Svg / Pdf / Binary — dedicated preview view.
                    self.render_preview_content(window, cx, theme, &s)
                } else if s.preview_mode != PreviewMode::Code {
                    // Markdown / Mermaid in Preview or Split mode.
                    let preview = self.render_text_preview(window, cx, theme, &s);
                    match s.preview_mode {
                        PreviewMode::Preview => preview.flex_1(),
                        PreviewMode::Split => {
                            // 50/50 horizontal split: code editor (left) |
                            // rich Markdown/Mermaid preview (right).
                            let canvas = self.render_editor_canvas(
                                window,
                                cx,
                                theme,
                                &s,
                                cursor_visible,
                                effective_scroll_left,
                                max_cols,
                                false,
                            );
                            div()
                                .flex()
                                .flex_row()
                                .flex_1()
                                .min_h_0()
                                .child(canvas.flex_1().min_w_0())
                                .child(
                                    div()
                                        .w(px(1.0))
                                        .bg(Background::from(gpui::rgb(theme.border_subtle)))
                                        .flex_shrink_0(),
                                )
                                .child(preview.flex_1().min_w_0())
                        }
                        PreviewMode::Code => unreachable!(),
                    }
                } else {
                    // Code editor canvas.
                    self.render_editor_canvas(
                        window,
                        cx,
                        theme,
                        &s,
                        cursor_visible,
                        effective_scroll_left,
                        max_cols,
                        show_minimap,
                    )
                };

                let tabs = tab_bar::render_tab_bar(
                    &self.session.workspace.buffers,
                    self.session.workspace.active_buffer,
                    &self.git_status,
                    theme,
                    cx,
                );
                view_layout::main_panel(
                    &self.session.workspace,
                    theme,
                    cx,
                    tabs,
                    content,
                    &s.title,
                    s.dirty,
                    s.cursor_pos.line + 1,
                    s.cursor_pos.col + 1,
                    s.line_count,
                    s.language,
                    mode_label,
                    mode_color,
                )
            }
            None => view_layout::home_panel(&self.session.workspace, theme, cx),
        }
    }
}
