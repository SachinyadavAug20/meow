//! Searchable keybindings reference sheet (`F1`).
//!
//! A crisp, filterable cheat sheet of every Meow shortcut grouped by category.
//! Rendered bottom-anchored via `picker_shell` with live filtering on category,
//! keybinding, or description.

use crate::modal_row::modal_row;
use crate::modal_shell::{
    leading_icon, modal_list, query_text_div, result_count_badge, search_header,
};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::{PICKER_LIST_H, TEXT_MICRO};
use crate::view::EditorView;
use gpui::{Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

/// One shortcut entry: `(category, keybinding, description)`.
type Keybind = (&'static str, &'static str, &'static str);

/// All Meow V1–V3.5 shortcuts, grouped by category.
const KEYBINDINGS: &[Keybind] = &[
    // --- Navigation ---
    ("Navigation", "Ctrl+P", "Quick Open / fuzzy file finder"),
    ("Navigation", "Ctrl+Shift+O", "Go to Symbol in File"),
    (
        "Navigation",
        "Ctrl+Tab / Ctrl+Shift+Tab",
        "Next / previous buffer tab",
    ),
    (
        "Navigation",
        "Ctrl+Shift+T",
        "Reopen most recently closed tab",
    ),
    ("Navigation", "Ctrl+T", "Go to Symbol in Workspace"),
    ("Navigation", "Alt+1..9", "Switch to tab 1..9"),
    ("Navigation", "gd", "Go to Definition"),
    ("Navigation", "Ctrl+O / Ctrl+I", "Jump list back / forward"),
    ("Navigation", "m<a-z> / '<a-z>", "Set / jump to buffer mark"),
    ("Navigation", "gb / gp", "Git blame line / preview hunk"),
    // --- Editing ---
    ("Editing", "Ctrl+/", "Toggle line comment (language-aware)"),
    (
        "Editing",
        "gcc / gc",
        "Comment current line / range (Visual)",
    ),
    ("Editing", "Ctrl+D", "Duplicate line / cursor down"),
    ("Editing", "Alt+Up / Alt+Down", "Move line up / down"),
    ("Editing", "Shift+Alt+Down", "Duplicate line down"),
    ("Editing", ":sort", "Sort selected lines lexicographically"),
    ("Editing", "Ctrl+H", "Find & Replace overlay"),
    (
        "Editing",
        "za / zc / zo / zM / zR",
        "Fold toggle / close / open / all / all-open",
    ),
    // --- Search ---
    ("Search", "Ctrl+Shift+F", "Live Grep"),
    ("Search", "Ctrl+Shift+H", "Replace in Workspace"),
    ("Search", "K", "LSP hover documentation"),
    ("Search", "]d / [d", "Next / previous diagnostic"),
    ("Search", "]c / [c", "Next / previous git hunk"),
    ("Search", "grn", "LSP symbol rename"),
    // --- Git ---
    ("Git", "Ctrl+Shift+G", "Open Source Control sidebar"),
    ("Git", "gb", "Blame current line (status bar)"),
    ("Git", "gp", "Preview inline hunk diff popover"),
    // --- LSP ---
    ("LSP", "gd", "Go to Definition"),
    ("LSP", "K", "Hover documentation"),
    ("LSP", "]d / [d", "Diagnostics navigation"),
    ("LSP", "grn", "Symbol rename"),
    // --- Luna AI ---
    ("Luna AI", "Ctrl+L", "Toggle AI dock"),
    ("Luna AI", "Ctrl+K", "Inline edit selection"),
    ("Luna AI", "Ctrl+Enter", "Accept pending diff"),
    ("Luna AI", "/clear", "Start a new Luna session"),
    ("Luna AI", "/compact", "Fold older conversation messages"),
    ("Luna AI", "/fix", "Fix active diagnostics in this file"),
    ("Luna AI", "/review", "Review workspace diff with Luna"),
    (
        "Luna AI",
        "/test",
        "Run `cargo test --lib` in Command Runner",
    ),
    (
        "Luna AI",
        "@file",
        "Fuzzy file-mention picker (context pill)",
    ),
    // --- Panels ---
    ("Panels", "Ctrl+`", "Toggle Command Runner drawer"),
    ("Panels", "Ctrl+Shift+M", "Toggle Problems panel"),
    ("Panels", "Ctrl+F", "Toggle Explorer sidebar"),
    ("Panels", "Ctrl+\\", "Toggle vertical split"),
    ("Panels", "F1", "This keybindings sheet"),
];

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
        let found = hi.any(|hc| hc == nc);
        if !found {
            return false;
        }
    }
    true
}

/// Filtered matches for the current filter, in table order.
fn matches_for(view: &EditorView) -> Vec<usize> {
    let f = view.keybindings_filter.to_lowercase();
    KEYBINDINGS
        .iter()
        .enumerate()
        .filter(|(_, (cat, key, desc))| {
            let hay = format!("{} {} {}", cat, key, desc);
            fuzzy_match(&hay, &f)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Open the keybindings sheet.
pub(crate) fn open_keybindings_sheet(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.keybindings_open = true;
    view.keybindings_filter.clear();
    cx.notify();
}

/// Close the keybindings sheet.
pub(crate) fn close_keybindings_sheet(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.keybindings_open = false;
    cx.notify();
}

/// Handle keyboard input for the keybindings sheet. Returns `true` when
/// consumed.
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
    // Up/Down navigate the filtered list.
    if key_str == "up" || key_str == "down" {
        let len = matches_for(view).len();
        if len > 0 {
            if key_str == "up" {
                view.keybindings_selected = view.keybindings_selected.saturating_sub(1);
            } else {
                view.keybindings_selected = (view.keybindings_selected + 1).min(len - 1);
            }
            cx.notify();
        }
        return true;
    }
    if key_str.len() == 1 {
        let ch = key_str.chars().next().unwrap();
        if ch.is_ascii_alphanumeric() || ch == ' ' {
            view.keybindings_filter.push(ch);
            cx.notify();
            return true;
        }
    }
    if key_str == "backspace" {
        view.keybindings_filter.pop();
        cx.notify();
        return true;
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
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(cat),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_size(px(TEXT_MICRO))
                        .text_color(if selected {
                            gpui::rgb(theme.accent_fg())
                        } else {
                            gpui::rgb(theme.fg_primary)
                        })
                        .child(key),
                )
                .child(
                    div()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(desc),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        close_keybindings_sheet(this, mut_cx);
                    }),
                )
        })
        .collect();

    let card = sheet_card(theme, false)
        .child(search_header(
            theme,
            leading_icon(code_icon(14.0, theme.accent)),
            query_text_div(theme, &view.keybindings_filter, "Filter shortcuts…"),
            Some(result_count_badge(
                sel + 1,
                &format!("/ {} shortcuts", matches.len()),
                theme.fg_muted,
            )),
        ))
        .child(
            modal_list(rows)
                .id("keybindings-list")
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

fn code_icon(_size: f32, _color: u32) -> Div {
    div().child("⌘")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_match_chars_appear_in_order() {
        assert!(fuzzy_match("Git Blame Current Line", "gb"));
        assert!(fuzzy_match("Ctrl+Shift+G", "ctrl"));
        assert!(fuzzy_match("Open Source Control sidebar", "osc"));
        assert!(!fuzzy_match("Git Blame", "bg")); // out of order
        assert!(fuzzy_match("anything", "")); // empty needle matches
        assert!(!fuzzy_match("abc", "abcd")); // needle longer than haystack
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
}
