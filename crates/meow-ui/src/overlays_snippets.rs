//! Code snippet picker sheet (`Edit: Insert Snippet`).
//!
//! Bottom-anchored `picker_shell.rs` listing built-in + workspace snippets
//! for the active buffer's language. Inserting a snippet indents its body to
//! match the cursor line and applies it as a single undoable edit.

use crate::{
    focus_stack::{ModalKind, UiLayer},
    modal_row::modal_row,
    modal_shell::{modal_list, picker_count_badge, query_text_div, search_header},
    picker_shell::{modal_sheet, render_picker_footer, sheet_card},
    theme::Theme,
    tokens::{PICKER_LIST_H, TEXT_CHROME},
    view::EditorView,
};
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_core::snippets::{
    CodeSnippet, builtin_snippets_for, indent_snippet_body, load_workspace_snippets,
};

/// Persistent state for the snippet picker, held on `EditorView`.
#[derive(Default)]
pub(crate) struct SnippetPickerState {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) snippets: Vec<CodeSnippet>,
    pub(crate) selected: usize,
    pub(crate) scroll: ScrollHandle,
}

impl EditorView {
    /// Open the snippet picker for the active buffer's language.
    pub(crate) fn open_snippet_picker(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.snippet_picker.open = true;
        self.snippet_picker.query.clear();
        self.snippet_picker.selected = 0;
        self.focus_stack.push(UiLayer::Modal(ModalKind::Snippets));
        let language = self
            .session
            .workspace
            .active_buffer()
            .map(|b| b.language)
            .unwrap_or(meow_core::Language::PlainText);
        let mut snippets = builtin_snippets_for(language);
        if let Some(root) = self.session.workspace.root_dir.as_deref() {
            snippets.extend(load_workspace_snippets(root));
        }
        self.snippet_picker.snippets = snippets;
        cx.notify();
    }

    /// Render the bottom-anchored snippet picker sheet.
    pub(crate) fn render_snippet_picker(
        theme: &Theme,
        cx: &mut Context<Self>,
        query: &str,
        snippets: &[CodeSnippet],
        selected: usize,
        scroll: &ScrollHandle,
    ) -> Div {
        if query.is_empty() && snippets.is_empty() {
            return div();
        }

        let q = query.to_lowercase();
        let matches: Vec<usize> = snippets
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                q.is_empty()
                    || s.prefix.to_lowercase().contains(&q)
                    || s.label.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        let sel = selected.min(matches.len().saturating_sub(1));

        let rows: Vec<Stateful<Div>> = matches
            .iter()
            .enumerate()
            .take(14)
            .map(|(i, &si)| {
                let s = &snippets[si];
                let is_sel = i == sel;
                let label_color = if is_sel {
                    theme.accent_fg()
                } else {
                    theme.fg_primary
                };
                let prefix = s.prefix.clone();
                let label = s.label.clone();
                let body = s.body.clone();
                modal_row(theme, is_sel)
                    .id(("snippet-row", i))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(label_color))
                            .child(label),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(10.0))
                            .text_color(if is_sel {
                                theme.accent_fg_muted()
                            } else {
                                gpui::rgb(theme.fg_muted)
                            })
                            .child(format!("{{{prefix}}}")),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            // Get base indent from cursor line.
                            let base_indent = this
                                .session
                                .workspace
                                .active_buffer()
                                .and_then(|b| {
                                    let line = b.cursor_position().line;
                                    b.line_str(line).map(|l| {
                                        l.chars()
                                            .take_while(|c| *c == ' ' || *c == '\t')
                                            .collect::<String>()
                                    })
                                })
                                .unwrap_or_default();
                            let inserted = indent_snippet_body(&body, &base_indent);
                            // Insert as a single undoable edit at cursor.
                            if let Some(buf) = this.session.workspace.active_buffer_mut() {
                                buf.begin_transaction();
                                let pos = buf.cursor_position();
                                let char_idx = buf.pos_to_char(pos);
                                buf.rope.insert(char_idx, &inserted);
                                buf.dirty = true;
                                buf.revision += 1;
                                let end = char_idx + inserted.chars().count();
                                buf.set_cursor_position(buf.char_to_pos(end));
                                buf.commit_transaction();
                            }
                            this.snippet_picker.open = false;
                            mut_cx.notify();
                        }),
                    )
            })
            .collect();

        let match_count = matches.len();
        let card = sheet_card(theme, false)
            .child(search_header(
                theme,
                crate::modal_shell::leading_icon(crate::icons::code_icon(14.0, theme.accent)),
                query_text_div(theme, query, "Insert snippet…"),
                Some(picker_count_badge(
                    sel,
                    match_count,
                    "snippets",
                    theme.fg_muted,
                )),
            ))
            .child(
                modal_list(rows)
                    .id("snippet-list")
                    .overflow_y_scroll()
                    .track_scroll(scroll)
                    .pb(px(4.0))
                    .h(px(PICKER_LIST_H)),
            )
            .child(render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "insert"), ("Esc", "close")],
            ));

        modal_sheet(cx, card, theme, |this, cx| {
            this.snippet_picker.open = false;
            cx.notify();
        })
    }

    /// Handle keyboard input while the snippet picker is open.
    pub(crate) fn handle_snippet_picker_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                self.snippet_picker.open = false;
                cx.notify();
                true
            }
            "enter" => {
                let q = self.snippet_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .snippet_picker
                    .snippets
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| {
                        q.is_empty()
                            || s.prefix.to_lowercase().contains(&q)
                            || s.label.to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let Some(&si) = matches.get(self.snippet_picker.selected) {
                    let s = self.snippet_picker.snippets[si].clone();
                    let base_indent = self
                        .session
                        .workspace
                        .active_buffer()
                        .and_then(|b| {
                            let line = b.cursor_position().line;
                            b.line_str(line).map(|l| {
                                l.chars()
                                    .take_while(|c| *c == ' ' || *c == '\t')
                                    .collect::<String>()
                            })
                        })
                        .unwrap_or_default();
                    let inserted = indent_snippet_body(&s.body, &base_indent);
                    self.snippet_picker.open = false;
                    cx.notify();
                    if let Some(buf) = self.session.workspace.active_buffer_mut() {
                        buf.begin_transaction();
                        let pos = buf.cursor_position();
                        let char_idx = buf.pos_to_char(pos);
                        buf.rope.insert(char_idx, &inserted);
                        buf.dirty = true;
                        buf.revision += 1;
                        let end = char_idx + inserted.chars().count();
                        buf.set_cursor_position(buf.char_to_pos(end));
                        buf.commit_transaction();
                    }
                }
                true
            }
            "up" | "down" => {
                let q = self.snippet_picker.query.to_lowercase();
                let matches: Vec<usize> = self
                    .snippet_picker
                    .snippets
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| {
                        q.is_empty()
                            || s.prefix.to_lowercase().contains(&q)
                            || s.label.to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                let n = matches.len();
                if n == 0 {
                    return true;
                }
                let last = n.saturating_sub(1);
                match key {
                    "down" => {
                        self.snippet_picker.selected = (self.snippet_picker.selected + 1).min(last)
                    }
                    "up" => {
                        self.snippet_picker.selected =
                            self.snippet_picker.selected.saturating_sub(1)
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                if key == "backspace" {
                    self.snippet_picker.query.pop();
                    self.snippet_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if key.chars().count() == 1 && !key.starts_with(char::is_control) {
                    self.snippet_picker.query.push_str(key);
                    self.snippet_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                false
            }
        }
    }
}
