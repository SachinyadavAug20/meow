//! Outline sidebar panel — zero-LSP symbol list for the active buffer.
//!
//! Reuses the pure-Rust [`meow_core::symbols::extract_symbols`] and
//! [`meow_core::breadcrumbs::find_enclosing_symbol`] so no LSP is required.
//! Rendered in the sidebar slot (Alt+O), hidden in Zen Mode.

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use meow_core::breadcrumbs::find_enclosing_symbol;
use meow_core::symbols::extract_symbols;
use meow_engine::workspace::Workspace;

use crate::theme::Theme;
use crate::tokens::{SIDEBAR_W, SPACE_SM, TEXT_CHROME};
use crate::view::EditorView;

/// Height of one outline row.
const OUTLINE_ROW_H: f32 = 22.0;
/// Header/filter input row height.
const OUTLINE_HEADER_H: f32 = 28.0;

/// Render the outline sidebar panel for the active buffer.
pub(crate) fn render_outline_panel(
    workspace: &Workspace,
    view: &EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let buf = match workspace.active_buffer() {
        Some(b) => b,
        None => return render_empty_outline(theme, "No file open"),
    };
    let text: String = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    let symbols = extract_symbols(&text, buf.language);
    let cursor_line = buf.cursor_position().line;
    let enclosing = find_enclosing_symbol(&text, buf.language, cursor_line);

    let query = view.outline_filter.to_lowercase();
    let filtered: Vec<_> = symbols
        .into_iter()
        .filter(|s| query.is_empty() || s.name.to_lowercase().contains(&query))
        .collect();

    let enclosing_name = enclosing.map(|e| e.name);
    let theme_clone = theme.clone();

    div()
        .w(px(SIDEBAR_W))
        .h_full()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_outline_header(
            cx,
            theme,
            &view.outline_filter,
            view.outline_filter_focused,
        ))
        .child(
            div()
                .id("outline-list")
                .w(px(SIDEBAR_W))
                .flex_shrink_0()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&view.outline_scroll)
                .when(filtered.is_empty(), |this| {
                    this.child(render_empty_outline(
                        theme,
                        if query.is_empty() {
                            "No symbols in current file"
                        } else {
                            "No matching symbols"
                        },
                    ))
                })
                .when(!filtered.is_empty(), |this| {
                    this.children(filtered.into_iter().map(|sym| {
                        let active = enclosing_name.as_ref() == Some(&sym.name);
                        render_outline_row(cx, &theme_clone, &sym, active, OUTLINE_ROW_H)
                    }))
                }),
        )
}

/// Outline header: compact inline filter input showing the active filter.
fn render_outline_header(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    filter: &str,
    focused: bool,
) -> Div {
    let border_color = if focused {
        theme.accent
    } else {
        theme.border_subtle
    };
    div()
        .h(px(OUTLINE_HEADER_H))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .px(px(SPACE_SM))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_b_1()
        .border_color(gpui::rgb(border_color))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.outline_filter_focused = true;
                mut_cx.notify();
            }),
        )
        .child(
            div()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("○"),
        )
        .child(
            div().flex_1().min_w_0().flex().items_center().child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child(if filter.is_empty() {
                        "Filter symbols…".to_string()
                    } else {
                        format!("/{}", filter)
                    }),
            ),
        )
}

/// Empty state shown when there are no symbols or no file is open.
fn render_empty_outline(theme: &Theme, message: &'static str) -> Div {
    div()
        .w_full()
        .h_full()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(message)
}

/// One outline row: kind tag | symbol name | right-aligned line number.
fn render_outline_row(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    sym: &meow_core::symbols::DocumentSymbol,
    active: bool,
    row_h: f32,
) -> Div {
    let line_label = format!("L{}", sym.line + 1);
    let tag = sym.kind.badge();
    let target_line = sym.line;

    let row = div()
        .h(px(row_h))
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_row()
        .items_center()
        .rounded_none()
        .cursor_pointer()
        .px(px(SPACE_SM))
        .text_size(px(TEXT_CHROME))
        .when(active, |this| {
            this.bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_l(px(2.0))
                .border_color(gpui::rgb(theme.accent))
        })
        .child(
            div()
                .w(px(22.0))
                .flex_shrink_0()
                .text_size(px(TEXT_CHROME))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(gpui::rgb(theme.accent))
                .child(tag),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(gpui::rgb(theme.fg_primary))
                .child(sym.name.clone()),
        )
        .child(
            div()
                .w(px(30.0))
                .flex_shrink_0()
                .flex()
                .justify_end()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(line_label),
        );

    row.on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, window, mut_cx| {
            this.outline_goto_line(target_line, window, mut_cx);
        }),
    )
}

impl EditorView {
    /// Jump to the outline symbol's line: push a jump entry, move the cursor,
    /// scroll the line into view, focus the editor, and stay in Normal mode.
    pub(crate) fn outline_goto_line(
        &mut self,
        line: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(buf) = self.session.workspace.active_buffer()
            && let Some(path) = buf.path.clone()
        {
            crate::view_nav_history::push_jump(self, &path, buf.cursor_position());
        }
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            let last = buf.line_count().saturating_sub(1);
            let target = line.min(last);
            buf.set_cursor_position(meow_core::Position {
                line: target,
                col: 0,
            });
            self.session.workspace.scroll_top = target.saturating_sub(3);
        }
        self.session.vim.mode = meow_core::Mode::Normal;
        window.focus(&self.focus_handle);
        cx.notify();
    }
}
