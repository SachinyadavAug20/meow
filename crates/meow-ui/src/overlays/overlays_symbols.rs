//! Go-to-Symbol sheet: bottom-anchored Command Sheet of document symbols.
//!
//! Zero-LSP, instant pure-Rust symbol extraction (see [`meow_core::symbols`]),
//! wired into Meow's signature bottom-anchored Command Sheet (`picker_shell.rs`)
//! with fuzzy substring search, a kind badge, line number, and instant cursor jump.

use crate::modal_row::modal_row;
use crate::modal_shell::{
    leading_icon, modal_list, picker_count_badge, query_text_div, search_header,
};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::PICKER_LIST_H;
use crate::view::EditorView;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, ScrollHandle,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};
use meow_core::DocumentSymbol;
use meow_core::list_nav::move_selection_wrap;
/// Simple case-insensitive fuzzy filter over symbol names.
fn filter_symbols(query: &str, items: &[DocumentSymbol]) -> Vec<usize> {
    let q = query.to_lowercase();
    items
        .iter()
        .enumerate()
        .filter(|(_, s)| q.is_empty() || s.name.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

/// Render the bottom-anchored Go-to-Symbol Command Sheet.
///
/// Rows show the 2-char kind badge (accent), the symbol name (fg_primary),
/// and a flush-right `Ln N` (fg_muted). Enter jumps the cursor to the symbol's
/// line and closes; Esc closes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_symbol_sheet(
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    query: &str,
    items: &[DocumentSymbol],
    selected: usize,
    scroll_handle: &ScrollHandle,
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    let matches = filter_symbols(query, items);
    let sel = selected.min(matches.len().saturating_sub(1));

    let rows: Vec<Stateful<Div>> = matches
        .iter()
        .enumerate()
        .take(14)
        .map(|(i, &item_idx)| {
            let sym = &items[item_idx];
            let is_sel = i == sel;
            let badge_div = div()
                .w(px(22.0))
                .flex_shrink_0()
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(if is_sel {
                    theme.accent_fg()
                } else {
                    theme.accent
                }))
                .child(sym.kind.badge().to_string());
            let name_div = div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .text_color(gpui::rgb(if is_sel {
                    theme.accent_fg()
                } else {
                    theme.fg_primary
                }))
                .child(sym.name.clone());
            let line_div = div()
                .w(px(44.0))
                .flex_shrink_0()
                .text_right()
                .text_size(px(11.0))
                .text_color(if is_sel {
                    theme.accent_fg_muted()
                } else {
                    gpui::rgb(theme.fg_muted)
                })
                .child(format!("Ln {}", sym.line + 1));
            let line = items[item_idx].line;
            modal_row(theme, is_sel)
                .id(("symbol-row", i))
                .child(badge_div)
                .child(name_div)
                .child(line_div)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |_this, _event, _window, mut_cx| {
                        _this.jump_to_symbol_line(line, mut_cx);
                        mut_cx.stop_propagation();
                    }),
                )
        })
        .collect();

    let match_count = matches.len();
    let card = sheet_card(theme, false, viewport_w, viewport_h)
        .child(search_header(
            theme,
            leading_icon(crate::icons::code_icon(14.0, theme.accent)),
            query_text_div(theme, query, "Type a symbol…"),
            Some(picker_count_badge(
                sel,
                match_count,
                "symbols",
                theme.fg_muted,
            )),
        ))
        .child(
            modal_list(rows)
                .id("symbols-list")
                .overflow_y_scroll()
                .track_scroll(scroll_handle)
                .pb(px(4.0))
                .h(px(PICKER_LIST_H)),
        )
        .child(render_picker_footer(
            theme,
            &[("↑↓", "navigate"), ("↵", "jump"), ("Esc", "close")],
        ));

    modal_sheet(cx, card, theme, |this, cx| {
        this.symbol_picker.open = false;
        cx.notify();
    })
}

/// Persistent state for the Go-to-Symbol sheet, held on `EditorView`.
#[derive(Default)]
pub(crate) struct SymbolPickerState {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) items: Vec<DocumentSymbol>,
    pub(crate) selected: usize,
    pub(crate) scroll: ScrollHandle,
}

impl EditorView {
    /// Jump the cursor to `line` (0-based), close the symbol sheet, and focus
    /// the editor so typing resumes in the buffer.
    pub(crate) fn jump_to_symbol_line(&mut self, line: usize, cx: &mut Context<Self>) {
        self.symbol_picker.open = false;
        cx.notify();
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            let last = buf.line_count().saturating_sub(1);
            let target = line.min(last);
            buf.set_cursor_position(meow_core::Position {
                line: target,
                col: 0,
            });
            self.session.workspace.scroll_top = target.saturating_sub(2);
            self.session.vim.mode = meow_core::Mode::Normal;
        }
        cx.notify();
    }

    /// Handle keyboard input while the Go-to-Symbol sheet is open.
    ///
    /// `↑`/`↓`/`Ctrl+N`/`Ctrl+P` navigate, `Enter` jumps to the selected
    /// symbol, `Esc` closes. Returns `true` when the key was consumed.
    pub(crate) fn handle_symbol_sheet_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        let ctrl = keystroke.modifiers.control;
        // Filtered list of visible items — navigation clamps to this, not the
        // full unfiltered items list, so filtering then pressing ↓ never lands
        // past the end of what's shown.
        let visible = filter_visible(&self.symbol_picker.query, &self.symbol_picker.items);
        let n = visible.len();
        match key {
            "escape" => {
                self.symbol_picker.open = false;
                cx.notify();
                true
            }
            "enter" => {
                if n > 0 {
                    // Clamp selected to the filtered list length.
                    let sel = self.symbol_picker.selected.min(n - 1);
                    if let Some(&item_idx) = visible.get(sel) {
                        let line = self.symbol_picker.items[item_idx].line;
                        self.jump_to_symbol_line(line, cx);
                    }
                }
                true
            }
            "up" | "down" if !ctrl => {
                if n == 0 {
                    return true;
                }
                match key {
                    "down" => {
                        self.symbol_picker.selected =
                            move_selection_wrap(self.symbol_picker.selected, n, 1);
                    }
                    "up" => {
                        self.symbol_picker.selected =
                            move_selection_wrap(self.symbol_picker.selected, n, -1);
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            "n" | "p" if ctrl => {
                if n == 0 {
                    return true;
                }
                match key {
                    "n" => {
                        self.symbol_picker.selected =
                            move_selection_wrap(self.symbol_picker.selected, n, 1);
                    }
                    "p" => {
                        self.symbol_picker.selected =
                            move_selection_wrap(self.symbol_picker.selected, n, -1);
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                // Type into the filter query (printable chars / backspace).
                if key == "backspace" {
                    self.symbol_picker.query.pop();
                    self.symbol_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if let Some(t) = crate::keymap_input::keystroke_printable_text(keystroke) {
                    let prev = self.symbol_picker.query.len();
                    for ch in t.chars().filter(|c| !c.is_control()) {
                        self.symbol_picker.query.push(ch);
                    }
                    if self.symbol_picker.query.len() != prev {
                        self.symbol_picker.selected = 0;
                        cx.notify();
                        return true;
                    }
                }
                false
            }
        }
    }
}

/// Return the indices of `items` matching `query`, in document order.
fn filter_visible(query: &str, items: &[DocumentSymbol]) -> Vec<usize> {
    let q = query.to_lowercase();
    items
        .iter()
        .enumerate()
        .filter(|(_, s)| q.is_empty() || s.name.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}
