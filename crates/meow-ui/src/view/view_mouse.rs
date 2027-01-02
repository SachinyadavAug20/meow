use crate::focus_stack::UiLayer;
use crate::view::CanvasHitBox;
use crate::view::view_mouse_math::{canvas_contains_pure, hit_test_coords_pure};
use gpui::{Context, MouseButton, Pixels, Point, Window};
use meow_core::Mode;
use std::time::Duration;

use crate::view::EditorView;

impl EditorView {
    /// Handle a left-mouse-down on the editor canvas: position the cursor,
    /// start a drag-selection, or select a word on double-click.
    ///
    /// Clicks outside the painted canvas (sidebar, tab bar, breadcrumbs, status
    /// bar, minimap) are ignored via [`hit_test_canvas`]. Clicking on the canvas
    /// also dismisses any open completion popup so the popup never stays stuck
    /// open after a canvas click.
    pub(crate) fn handle_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        // Clicking away dismisses an open tab context menu.
        if self.tab_context_menu.is_some() {
            self.tab_context_menu = None;
            self.focus_stack.remove(UiLayer::TabContextMenu);
            cx.notify();
        }
        let pos = event.position;
        if let Some((line, col)) = self.hit_test_secondary_canvas(pos) {
            self.session.completion_state.completion.dismiss();
            self.focus_secondary_pane();
            if let Some(idx) = self.split.secondary_buffer_idx
                && let Some(buf) = self.session.workspace.buffers.get_mut(idx)
            {
                let clamped = buf.clamp_pos(meow_core::Position { line, col }, true);
                buf.set_cursor_position(clamped);
            }
            self.session.vim.mode = Mode::Normal;
            self.dismiss_explorer_prompt(cx);
            cx.notify();
            return;
        }
        let Some((line, col)) = self.hit_test_canvas(pos) else {
            return;
        };
        // Dismiss any open completion popup on a canvas click.
        self.session.completion_state.completion.dismiss();
        // Clicking the code pane returns focus to the editor (away from Luna,
        // Git Commit, Runner, or stacked modals).
        self.focus_editor_pane();

        let Some(buf) = self.get_buffer() else {
            return;
        };
        // Alt+Click: toggle a secondary cursor at the clicked position without
        // disturbing the primary selection or starting a drag.
        if event.modifiers.alt {
            let pos = buf.clamp_pos(meow_core::Position { line, col }, true);
            self.session.multi_cursor_toggle_at(pos);
            cx.notify();
            return;
        }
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
            // Double-click word selection stays in Mode::Visual — do NOT reset
            // to Normal here. Only single-click (the else branch) resets mode.
        } else {
            self.session.selection = meow_core::Selection::caret(pos);
            self.mouse_drag_start = Some(pos);
            self.session.vim.mode = Mode::Normal;
        }
        self.last_click_time = Some(now);
        self.last_click_pos = Some(pos);
        // Dismiss any open explorer prompt on canvas click so Ctrl+W / Ctrl+T
        // can't leak into it.
        self.dismiss_explorer_prompt(cx);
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
        // Bottom drawer resizer drag: adjust `drawer_height` from the mouse
        // delta relative to the drag origin screen y. Dragging up increases
        // height; dragging down decreases it, clamped to [MIN, MAX].
        if self.runner.dragging_drawer {
            let mouse_y = event.position.y.to_f64() as f32;
            let new_h = (self.runner.drawer_drag_origin_h
                + (self.runner.drawer_drag_origin_y - mouse_y))
                .clamp(
                    crate::tokens::BOTTOM_DRAWER_MIN_H,
                    crate::tokens::BOTTOM_DRAWER_MAX_H,
                );
            self.runner.drawer_height = new_h;
            cx.notify();
            return;
        }
        // Split-pane resizer drag: adjust `split_ratio` from the mouse delta
        // relative to the resizer's screen x position.
        if let Some(origin_ratio) = self.workbench.split_drag_origin {
            if self.split.enabled {
                let sidebar_w = if self.session.workspace.sidebar_open {
                    crate::sidebar::SIDEBAR_WIDTH + 6.0
                } else {
                    0.0
                };
                let editor_w = (self.canvas_width - 44.0 - sidebar_w).max(80.0);
                let mouse_x = event.position.x.to_f64() as f32;
                let delta = (mouse_x - self.workbench.split_resizer_x) / editor_w;
                let new_ratio = (origin_ratio + delta).clamp(0.25, 0.75);
                self.split.set_split_ratio(new_ratio);
                cx.notify();
            }
            return;
        }
        let Some(drag_start) = self.mouse_drag_start else {
            return;
        };
        let pos = Point::new(event.position.x, event.position.y);
        let Some((line, col)) = self.hit_test_canvas(pos) else {
            return;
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
        if self.runner.dragging_drawer {
            self.runner.dragging_drawer = false;
            cx.notify();
        }
    }

    /// Shared hit-test helper: maps a screen position to `(line, col)` in buffer
    /// coordinates, or returns `None` when the position falls outside the
    /// painted canvas (sidebar, tab bar, breadcrumbs, status bar, minimap).
    ///
    /// Reads the canvas's *own* painted `(origin_x, origin_y, width, height,
    /// gutter_w)` from `canvas_hitbox` — never `window.bounds().origin.y` and
    /// never the stale hardcoded `canvas_origin_x` (0.0).
    fn hit_test_canvas(&self, pos: Point<Pixels>) -> Option<(usize, usize)> {
        let hb = self.canvas_hitbox.get();
        let px = pos.x.to_f64() as f32;
        let py = pos.y.to_f64() as f32;
        if !canvas_contains_pure(hb, px, py) {
            return None;
        }
        Some(self.hit_test_coords(hb, px, py))
    }

    fn hit_test_secondary_canvas(&self, pos: Point<Pixels>) -> Option<(usize, usize)> {
        if !self.split.enabled || self.luna_ui.luna_open {
            return None;
        }
        let hb = self.secondary_canvas_hitbox.get();
        let px = pos.x.to_f64() as f32;
        let py = pos.y.to_f64() as f32;
        if !canvas_contains_pure(hb, px, py) {
            return None;
        }
        Some(hit_test_coords_pure(
            hb,
            px,
            py,
            self.split.secondary_scroll_row,
            0,
            self.cell_w,
            self.cell_h,
        ))
    }

    /// Pure hit-test math: `(line, col)` for a point inside the canvas.
    ///
    /// Extracted as a standalone function so it can be unit-tested without a
    /// window: [`hit_test_coords_pure`].
    fn hit_test_coords(&self, hb: CanvasHitBox, px: f32, py: f32) -> (usize, usize) {
        hit_test_coords_pure(
            hb,
            px,
            py,
            self.session.workspace.scroll_top,
            self.scroll_left_effective(),
            self.cell_w,
            self.cell_h,
        )
    }

    /// Effective horizontal scroll: 0 when wrapping, else `scroll_left`.
    fn scroll_left_effective(&self) -> usize {
        if self.session.workspace.wrap {
            0
        } else {
            self.session.workspace.scroll_left
        }
    }
}
