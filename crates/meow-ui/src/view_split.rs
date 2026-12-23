//! Vertical split-pane rendering.
//!
//! When [`crate::split_state::SplitState::enabled`] is true, the editor
//! canvas splits into two 50/50 panes: the primary canvas (left) and a
//! secondary scrollable pane (right) showing a different buffer. Clicking
//! the secondary pane swaps it into the active buffer so all Vim motions,
//! LSP, and editing keep working without duplicating the [`EditorSession`].
//! Pure `gpui` rendering, zero business logic.

use crate::{
    split_state::{SplitPane, SplitState},
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME},
    view::EditorView,
    view_snapshot::BufferSnapshot,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    Window, div, px,
};

impl EditorView {
    /// Render the secondary (right) split pane beside the primary canvas.
    ///
    /// Returns an empty `Div` when the split is disabled or no secondary
    /// buffer is selected. The pane shows the secondary buffer's visible
    /// rows (scrolled by `secondary_scroll_row`) and a compact header with
    /// its workspace-relative path plus a `×` close-split button. Clicking
    /// the pane body swaps it into the active buffer.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_secondary_pane(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &Theme,
        _cell_w: f32,
        _cell_h: f32,
        screen_rows: usize,
    ) -> Div {
        let SplitState {
            enabled,
            secondary_buffer_idx,
            active_pane,
            secondary_scroll_row,
            ..
        } = self.split;
        if !enabled {
            return div();
        }
        let Some(idx) = secondary_buffer_idx else {
            return div();
        };
        let buffers = &self.session.workspace.buffers;
        let buf = match buffers.get(idx) {
            Some(b) => b,
            None => return div(),
        };

        let is_focused = active_pane == SplitPane::Right;
        let scroll_top = secondary_scroll_row;
        let line_count = buf.line_count();
        let visible_texts: Vec<(usize, String)> = (0..screen_rows)
            .map(|i| scroll_top + i)
            .take_while(|&row| row < line_count)
            .map(|row| (row, buf.line_str(row).unwrap_or_default()))
            .collect();

        let path_label = buf
            .path
            .as_deref()
            .and_then(|p| p.to_str())
            .unwrap_or(buf.title())
            .to_string();

        // Values copied out so the click listener (which must be 'static)
        // doesn't borrow `buf` / `self` across the render call.
        let secondary_idx = idx;
        let cursor_line = buf.cursor_position().line;

        // Header bar: workspace-relative path + × close-split button.
        let header = div()
            .h(px(24.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.0))
            .px(px(SPACE_MD))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_b_1()
            .border_color(gpui::rgb(if is_focused {
                theme.border_active
            } else {
                theme.border_strong
            }))
            .child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(path_label),
            )
            .child(div().flex_1())
            .child(
                div()
                    .h(px(20.0))
                    .w(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_strong))
                    .rounded_none()
                    .cursor_pointer()
                    .child("×")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            this.split.enabled = false;
                            this.split.active_pane = SplitPane::Left;
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    ),
            );

        // Body: the secondary buffer's visible rows, rendered through the
        // same canvas pipeline as the primary pane (no minimap, half-width
        // wrap budget handled by the caller halving the canvas width).
        let cursor_visible = matches!(
            self.session.vim.mode,
            meow_core::Mode::Normal
                | meow_core::Mode::Insert
                | meow_core::Mode::Visual
                | meow_core::Mode::VisualLine
                | meow_core::Mode::Replace
        );
        let snap = BufferSnapshot {
            title: buf.title().to_string(),
            cursor_pos: buf.cursor_position(),
            dirty: buf.dirty,
            buffer_id: buf.id,
            revision: buf.revision,
            language: buf.language,
            kind: buf.kind,
            preview_mode: buf.preview_mode,
            line_count,
            visible_texts,
        };
        let scroll_left = self.session.workspace.scroll_left;
        let max_cols = if self.session.workspace.wrap { 60 } else { 0 };
        let body = self.render_editor_canvas(
            window,
            cx,
            theme,
            &snap,
            cursor_visible,
            scroll_left,
            max_cols,
            false, // show_minimap
        );

        let pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .border_l_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .bg(Background::from(gpui::rgb(theme.bg_editor)))
            .child(header)
            .child(body.flex_1().min_h_0().overflow_hidden().on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    // Clicking the secondary pane swaps it into the
                    // active buffer and focuses the left pane so all
                    // Vim motions and edits continue to work.
                    this.session.workspace.active_buffer = secondary_idx;
                    this.split.active_pane = SplitPane::Left;
                    this.sync_scroll(cursor_line);
                    mut_cx.stop_propagation();
                    mut_cx.notify();
                }),
            ));

        // Active pane gets a top accent border so focus is visually obvious.
        let pane = if is_focused {
            pane.border_t_1()
                .border_color(gpui::rgb(theme.border_active))
        } else {
            pane
        };

        div().flex().flex_col().flex_1().min_h_0().child(pane)
    }
}
