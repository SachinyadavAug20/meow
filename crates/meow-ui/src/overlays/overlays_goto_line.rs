//! Fast Go-to-Line / Column modal (Alt+G).
//!
//! Accepts `line` or `line:col` (1-indexed), clamps to buffer bounds, and shows
//! a live one-line preview of the target line as you type. Enter jumps to the
//! target; Esc closes cleanly. All surfaces sharp on the 0px grid.

use gpui::{Background, Context, Div, ParentElement, Styled, div, px};
use meow_core::Position;

use crate::focus_stack::{ModalKind, UiLayer};
use crate::picker_shell::modal_sheet;
use crate::theme::Theme;
use crate::tokens::{MODAL_ROW_H, SPACE_SM, TEXT_CHROME};
use crate::view::EditorView;

/// Render the go-to-line modal sheet.
pub(crate) fn render_goto_line_modal(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    let input = view.goto_line_input.as_deref().unwrap_or("");
    let (.., preview, valid) = parse_goto_input(input, view);

    let hint = if input.is_empty() {
        "Type a line number (e.g. 42 or 42:10). Enter jumps, Esc closes."
    } else if !valid {
        "Out of range — will be clamped to the buffer bounds."
    } else {
        "Enter jumps to the line · Esc closes"
    };

    let viewport_w = view.viewport_w;
    let viewport_h = view.viewport_h;
    let card = modal_card(
        theme,
        viewport_w,
        viewport_h,
        div()
            .flex()
            .flex_col()
            .gap(px(SPACE_SM))
            .px(px(12.0))
            .py(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_SM))
                    .child(":")
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .text_size(px(13.0))
                            .text_color(gpui::rgb(if input.is_empty() {
                                theme.fg_muted
                            } else {
                                theme.foreground
                            }))
                            .child(if input.is_empty() {
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .w(px(2.0))
                                            .h(px(14.0))
                                            .flex_shrink_0()
                                            .rounded_none()
                                            .bg(Background::from(gpui::rgb(theme.accent))),
                                    )
                                    .child("Line number…")
                            } else {
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(2.0))
                                    .child(input.to_string())
                                    .child(
                                        div()
                                            .w(px(2.0))
                                            .h(px(14.0))
                                            .flex_shrink_0()
                                            .rounded_none()
                                            .bg(Background::from(gpui::rgb(theme.accent))),
                                    )
                            }),
                    ),
            )
            .child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(if valid {
                        theme.fg_primary
                    } else {
                        theme.fg_muted
                    }))
                    .child(preview),
            )
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(hint),
            ),
    );
    modal_sheet(cx, card, theme, |this, cx| {
        this.close_goto_line(cx);
    })
}

fn modal_card(theme: &Theme, viewport_w: f32, viewport_h: f32, content: Div) -> Div {
    let (w, h) = crate::responsive::clamp_modal_size(viewport_w, viewport_h, 420.0, 260.0, 16.0);
    div()
        .w(px(w))
        .max_w(gpui::relative(0.85))
        .max_h(px(h))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .min_h_0()
        .child(
            div()
                .h(px(MODAL_ROW_H * 2.0))
                .flex()
                .items_center()
                .px(px(SPACE_SM))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .text_size(px(TEXT_CHROME))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child("Go to Line / Column"),
        )
        .child(content)
        .child(
            div()
                .h(px(26.0))
                .flex()
                .items_center()
                .px(px(SPACE_SM))
                .border_t_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("↵ jump · Esc close"),
        )
}

impl EditorView {
    /// Open the Go-to-Line modal.
    pub(crate) fn open_goto_line(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.goto_line_input = Some(String::new());
        self.session.vim.mode = meow_core::Mode::Normal;
        self.focus_stack.push(UiLayer::Modal(ModalKind::GotoLine));
        cx.notify();
    }

    /// Close the Go-to-Line modal.
    pub(crate) fn close_goto_line(&mut self, cx: &mut Context<Self>) {
        self.goto_line_input = None;
        self.focus_stack.remove(UiLayer::Modal(ModalKind::GotoLine));
        cx.notify();
    }

