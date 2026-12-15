use gpui::{Context, MouseButton, Window};
use meow_core::Mode;
use std::time::Duration;

use crate::view::EditorView;

impl EditorView {
    /// Handle a left-mouse-down on the editor canvas: position the cursor,
    /// start a drag-selection, or select a word on double-click.
    pub(crate) fn handle_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        let canvas_x = event.position.x.to_f64() as f32 - self.canvas_origin_x;
        if canvas_x < 0.0 {
            return;
        }
        let canvas_y = event.position.y.to_f64() as f32 - crate::tab_bar::TAB_BAR_HEIGHT;
        let line = (self.session.workspace.scroll_top as f32 + canvas_y / self.cell_h) as usize;
        let col = if canvas_x <= crate::canvas_painting::LINE_NUMBER_WIDTH {
            0
        } else {
            ((canvas_x - crate::canvas_painting::LINE_NUMBER_WIDTH) / self.cell_w) as usize
        };
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let pos = buf.clamp_pos(meow_core::Position { line, col }, true);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(pos);
        }

        // Double-click detection: same position within ~300ms → select word.
        let now = std::time::Instant::now();
        let is_double_click = self.last_click_time.is_some_and(|t| {
            now.duration_since(t) <= Duration::from_millis(300) && self.last_click_pos == Some(pos)
        });
        if is_double_click {
            self.select_word_at(pos, cx);
            self.mouse_drag_start = None;
        } else {
            self.session.selection = meow_core::Selection::caret(pos);
            self.mouse_drag_start = Some(pos);
        }
        self.session.vim.mode = Mode::Normal;
        self.last_click_time = Some(now);
        self.last_click_pos = Some(pos);
        cx.notify();
    }

    /// Select the word under `pos` by scanning word boundaries (alphanumeric +
    /// underscore), entering Visual mode.
    fn select_word_at(&mut self, pos: meow_core::Position, cx: &mut Context<Self>) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let line_str = buf.line_str(pos.line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        if pos.col >= chars.len() {
            return;
        }
        let c = chars[pos.col];
        if !c.is_alphanumeric() && c != '_' {
            // Clicked on a non-word char: just place cursor.
            self.session.selection = meow_core::Selection::caret(pos);
            if let Some(b) = self.session.workspace.active_buffer_mut() {
                b.set_cursor_position(pos);
            }
            cx.notify();
            return;
        }
        let mut start = pos.col;
        while start > 0
            && (chars[start.saturating_sub(1)].is_alphanumeric()
                || chars[start.saturating_sub(1)] == '_')
        {
            start -= 1;
        }
        let mut end = pos.col;
        while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
            end += 1;
        }
        let anchor = meow_core::Position {
            line: pos.line,
            col: start,
        };
        let head = meow_core::Position {
            line: pos.line,
            col: end,
        };
        self.session.selection = meow_core::Selection::new(anchor, head);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(head);
        }
        self.session.vim.mode = Mode::Visual;
        cx.notify();
    }

    /// Handle mouse move while a drag-selection is active: extend the visual
    /// selection to the current cursor position in real time.
    pub(crate) fn handle_mouse_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag_start) = self.mouse_drag_start else {
            return;
        };
        let canvas_x = event.position.x.to_f64() as f32 - self.canvas_origin_x;
        if canvas_x < 0.0 {
            return;
        }
        let canvas_y = event.position.y.to_f64() as f32 - crate::tab_bar::TAB_BAR_HEIGHT;
        let line = (self.session.workspace.scroll_top as f32 + canvas_y / self.cell_h) as usize;
        let col = if canvas_x <= crate::canvas_painting::LINE_NUMBER_WIDTH {
            0
        } else {
            ((canvas_x - crate::canvas_painting::LINE_NUMBER_WIDTH) / self.cell_w) as usize
        };
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let pos = buf.clamp_pos(meow_core::Position { line, col }, true);
        self.session.selection = meow_core::Selection::new(drag_start, pos);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(pos);
        }
        self.session.vim.mode = Mode::Visual;
        cx.notify();
    }

    /// Handle left-mouse-up: end any in-progress drag-selection.
    pub(crate) fn handle_mouse_up(
        &mut self,
        _event: &gpui::MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mouse_drag_start.is_some() {
            self.mouse_drag_start = None;
            cx.notify();
        }
    }
}
