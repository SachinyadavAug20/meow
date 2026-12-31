//! Secondary split editor pane: header bar, canvas rendering, and input dispatch.

use super::focus_bar;
use crate::canvas::canvas_painting;
use crate::icons::{close_icon, render_file_icon};
use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, ICON_MD, ICON_XS, TAB_BAR_H, TEXT_MICRO, TEXT_UI};
use crate::view::EditorView;
use crate::view::view_canvas::CanvasPaneOpts;
use crate::view::view_editing;
use crate::view::view_input_vim;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, KeyDownEvent, MouseButton,
    ParentElement, Styled, Window, div, px,
};
use meow_core::Mode;

impl EditorView {
    /// Render the right-hand secondary split pane with a 2px top focus bar,
    /// clickable filename header + close `×`, and live secondary buffer canvas.
    pub(crate) fn render_secondary_pane(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &Theme,
    ) -> Div {
        let count = self.session.workspace.buffers.len();
        self.split.clamp_index(count);
        let sec_idx = self
            .split
            .secondary_buffer_idx
            .unwrap_or(self.session.workspace.active_buffer)
            .min(count.saturating_sub(1));

        let right_focused = self.secondary_editor_has_focus();
        let (title, path_str, dirty, line_count) = self
            .session
            .workspace
            .buffers
            .get(sec_idx)
            .map(|b| {
                (
                    b.title().to_string(),
                    b.path.as_ref().map(|p| p.to_string_lossy().to_string()),
                    b.dirty,
                    b.line_count(),
                )
            })
            .unwrap_or_else(|| ("(empty)".to_string(), None, false, 0));

        if line_count > 0 {
            self.split.secondary_scroll_row = self
                .split
                .secondary_scroll_row
                .min(line_count.saturating_sub(1));
        } else {
            self.split.secondary_scroll_row = 0;
        }

        let header = div()
            .h(px(TAB_BAR_H))
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .px(px(CELL_PAD_X))
            .gap(px(6.0))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_b_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .cursor_pointer()
            .child(if let Some(p) = path_str.as_deref() {
                div()
                    .w(px(ICON_MD))
                    .h(px(ICON_MD))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(render_file_icon(p, ICON_MD, false, theme))
            } else {
                div()
            })
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(TEXT_UI))
                    .font_weight(if right_focused {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(gpui::rgb(if right_focused {
                        theme.fg_primary
                    } else {
                        theme.fg_secondary
                    }))
                    .child(title),
            )
            .child(if dirty {
                div()
                    .w(px(6.0))
                    .h(px(6.0))
                    .bg(Background::from(gpui::rgb(theme.tab_dirty)))
                    .rounded_none()
                    .flex_shrink_0()
            } else {
                div()
            })
            .child(div().flex_1())
            .child(
                div()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(if right_focused {
                        theme.accent
                    } else {
                        theme.fg_muted
                    }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("SPLIT"),
            )
            .child(
                div()
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .rounded_none()
                    .child(close_icon(ICON_XS).text_color(gpui::rgb(theme.fg_secondary)))
                    .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, mut_cx| {
                            this.split.enabled = false;
                            this.focus_editor_pane();
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    ),
            );

        let win_w = self.canvas_width;
        let sidebar_w = if self.session.workspace.sidebar_open {
            crate::sidebar::SIDEBAR_WIDTH + 6.0
        } else {
            0.0
        };
        let gutter_w = canvas_painting::LINE_NUMBER_WIDTH;
        let pane_w = ((win_w - 44.0 - sidebar_w) / 2.0 - gutter_w - 24.0).max(40.0);
        let max_cols = if self.session.workspace.wrap {
            ((pane_w / self.cell_w.max(1.0)).floor() as usize).max(20)
        } else {
            0
        };
        let cursor_visible = matches!(
            if right_focused {
                self.session.vim.mode
            } else {
                Mode::Normal
            },
            Mode::Normal | Mode::Insert | Mode::Visual | Mode::VisualLine | Mode::Replace
        );

        let body = if let Some(snap) =
            self.snapshot_for_buffer(sec_idx, self.split.secondary_scroll_row)
        {
            self.render_canvas_for_snapshot(
                window,
                cx,
                theme,
                &snap,
                CanvasPaneOpts {
                    buffer_idx: sec_idx,
                    scroll_top: self.split.secondary_scroll_row,
                    scroll_left: 0,
                    max_cols,
                    cursor_visible,
                    show_minimap: false,
                    editor_active: right_focused,
                    is_primary: false,
                    hitbox: self.secondary_canvas_hitbox.clone(),
                },
            )
        } else {
            div()
                .flex_1()
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .bg(Background::from(gpui::rgb(theme.bg_editor)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, mut_cx| {
                    this.focus_secondary_pane();
                    mut_cx.notify();
                }),
            )
            .child(focus_bar(right_focused, theme))
            .child(header)
            .child(body)
    }

    /// Dispatch a Vim key into the secondary split pane's buffer without
    /// permanently mutating the primary pane's active tab or scroll offset.
    pub(crate) fn handle_secondary_vim_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let count = self.session.workspace.buffers.len();
        if count == 0 {
            return;
        }
        self.split.clamp_index(count);
        let sec_idx = self
            .split
            .secondary_buffer_idx
            .unwrap_or(self.session.workspace.active_buffer)
            .min(count - 1);
        let orig_active = self.session.workspace.active_buffer;
        let orig_scroll = self.session.workspace.scroll_top;

        self.session.workspace.active_buffer = sec_idx;
        self.session.workspace.scroll_top = self.split.secondary_scroll_row;
        view_input_vim::handle_vim_engine_key(self, event, window, cx);
        self.split.secondary_scroll_row = self.session.workspace.scroll_top;
        self.split.secondary_buffer_idx = Some(
            self.session
                .workspace
                .active_buffer
                .min(self.session.workspace.buffers.len().saturating_sub(1)),
        );

        let new_count = self.session.workspace.buffers.len();
        if new_count > 0 {
            self.session.workspace.active_buffer = orig_active.min(new_count - 1);
            self.session.workspace.scroll_top = orig_scroll;
            view_editing::sync_cursor_view(self, window);
        }
    }
}
