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
use crate::overlays::keybindings_match::matches_for;
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::{PICKER_LIST_H, SPACE_MD, TEXT_CHROME, TEXT_MICRO};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_core::list_nav::move_selection_wrap;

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
                view.keybindings_selected = move_selection_wrap(view.keybindings_selected, len, -1);
            } else {
                view.keybindings_selected = move_selection_wrap(view.keybindings_selected, len, 1);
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

    /// Whether the given key is overridden by a user binding.
    fn is_overridden(view: &EditorView, key: &str) -> bool {
        view.keymap_ui.user_keymaps.iter().any(|b| b.key == key)
    }

    /// Whether the given key is part of a user-keymap conflict.
    fn is_conflicted(view: &EditorView, key: &str) -> bool {
        view.keymap_ui
            .keymap_conflicts
            .iter()
            .any(|(_, k)| k == key)
    }

    let rows: Vec<Div> = matches
        .iter()
        .enumerate()
        .map(|(row_i, idx)| {
            let (cat, key, desc) = KEYBINDINGS[*idx];
            let selected = row_i == sel;
            let overridden = is_overridden(view, key);
            let conflicted = is_conflicted(view, key);
            let key_color = if conflicted {
                gpui::rgb(theme.warning)
            } else if selected {
                gpui::rgb(theme.accent_fg())
            } else {
                gpui::rgb(theme.fg_primary)
            };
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
                        .w(px(206.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_MD))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(TEXT_MICRO))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(key_color)
                                .child(key),
                        )
                        .child(if overridden {
                            div()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .text_size(px(TEXT_CHROME))
                                .text_color(gpui::rgb(theme.accent_fg()))
                                .bg(Background::from(gpui::rgb(theme.accent)))
                                .rounded_none()
                                .px(px(SPACE_MD))
                                .child("Custom")
                        } else if conflicted {
                            div()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .text_size(px(TEXT_CHROME))
                                .text_color(gpui::rgb(theme.fg_primary))
                                .bg(Background::from(gpui::rgb(theme.warning)))
                                .rounded_none()
                                .px(px(SPACE_MD))
                                .child("Conflict")
                        } else {
                            div()
                        }),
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
