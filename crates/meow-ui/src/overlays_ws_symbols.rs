//! Workspace-Wide Symbol Search sheet (`Ctrl+T`).
//!
//! Bottom-anchored Command Sheet of symbols across the entire workspace,
//! powered by the pure-Rust [`crate::workspace_symbols`] scanner in
//! `meow-engine`. Rows show a 2-char kind badge (accent), the symbol name
//! (fg_primary), and flush-right `{rel_path}:{line+1}` (fg_muted). Enter
//! calls [`EditorView::push_jump()`], opens `<root>/<rel_path>`, jumps to
//! `(line, 0)`, and closes the sheet.

use crate::{
    modal_row::modal_row,
    modal_shell::{modal_list, query_text_div, result_count_badge, search_header},
    picker_shell::{modal_sheet, render_picker_footer, sheet_card},
    theme::Theme,
    tokens::PICKER_LIST_H,
    view::EditorView,
    view_nav_history::push_jump,
};
use gpui::{
    Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, ScrollHandle,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};
use meow_core::Position;
use meow_engine::workspace_symbols::{
    WorkspaceSymbol, filter_workspace_symbols, scan_workspace_symbols_default,
};

/// Persistent state for the Workspace Symbol sheet, held on `EditorView`.
#[derive(Default)]
pub(crate) struct WsSymbolPickerState {
    pub(crate) open: bool,
    pub(crate) loading: bool,
    pub(crate) query: String,
    pub(crate) items: Vec<WorkspaceSymbol>,
    pub(crate) selected: usize,
    pub(crate) scroll: ScrollHandle,
}

impl EditorView {
    /// Open the Workspace Symbol sheet and kick off a background scan.
    pub(crate) fn open_ws_symbol_picker(&mut self, cx: &mut Context<Self>) {
        self.ws_symbol_picker.open = true;
        self.ws_symbol_picker.query.clear();
        self.ws_symbol_picker.selected = 0;
        self.ws_symbol_picker.items.clear();
        self.ws_symbol_picker.loading = true;
        cx.notify();

        let root = self.session.workspace.root_dir.clone().unwrap_or_default();
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_this, cx| {
            let symbols = cx
                .background_executor()
                .spawn(async move { scan_workspace_symbols_default(&root) })
                .await;
            if let Some(view) = weak.upgrade() {
                view.update(cx, |view, cx| {
                    view.ws_symbol_picker.items = symbols;
                    view.ws_symbol_picker.loading = false;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Render the bottom-anchored Workspace Symbol Command Sheet.
    pub(crate) fn render_ws_symbol_picker(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        if !self.ws_symbol_picker.open {
            return div();
        }

        let filtered = filter_workspace_symbols(
            &self.ws_symbol_picker.items,
            &self.ws_symbol_picker.query,
            200,
        );
        let sel = self
            .ws_symbol_picker
            .selected
            .min(filtered.len().saturating_sub(1));

        let rows: Vec<Stateful<Div>> = filtered
            .iter()
            .enumerate()
            .take(14)
            .map(|(i, &sym)| {
                let is_sel = i == sel;
                let badge_div = div()
                    .w(px(22.0))
                    .flex_shrink_0()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::rgb(theme.accent))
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
                let loc_div = div()
                    .w(px(120.0))
                    .flex_shrink_0()
                    .text_right()
                    .text_size(px(11.0))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(format!("{}:{}", sym.rel_path, sym.line + 1));
                let line = sym.line;
                let rel_path = sym.rel_path.clone();
                let root = self.session.workspace.root_dir.clone();
                modal_row(theme, is_sel)
                    .id(("ws-symbol-row", i))
                    .child(badge_div)
                    .child(name_div)
                    .child(loc_div)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            let Some(root) = root.clone() else {
                                return;
                            };
                            let path = root.join(&rel_path);
                            push_jump(this, &path, Position { line, col: 0 });
                            this.open_file_at(path, line, 0, mut_cx);
                            this.ws_symbol_picker.open = false;
                            mut_cx.notify();
                        }),
                    )
            })
            .collect();

        let match_count = filtered.len();
        let card = sheet_card(theme, false)
            .child(search_header(
                theme,
                crate::modal_shell::leading_icon(crate::icons::code_icon(14.0, theme.accent)),
                query_text_div(theme, &self.ws_symbol_picker.query, "Workspace symbol…"),
                Some(result_count_badge(
                    sel + 1,
                    &format!("/ {} symbols", match_count),
                    theme.fg_muted,
                )),
            ))
            .child(
                modal_list(rows)
                    .id("ws-symbols-list")
                    .overflow_y_scroll()
                    .track_scroll(&self.ws_symbol_picker.scroll)
                    .pb(px(4.0))
                    .h(px(PICKER_LIST_H)),
            )
            .child(render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "jump"), ("Esc", "close")],
            ));

        modal_sheet(cx, card, theme, |this, cx| {
            this.ws_symbol_picker.open = false;
            cx.notify();
        })
    }

    /// Handle keyboard input while the Workspace Symbol sheet is open.
    ///
    /// `↑`/`↓` navigate, `Enter` jumps to the selected symbol, `Esc` closes.
    /// Printable chars type into the filter query. Returns `true` when the
    /// key was consumed.
    pub(crate) fn handle_ws_symbol_picker_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "Escape" => {
                self.ws_symbol_picker.open = false;
                cx.notify();
                true
            }
            "Enter" => {
                let filtered = filter_workspace_symbols(
                    &self.ws_symbol_picker.items,
                    &self.ws_symbol_picker.query,
                    200,
                );
                if let Some(&sym) = filtered.get(self.ws_symbol_picker.selected) {
                    let line = sym.line;
                    let rel_path = sym.rel_path.clone();
                    let root = self.session.workspace.root_dir.clone();
                    self.ws_symbol_picker.open = false;
                    cx.notify();
                    if let Some(root) = root {
                        let path = root.join(&rel_path);
                        push_jump(self, &path, Position { line, col: 0 });
                        self.open_file_at(path, line, 0, cx);
                    }
                }
                true
            }
            "up" | "down" => {
                let n = self.ws_symbol_picker.items.len();
                if n == 0 {
                    return true;
                }
                let last = n.saturating_sub(1);
                match key {
                    "down" => {
                        self.ws_symbol_picker.selected =
                            (self.ws_symbol_picker.selected + 1).min(last)
                    }
                    "up" => {
                        self.ws_symbol_picker.selected =
                            self.ws_symbol_picker.selected.saturating_sub(1)
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                if key == "Backspace" {
                    self.ws_symbol_picker.query.pop();
                    self.ws_symbol_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if key.chars().count() == 1 && !key.starts_with(char::is_control) {
                    self.ws_symbol_picker.query.push_str(key);
                    self.ws_symbol_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                false
            }
        }
    }
}
