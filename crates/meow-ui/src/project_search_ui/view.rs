//! Project Search & Replace panel shell: header, query/replace controls,
//! match-case / whole-word / regex toggles, include/exclude globs, and the
//! result list (delegated to `results.rs`).

use gpui::{Background, Context, Div, ParentElement, Styled, div, px};

use crate::icons::search_icon;
use crate::project_search_ui::results::render_results;
use crate::project_search_ui::state::ProjectSearchState;
use crate::theme::Theme;
use crate::tokens::{TEXT_CHROME, TEXT_MICRO};
use crate::view::EditorView;
/// Render the Project Search panel content for the sidebar slot.
pub(crate) fn render_search_panel(
    view: &EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let state = &view.project_search;
    let root_label = state
        .root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_uppercase();

    let query_has_text = !state.query.is_empty();

    div()
        .w_full()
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
        .child(render_search_header(&root_label, theme))
        .child(render_controls(state, theme, cx))
        .child(if state.replace_open {
            render_replace_row(state, theme, cx)
        } else {
            div()
        })
        .child(render_globs(state, theme, cx))
        .child(render_results(view, theme, cx))
        .child(render_footer(state, query_has_text, theme))
}
fn render_search_header(root_label: &str, theme: &Theme) -> Div {
    div()
        .h(px(crate::tokens::HEADER_ROW_H))
        .flex_shrink_0()
        .px(px(crate::tokens::CELL_PAD_X))
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(crate::tokens::TEXT_CHROME))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(root_label.to_string())
        .child(div().child("SEARCH"))
}
fn render_controls(
    state: &ProjectSearchState,
    theme: &Theme,
    _cx: &mut Context<EditorView>,
) -> Div {
    let query_has_text = !state.query.is_empty();
    let case_label = if state.case_sensitive { "Aa" } else { "aa" };
    let word_label = "ab";
    let regex_label = ".*";
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(px(crate::tokens::SPACE_MD))
        .py(px(8.0))
        .child(
            // Query input: a read-only-style display that reflects `state.query`;
            // keystrokes are handled via `handle_search_key`.
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .px(px(8.0))
                .py(px(6.0))
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(if has_focus(state) {
                    gpui::rgb(theme.border_active)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .child(leading_icon(search_icon(13.0, theme.accent)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_size(px(TEXT_CHROME))
                        .text_color(gpui::rgb(theme.foreground))
                        .child(if state.query.is_empty() {
                            "Search workspace…".to_string()
                        } else {
                            state.query.clone()
                        }),
                )
                .child(caret_div(query_has_text, theme)),
        )
        .child(
            // Toggle buttons: Match Case / Whole Word / Regex.
            div()
                .flex()
                .gap(px(4.0))
                .child(toggle_btn(
                    case_label,
                    state.case_sensitive,
                    "Match Case",
                    theme,
                ))
                .child(toggle_btn(
                    word_label,
                    state.whole_word,
                    "Whole Word",
                    theme,
                ))
                .child(toggle_btn(regex_label, state.regex, "Regex", theme)),
        )
}
fn has_focus(_state: &ProjectSearchState) -> bool {
    true // the search panel owns focus when open
}
fn caret_div(has_text: bool, theme: &Theme) -> Div {
    div()
        .w(px(2.0))
        .h(px(15.0))
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.accent)))
        .opacity(if has_text { 1.0 } else { 0.6 })
}
fn leading_icon(icon: impl gpui::IntoElement) -> Div {
    div()
        .w(px(14.0))
        .h(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon)
}
fn toggle_btn(label: &str, active: bool, _title: &str, theme: &Theme) -> Div {
    div()
        .w(px(26.0))
        .h(px(20.0))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bg(if active {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_hover))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .text_size(px(TEXT_MICRO))
        .text_color(if active {
            gpui::rgb(theme.fg_primary)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .child(label.to_string())
}
fn render_replace_row(
    state: &ProjectSearchState,
    theme: &Theme,
    _cx: &mut Context<EditorView>,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(crate::tokens::SPACE_MD))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.warning))
                .child("ʳ"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.foreground))
                .child(if state.replace.is_empty() {
                    "Replace…".to_string()
                } else {
                    state.replace.clone()
                }),
        )
}
fn render_globs(state: &ProjectSearchState, theme: &Theme, _cx: &mut Context<EditorView>) -> Div {
    let header = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(crate::tokens::SPACE_MD))
        .py(px(5.0))
        .text_size(px(crate::tokens::TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .cursor_pointer()
        .child(if state.expand_globs { "▾" } else { "▸" })
        .child("Files to Include / Exclude");
    let body = if state.expand_globs {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px(px(crate::tokens::SPACE_MD))
            .pb(px(8.0))
            .child(glob_field("Include", &state.include, theme))
            .child(glob_field("Exclude", &state.exclude, theme))
    } else {
        div()
    };
    div().flex().flex_col().child(header).child(body)
}
fn glob_field(label: &str, value: &str, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .px(px(6.0))
                .py(px(4.0))
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(if value.is_empty() {
                    format!("*.{}…", label.to_lowercase())
                } else {
                    value.to_string()
                }),
        )
}
fn render_footer(state: &ProjectSearchState, _query_has_text: bool, theme: &Theme) -> Div {
    let hints = if state.results.total_files > 0 {
        format!(
            "{} file(s), {} match(es)",
            state.results.total_files, state.results.total_replacements
        )
    } else {
        String::new()
    };
    div()
        .h(px(crate::tokens::MODAL_FOOTER_H))
        .flex()
        .items_center()
        .px(px(crate::tokens::CELL_PAD_X))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(hints)
}