    /// Handle a keystroke while the Go-to-Line modal is open. Returns `true`
    /// when the keystroke was consumed.
    pub(crate) fn handle_goto_line_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "enter" => {
                self.goto_line_apply(cx);
                true
            }
            "escape" => {
                self.close_goto_line(cx);
                true
            }
            "backspace" => {
                self.goto_line_input.as_mut().unwrap().pop();
                cx.notify();
                true
            }
            "space" => {
                // Ignore spaces in the input.
                true
            }
            _ => {
                if let Some(t) = crate::keymap_input::keystroke_printable_text(keystroke) {
                    let mut changed = false;
                    for ch in t.chars().filter(|c| c.is_ascii_digit() || *c == ':') {
                        if let Some(buf) = self.goto_line_input.as_mut() {
                            buf.push(ch);
                            changed = true;
                        }
                    }
                    if changed {
                        cx.notify();
                    }
                }
                true
            }
        }
    }

    /// Apply the go-to-line input: push a jump, move the cursor, scroll into
    /// view, focus the editor, close the modal.
    pub(crate) fn goto_line_apply(&mut self, cx: &mut Context<Self>) {
        let input = self.goto_line_input.as_deref().unwrap_or("").trim();
        if input.is_empty() {
            self.close_goto_line(cx);
            return;
        }
        let Some(buf) = self.session.workspace.active_buffer() else {
            self.close_goto_line(cx);
            return;
        };
        let line_count = buf.line_count();

        // Parse "line" or "line:col" (1-indexed).
        let (line, col) = if let Some((l, c)) = input.split_once(':') {
            let line = l.parse::<usize>().unwrap_or(1);
            let col = c.parse::<usize>().unwrap_or(1);
            (line, col)
        } else {
            (input.parse::<usize>().unwrap_or(1), 1)
        };

        // Clamp to buffer bounds (1-indexed).
        let target_line = line.clamp(1, line_count).saturating_sub(1); // 0-based
        let line_len = buf.line_len(target_line).unwrap_or(0);
        let target_col = col.clamp(1, line_len.max(1)).saturating_sub(1); // 0-based col

        if let Some(path) = buf.path.clone() {
            crate::view::view_nav_history::push_jump(self, &path, buf.cursor_position());
        }
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.set_cursor_position(Position {
                line: target_line,
                col: target_col,
            });
            self.session.workspace.scroll_top = target_line.saturating_sub(2);
        }
        self.session.vim.mode = meow_core::Mode::Normal;
        self.close_goto_line(cx);
        cx.notify();
    }
}

/// Parse the go-to-line input into `(line, col, preview_text, valid)`.
///
/// `preview_text` shows `L{line}: {line text}`. `valid` is false when the line
/// is out of range (it will be clamped on jump).
fn parse_goto_input(input: &str, view: &EditorView) -> (usize, usize, String, bool) {
    let buf = view.session.workspace.active_buffer();
    let line_count = buf.map(|b| b.line_count()).unwrap_or(1);

    let (line, col) = if let Some((l, c)) = input.split_once(':') {
        (
            l.parse::<usize>().unwrap_or(0),
            c.parse::<usize>().unwrap_or(0),
        )
    } else {
        (input.parse::<usize>().unwrap_or(0), 0)
    };

    let clamped_line = line.clamp(1, line_count);
    let preview = buf
        .and_then(|b| b.line_str(clamped_line.saturating_sub(1)))
        .map(|t| {
            if t.trim().is_empty() {
                format!("L{}: (empty line)", clamped_line)
            } else {
                format!("L{}: {}", clamped_line, t.trim())
            }
        })
        .unwrap_or_else(|| format!("L{}", clamped_line));

    let line_len = buf
        .and_then(|b| b.line_len(clamped_line.saturating_sub(1)))
        .unwrap_or(0);
    let valid = line >= 1 && line <= line_count && (col == 0 || col <= line_len);
    (clamped_line, col, preview, valid)
}
