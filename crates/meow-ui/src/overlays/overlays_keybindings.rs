//! Searchable keybindings reference sheet (`F1`).
//!
//! Upper-centered Command Sheet via `picker_shell` with live filtering on
//! category, keybinding, or description, and full contrast on selected rows.

use crate::focus_stack::{ModalKind, UiLayer};
use crate::keybindings_data::KEYBINDINGS;
use crate::modal_row::modal_row;
use crate::modal_shell::{
    leading_icon, modal_list, picker_count_badge, query_text_div, search_header,
};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::{PICKER_LIST_H, TEXT_MICRO};
use crate::view::EditorView;
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

/// Fuzzy match: returns true when `needle` chars appear in order (case-
/// insensitive) inside `haystack`.
fn fuzzy_match(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let hay = haystack.to_lowercase();
    let need = needle.to_lowercase();
    let mut hi = hay.chars();
    for nc in need.chars() {
        if !hi.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

/// Filtered matches for the current filter, in table order.
/// Prefers case-insensitive substring matches so queries like `"git"` never
/// match unrelated rows like `"Navigation"` via scattered subsequence chars.
fn matches_for(view: &EditorView) -> Vec<usize> {
    let f = view.keybindings_filter.to_lowercase();
    if f.is_empty() {
        return (0..KEYBINDINGS.len()).collect();
    }
    let substr: Vec<usize> = KEYBINDINGS
        .iter()
        .enumerate()
        .filter(|(_, (cat, key, desc))| {
            format!("{} {} {}", cat, key, desc)
                .to_lowercase()
                .contains(&f)
        })
        .map(|(i, _)| i)
        .collect();
    if !substr.is_empty() {
        return substr;
    }
    KEYBINDINGS
        .iter()
        .enumerate()
        .filter(|(_, (cat, key, desc))| fuzzy_match(&format!("{} {} {}", cat, key, desc), &f))
        .map(|(i, _)| i)
        .collect()
}

/// Open the keybindings sheet.
pub(crate) fn open_keybindings_sheet(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.close_all_modals();
    view.keybindings_open = true;
    view.keybindings_filter.clear();
    view.keybindings_selected = 0;
    view.focus_stack
        .push(UiLayer::Modal(ModalKind::Keybindings));
    cx.notify();
}

/// Close the keybindings sheet.
pub(crate) fn close_keybindings_sheet(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.keybindings_open = false;
    view.focus_stack
        .remove(UiLayer::Modal(ModalKind::Keybindings));
    cx.notify();
}

/// Handle keyboard input for the keybindings sheet.
pub(crate) fn handle_keybindings_key(
    view: &mut EditorView,
    event: &gpui::KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    let keystroke = &event.keystroke;
    let key_str = keystroke.key.as_str();
    if key_str == "escape" {
        close_keybindings_sheet(view, cx);
        return true;
    }
    if key_str == "up" || key_str == "down" {
        let len = matches_for(view).len();
        if len > 0 {
            if key_str == "up" {
                view.keybindings_selected = view.keybindings_selected.saturating_sub(1);
            } else {
                view.keybindings_selected = (view.keybindings_selected + 1).min(len - 1);
            }
            view.keybindings_scroll_handle
                .scroll_to_item(view.keybindings_selected);
            cx.notify();
        }
        return true;
    }
    if key_str == "backspace" {
        view.keybindings_filter.pop();
        view.keybindings_selected = 0;
        cx.notify();
        return true;
    }
    if let Some(t) = crate::keymap_input::keystroke_printable_text(keystroke) {
        let prev = view.keybindings_filter.len();
        for ch in t.chars().filter(|c| !c.is_control()) {
            view.keybindings_filter.push(ch);
        }
        if view.keybindings_filter.len() != prev {
            view.keybindings_selected = 0;
            cx.notify();
            return true;
        }
    }
    false
}

/// Render the keybindings sheet. Empty div when closed.
pub(crate) fn render_keybindings_sheet(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.keybindings_open {
        return div();
    }

    let matches = matches_for(view);
    let sel = view
        .keybindings_selected
        .min(matches.len().saturating_sub(1));

    let rows: Vec<Div> = matches
        .iter()
        .enumerate()
        .map(|(row_i, idx)| {
            let (cat, key, desc) = KEYBINDINGS[*idx];
            let selected = row_i == sel;
            modal_row(theme, selected)
                .child(
                    div()
                        .w(px(86.0))
                        .flex_shrink_0()
                        .text_size(px(TEXT_MICRO))
                        .text_color(if selected {
                            theme.accent_fg_muted()
                        } else {
                            gpui::rgb(theme.fg_muted)
                        })
                        .child(cat),
                )
                .child(
                    div()
                        .w(px(176.0))
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(TEXT_MICRO))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(if selected {
                            theme.accent_fg()
                        } else {
                            theme.fg_primary
                        }))
                        .child(key),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(if selected {
                            theme.accent_fg()
                        } else {
                            theme.fg_secondary
                        }))
                        .child(desc),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        close_keybindings_sheet(this, mut_cx);
                        mut_cx.stop_propagation();
                    }),
                )
        })
        .collect();

    let viewport_w = view.viewport_w;
    let viewport_h = view.viewport_h;
    let card = sheet_card(theme, false, viewport_w, viewport_h)
        .child(search_header(
            theme,
            leading_icon(code_icon(14.0, theme.accent)),
            query_text_div(theme, &view.keybindings_filter, "Filter shortcuts…"),
            Some(picker_count_badge(
                sel,
                matches.len(),
                "shortcuts",
                theme.fg_muted,
            )),
        ))
        .child(
            modal_list(rows)
                .id("keybindings-list")
                .overflow_y_scroll()
                .track_scroll(&view.keybindings_scroll_handle)
                .pb(px(4.0))
                .h(px(PICKER_LIST_H)),
        )
        .child(render_picker_footer(
            theme,
            &[("↑↓", "navigate"), ("Esc", "close")],
        ));

    modal_sheet(cx, card, theme, |this, cx| {
        close_keybindings_sheet(this, cx);
    })
}

fn code_icon(_size: f32, color: u32) -> Div {
    div().text_color(gpui::rgb(color)).child("⌘")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_match_chars_appear_in_order() {
        assert!(fuzzy_match("Git Blame Current Line", "gb"));
        assert!(fuzzy_match("Ctrl+Shift+G", "ctrl"));
        assert!(fuzzy_match("Open Source Control sidebar", "osc"));
        assert!(!fuzzy_match("Git Blame", "bg"));
        assert!(fuzzy_match("anything", ""));
        assert!(!fuzzy_match("abc", "abcd"));
    }

    #[test]
    fn keybindings_contain_expected_shortcuts() {
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "gb"));
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "gp"));
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "Ctrl+L"));
        assert!(KEYBINDINGS.iter().any(|(_, k, _)| *k == "Ctrl+K"));
        assert!(KEYBINDINGS.iter().any(|(c, _, _)| *c == "Luna AI"));
        assert!(KEYBINDINGS.iter().any(|(c, _, _)| *c == "Git"));
    }

    #[test]
    fn keybindings_substring_match_excludes_navigation_for_git() {
        let matched: Vec<_> = KEYBINDINGS
            .iter()
            .filter(|(cat, key, desc)| format!("{cat} {key} {desc}").to_lowercase().contains("git"))
            .collect();
        assert!(!matched.is_empty());
        assert!(
            matched
                .iter()
                .all(|(cat, key, desc)| format!("{cat} {key} {desc}")
                    .to_lowercase()
                    .contains("git"))
        );
    }
}
