//! Editing section rows for the Preferences modal.

use crate::view::EditorView;
use crate::view_settings::helpers::{bool_label, chip, number_controls};
use gpui::prelude::FluentBuilder;
use gpui::{Background, ParentElement, Styled, div, px};

/// A row in the Editing section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditingRow {
    TabSize,
    ExpandTabs,
    FormatOnSave,
    AutoCloseBrackets,
    StickyScroll,
}

/// All editing rows, in display order.
pub(crate) fn editing_rows(_view: &EditorView) -> Vec<EditingRow> {
    vec![
        EditingRow::TabSize,
        EditingRow::ExpandTabs,
        EditingRow::FormatOnSave,
        EditingRow::AutoCloseBrackets,
        EditingRow::StickyScroll,
    ]
}

/// Render a single editing row.
pub(crate) fn render_editing_row(
    view: &EditorView,
    theme: &crate::theme::Theme,
    row: EditingRow,
    is_sel: bool,
) -> gpui::Div {
    let ink = theme.accent_fg();
    let base = div()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .h(px(crate::tokens::MODAL_ROW_H))
        .min_h(px(crate::tokens::MODAL_ROW_H))
        .px(px(crate::tokens::SPACE_LG))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(crate::tokens::SPACE_MD))
        .cursor_pointer()
        .rounded_none()
        .text_color(if is_sel {
            gpui::rgb(ink)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_sel {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::transparent_black())
        })
        .border_l(px(2.0))
        .border_color(gpui::transparent_black());

    match row {
        EditingRow::TabSize => base
            .child("Tab Size")
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(format!("{}", view.settings_tab_size)),
            )
            .child(number_controls(theme)),
        EditingRow::ExpandTabs => base
            .child("Expand Tabs")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.settings_expand_tab))),
        EditingRow::FormatOnSave => base
            .child("Format on Save")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.settings_format_on_save))),
        EditingRow::AutoCloseBrackets => base
            .child("Auto-close Brackets")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.session.workspace.autopairs))),
        EditingRow::StickyScroll => base
            .child("Sticky Scroll")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.settings_sticky_scroll))),
    }
    .when(is_sel, |this| {
        this.child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(2.0))
                .bg(Background::from(gpui::rgb(theme.accent))),
        )
    })
}

/// Toggle the selected editing row.
pub(crate) fn toggle_editing(
    view: &mut EditorView,
    _cx: &mut gpui::Context<EditorView>,
    row: EditingRow,
) {
    match row {
        EditingRow::ExpandTabs => {
            view.settings_expand_tab = !view.settings_expand_tab;
        }
        EditingRow::FormatOnSave => {
            view.settings_format_on_save = !view.settings_format_on_save;
        }
        EditingRow::AutoCloseBrackets => {
            view.session.workspace.autopairs = !view.session.workspace.autopairs;
        }
        EditingRow::StickyScroll => {
            view.settings_sticky_scroll = !view.settings_sticky_scroll;
        }
        EditingRow::TabSize => {}
    }
}

/// Adjust a numeric editing row by `delta` (-1 or +1).
pub(crate) fn adjust_editing_number(
    view: &mut EditorView,
    _cx: &mut gpui::Context<EditorView>,
    row: EditingRow,
    delta: isize,
) {
    if let EditingRow::TabSize = row {
        let sizes = [2usize, 4, 8];
        let cur = view.settings_tab_size;
        let idx = sizes.iter().position(|s| *s == cur).unwrap_or(1);
        let next = if delta > 0 {
            (idx + 1).min(sizes.len() - 1)
        } else {
            idx.saturating_sub(1)
        };
        view.settings_tab_size = sizes[next];
    }
}
