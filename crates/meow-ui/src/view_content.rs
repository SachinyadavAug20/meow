use crate::{
    canvas_painting,
    preview::image_helpers::{format_size, natural_dimensions},
    tab_bar,
    view::EditorView,
    view_layout,
};
use gpui::{Background, Context, Div, ParentElement, Styled, Window, div, px};
use meow_core::buffer_kind::{BufferKind, PreviewMode};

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
        // In Split mode the canvas and preview share the width 50/50, so the
        // wrap column budget and the text-preview width are halved for each
        // half. This keeps both sides from fighting over the full window width.
        let half_avail_w = (avail_w / 2.0).max(40.0);
        let half_max_cols = if self.session.workspace.wrap {
            ((half_avail_w / cell_w_measured).floor() as usize).max(20)
        } else {
            0
        };
        let scroll_left = self.session.workspace.scroll_left;
        let wrap = self.session.workspace.wrap;
        let effective_scroll_left = if wrap { 0 } else { scroll_left };

        // When the Home Screen is active, show it regardless of whether a
        // scratch buffer still exists (e.g. after closing the last tab).
        if self.session.workspace.home_screen {
            return view_layout::home_panel(
                &self.session.workspace,
                self.state_store.recent_files(),
                theme,
                cx,
            );
        }

        match self.snapshot(window) {
            Some(s) => {
                // Content area: code canvas or a rich preview.
                let content: Div = if s.kind == BufferKind::Image {
                    // Raster images: dedicated preview only — never the text
                    // editor canvas.
                    self.render_preview_content(window, cx, theme, &s)
                } else if s.kind == BufferKind::Svg {
                    // SVG: Code → editable XML canvas; Split → source left +
                    // rendered preview right; Preview → rendered image only.
                    match s.preview_mode {
                        PreviewMode::Preview => {
                            self.render_preview_content(window, cx, theme, &s).flex_1()
                        }
                        PreviewMode::Split => {
                            let canvas = self.render_editor_canvas(
                                window,
                                cx,
                                theme,
                                &s,
                                cursor_visible,
                                effective_scroll_left,
                                half_max_cols,
                                false,
                            );
                            let preview = self
                                .render_preview_content(window, cx, theme, &s)
                                .flex_1()
                                .min_w_0();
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
                                .child(preview)
                        }
                        PreviewMode::Code => self.render_editor_canvas(
                            window,
                            cx,
                            theme,
                            &s,
                            cursor_visible,
                            effective_scroll_left,
                            max_cols,
                            false,
                        ),
                    }
                } else if !s.kind.is_editable() {
                    // Pdf / Binary — dedicated preview view.
                    self.render_preview_content(window, cx, theme, &s)
                } else if s.preview_mode != PreviewMode::Code {
                    // Markdown / Mermaid in Preview or Split mode.
                    // Full Preview mode uses the whole avail_w; Split mode
                    // halves it so the code editor and preview share 50/50.
                    let preview_w = match s.preview_mode {
                        PreviewMode::Preview => avail_w,
                        PreviewMode::Split => half_avail_w,
                        PreviewMode::Code => avail_w,
                    };
                    let preview = self.render_text_preview(window, cx, theme, &s, preview_w);
                    match s.preview_mode {
                        PreviewMode::Preview => preview.flex_1().min_w_0(),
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
                                half_max_cols,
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
                        PreviewMode::Code => preview.flex_1().min_w_0(),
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

                // Status-bar metadata for non-text preview buffers (replaces
                // the Ln/Col • UTF-8 • WRAP • Language line).
                let preview_meta: Option<String> = {
                    let path = self
                        .session
                        .workspace
                        .active_buffer()
                        .and_then(|b| b.path.as_deref())
                        .unwrap_or(std::path::Path::new(""));
                    match s.kind {
                        BufferKind::Image | BufferKind::Pdf | BufferKind::Binary => {
                            let size = std::fs::metadata(path)
                                .ok()
                                .map(|m| format_size(m.len()))
                                .unwrap_or_else(|| "--".to_string());
                            let label = match s.kind {
                                BufferKind::Pdf => "PDF".to_string(),
                                BufferKind::Binary => "Binary".to_string(),
                                BufferKind::Image => path
                                    .extension()
                                    .and_then(|e| e.to_str())
                                    .map(|e| e.to_uppercase())
                                    .unwrap_or("IMAGE".to_string()),
                                _ => String::new(),
                            };
                            let zoom = self
                                .preview_state
                                .as_ref()
                                .map(|st| st.zoom_percent())
                                .unwrap_or(100);
                            // Image metadata includes dimensions + fit/zoom state
                            // (`PNG • 1920×1080 • 316.3 KB • Fit`).
                            if s.kind == BufferKind::Image {
                                let dims = natural_dimensions(path)
                                    .map(|(w, h)| format!("{w:.0}×{h:.0}"))
                                    .unwrap_or_else(|| "--×--".to_string());
                                let fit =
                                    self.preview_state.as_ref().map(|st| st.fit).unwrap_or(true);
                                let zoom_label = if fit {
                                    "Fit".to_string()
                                } else {
                                    format!("{zoom}%")
                                };
                                Some(format!("{label} • {dims} • {size} • {zoom_label}"))
                            } else {
                                Some(format!("{} • {} • {}%", label, size, zoom))
                            }
                        }
                        BufferKind::Svg if s.preview_mode != PreviewMode::Code => {
                            let zoom = self
                                .preview_state
                                .as_ref()
                                .map(|st| st.zoom_percent())
                                .unwrap_or(100);
                            let fit = self.preview_state.as_ref().map(|st| st.fit).unwrap_or(true);
                            let dims = natural_dimensions(path)
                                .map(|(w, h)| format!("{w:.0}×{h:.0}"))
                                .unwrap_or_else(|| "--×--".to_string());
                            let zoom_label = if fit {
                                "Fit".to_string()
                            } else {
                                format!("{zoom}%")
                            };
                            Some(format!("SVG • {dims} • {zoom_label}"))
                        }
                        BufferKind::Markdown if s.preview_mode == PreviewMode::Preview => {
                            Some("Markdown · Preview".to_string())
                        }
                        _ => None,
                    }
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
                    preview_meta.as_deref(),
                )
            }
            None => view_layout::home_panel(
                &self.session.workspace,
                self.state_store.recent_files(),
                theme,
                cx,
            ),
        }
    }
}
