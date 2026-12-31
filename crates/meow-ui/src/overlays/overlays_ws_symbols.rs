//! Workspace-Wide Symbol Search sheet (`Ctrl+T`).
//!
//! Upper-centered Command Sheet of symbols across the entire workspace,
//! powered by [`meow_engine::workspace_symbols`].

use crate::view::view_nav_history::push_jump;
use crate::{
    focus_stack::{ModalKind, UiLayer},
    modal_row::modal_row,
    modal_shell::{modal_list, picker_count_badge, query_text_div, search_header},
    picker_shell::{modal_sheet, render_picker_footer, sheet_card},
    theme::Theme,
    tokens::PICKER_LIST_H,
    view::EditorView,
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
    /// Resolve workspace root with fallback to current working directory.
    pub(crate) fn ws_symbol_root(&self) -> std::path::PathBuf {
        self.session
            .workspace
            .root_dir
            .clone()
            .filter(|p| !p.as_os_str().is_empty())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default()
    }

    /// Open the Workspace Symbol sheet and kick off a background scan.
    pub(crate) fn open_ws_symbol_picker(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.ws_symbol_picker.open = true;
        self.ws_symbol_picker.query.clear();
        self.ws_symbol_picker.selected = 0;
        self.ws_symbol_picker.items.clear();
        self.ws_symbol_picker.loading = true;
        self.focus_stack.push(UiLayer::Modal(ModalKind::WsSymbols));
        cx.notify();

        let root = self.ws_symbol_root();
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

    /// Render the Workspace Symbol Command Sheet.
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
        let root = self.ws_symbol_root();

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
                let loc_div = div()
                    .w(px(160.0))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_right()
                    .text_size(px(11.0))
                    .text_color(if is_sel {
                        theme.accent_fg_muted()
                    } else {
                        gpui::rgb(theme.fg_muted)
                    })
                    .child(format!("{}:{}", sym.rel_path, sym.line + 1));
                let line = sym.line;
                let rel_path = sym.rel_path.clone();
                let row_root = root.clone();
                modal_row(theme, is_sel)
                    .id(("ws-symbol-row", i))
                    .child(badge_div)
                    .child(name_div)
                    .child(loc_div)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            let path = row_root.join(&rel_path);
                            push_jump(this, &path, Position { line, col: 0 });
                            this.open_file_at(path, line, 0, mut_cx);
                            this.ws_symbol_picker.open = false;
                            this.focus_stack
                                .remove(UiLayer::Modal(ModalKind::WsSymbols));
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    )
            })
            .collect();

        let match_count = filtered.len();
        let list_body = if rows.is_empty() {
            let empty_msg = if self.ws_symbol_picker.loading {
                "Scanning workspace…"
            } else {
                "No matching symbols"
            };
            div()
                .id("ws-symbols-list")
                .h(px(PICKER_LIST_H))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(empty_msg)
        } else {
            modal_list(rows)
                .id("ws-symbols-list")
                .overflow_y_scroll()
                .track_scroll(&self.ws_symbol_picker.scroll)
                .pb(px(4.0))
                .h(px(PICKER_LIST_H))
        };

        let card = sheet_card(theme, false)
            .child(search_header(
                theme,
                crate::modal_shell::leading_icon(crate::icons::code_icon(14.0, theme.accent)),
                query_text_div(theme, &self.ws_symbol_picker.query, "Workspace symbol…"),
                Some(picker_count_badge(
                    sel,
                    match_count,
                    "symbols",
                    theme.fg_muted,
                )),
            ))
            .child(list_body)
            .child(render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "jump"), ("Esc", "close")],
            ));

        modal_sheet(cx, card, theme, |this, cx| {
            this.ws_symbol_picker.open = false;
            this.focus_stack
                .remove(UiLayer::Modal(ModalKind::WsSymbols));
            cx.notify();
        })
    }

    /// Handle keyboard input while the Workspace Symbol sheet is open.
    pub(crate) fn handle_ws_symbol_picker_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                self.ws_symbol_picker.open = false;
                self.focus_stack
                    .remove(UiLayer::Modal(ModalKind::WsSymbols));
                cx.notify();
                true
            }
            "enter" => {
                let filtered = filter_workspace_symbols(
                    &self.ws_symbol_picker.items,
                    &self.ws_symbol_picker.query,
                    200,
                );
                if let Some(&sym) = filtered.get(self.ws_symbol_picker.selected) {
                    let line = sym.line;
                    let rel_path = sym.rel_path.clone();
                    let root = self.ws_symbol_root();
                    self.ws_symbol_picker.open = false;
                    self.focus_stack
                        .remove(UiLayer::Modal(ModalKind::WsSymbols));
                    cx.notify();
                    let path = root.join(&rel_path);
                    push_jump(self, &path, Position { line, col: 0 });
                    self.open_file_at(path, line, 0, cx);
                }
                true
            }
            "up" | "down" => {
                let n = filter_workspace_symbols(
                    &self.ws_symbol_picker.items,
                    &self.ws_symbol_picker.query,
                    200,
                )
                .len();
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
                if key == "backspace" {
                    self.ws_symbol_picker.query.pop();
                    self.ws_symbol_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if let Some(t) = crate::keymap_input::keystroke_printable_text(keystroke) {
                    let prev = self.ws_symbol_picker.query.len();
                    for ch in t.chars().filter(|c| !c.is_control()) {
                        self.ws_symbol_picker.query.push(ch);
                    }
                    if self.ws_symbol_picker.query.len() != prev {
                        self.ws_symbol_picker.selected = 0;
                        cx.notify();
                        return true;
                    }
                }
                false
            }
        }
    }
}
