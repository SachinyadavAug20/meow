//! Find & Replace overlay bar (Ctrl+H). Sharp `0px` grid: `rounded_none`,
//! `theme.fg_primary` on inputs, `theme.accent_fg()` on primary buttons.

use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, px};

/// Render the Find & Replace bar. Returns an empty `div()` when closed.
pub fn render_find_replace_bar(view: &EditorView, theme: &Theme) -> Div {
    if !view.find_replace_open {
        return div();
    }

    let state = &view.find_replace;
    let active = state.active_index.unwrap_or(0);
    let total = state.matches.len();
    let match_info = if total > 0 {
        format!("{} / {}", active + 1, total)
    } else {
        "0 / 0".into()
    };

    let query_focused = true; // Find field has focus while overlay is open

    div()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(34.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .rounded_none()
        // Label "Find"
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child("Find"),
        )
        // Find input
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(if query_focused {
                    gpui::Background::from(gpui::rgb(theme.bg_hover))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(if query_focused {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(state.query.clone()),
        )
        // Case toggle (Aa)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .h(px(24.0))
                .bg(if state.case_sensitive {
                    gpui::Background::from(gpui::rgb(theme.bg_elevated))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .cursor_pointer()
                .child("Aa"),
        )
        // Regex toggle (.*)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .h(px(24.0))
                .bg(if state.use_regex {
                    gpui::Background::from(gpui::rgb(theme.bg_elevated))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .cursor_pointer()
                .child(".*"),
        )
        // Match counter
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(match_info),
        )
        .child(div().flex_1())
        // Replace label + input
        .child(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Replace"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .text_size(px(13.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(state.replacement.clone()),
                ),
        )
        // Prev / Next buttons
        .child(
            div()
                .flex()
                .gap(px(SPACE_XS))
                .child(action_button("Prev", theme, false))
                .child(action_button("Next", theme, false)),
        )
        // Replace / Replace All buttons
        .child(
            div()
                .flex()
                .gap(px(SPACE_XS))
                .child(action_button("Replace", theme, true))
                .child(action_button("All", theme, false)),
        )
        // Close hint
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Esc to close"),
        )
}

/// Primary/secondary action button for the find/replace bar.
fn action_button(label: &str, theme: &Theme, primary: bool) -> Div {
    let base = div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(52.0))
        .h(px(24.0))
        .rounded_none()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer();

    if primary {
        base.bg(gpui::Background::from(gpui::rgb(theme.accent)))
            .text_color(gpui::rgb(theme.accent_fg()))
            .border_1()
            .border_color(gpui::rgb(theme.border_subtle))
    } else {
        base.bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
            .text_color(gpui::rgb(theme.fg_primary))
            .border_1()
            .border_color(gpui::rgb(theme.border_subtle))
    }
    .child(SharedString::from(label.to_string()))
}

#[cfg(test)]
mod tests {
    use meow_engine::find_replace::FindReplaceState;

    #[test]
    fn match_info_formats() {
        // Just verify the module compiles; rendering is tested via the app.
        let _state = FindReplaceState::new();
        assert_eq!(_state.match_count(), 0);
        assert!(!_state.has_active());
    }
}
