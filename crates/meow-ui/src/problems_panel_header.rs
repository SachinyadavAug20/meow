//! Problems panel header & empty-state rendering.
//!
//! Extracted from `problems_panel.rs` to keep both files under the 300 LOC
//! cap.

use crate::{
    problems_panel::{ProblemGroup, ProblemsFilter, SeverityFilter},
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

/// Severity toggle chips + compact text filter input in the drawer header.
pub(crate) fn render_problems_header(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    filter: &ProblemsFilter,
    errors: usize,
    warnings: usize,
    infos: usize,
    hints: usize,
) -> Div {
    let total = errors + warnings + infos + hints;
    let clear_filter = cx.listener(move |this, _, _, mut_cx| {
        this.problems_filter.text.clear();
        mut_cx.notify();
    });
    let toggles = div()
        .flex()
        .flex_row()
        .gap(px(2.0))
        .child(severity_chip(
            theme,
            cx,
            "All",
            SeverityFilter::All,
            filter.severity,
            total,
        ))
        .child(severity_chip(
            theme,
            cx,
            "Errors",
            SeverityFilter::Errors,
            filter.severity,
            errors,
        ))
        .child(severity_chip(
            theme,
            cx,
            "Warnings",
            SeverityFilter::Warnings,
            filter.severity,
            warnings,
        ))
        .child(severity_chip(
            theme,
            cx,
            "Info",
            SeverityFilter::Info,
            filter.severity,
            infos + hints,
        ));

    let clear: Div = if filter.text.is_empty() {
        div()
    } else {
        let mut c = div()
            .w(px(18.0))
            .h(px(18.0))
            .flex_shrink_0()
            .rounded_none()
            .border_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .bg(gpui::transparent_black())
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_xs()
            .text_color(gpui::rgb(theme.fg_muted))
            .child("×");
        c.interactivity()
            .on_mouse_down(MouseButton::Left, clear_filter);
        c
    };

    div()
        .h(px(30.0))
        .flex_shrink_0()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(toggles)
        .child(div().flex_1())
        .child(
            div()
                .text_xs()
                .text_color(gpui::rgb(theme.fg_muted))
                .child(format!(
                    "{total} diagnostic{}",
                    if total == 1 { "" } else { "s" }
                )),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Filter:"),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(TEXT_CHROME))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(if filter.text.is_empty() {
                            "—".to_string()
                        } else {
                            filter.text.clone()
                        }),
                )
                .child(clear),
        )
}

/// One severity toggle chip.
pub(crate) fn severity_chip(
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    label: &str,
    kind: SeverityFilter,
    active: SeverityFilter,
    count: usize,
) -> Div {
    let is_active = active == kind;
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .py(px(2.0))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .text_color(if is_active {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_active {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if is_active {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.problems_filter.severity = kind;
                mut_cx.notify();
            }),
        )
        .child(format!("{label} ({count})"))
}

/// Compact empty state.
pub(crate) fn render_problems_empty(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .min_h_0()
        .p(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child("No problems detected in workspace.")
}

/// Render one file group header.
pub(crate) fn render_problems_file_header(theme: &Theme, group: &ProblemGroup) -> Div {
    let name = group
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&group.path.to_string_lossy())
        .to_string();
    div()
        .flex_shrink_0()
        .px(px(SPACE_MD))
        .py(px(3.0))
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.fg_muted))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(format!(
            "{name} · {} diagnostic{}",
            group.diagnostics.len(),
            if group.diagnostics.len() == 1 {
                ""
            } else {
                "s"
            }
        ))
}
