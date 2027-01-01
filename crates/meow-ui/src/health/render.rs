//! Rendering for the System & Workspace Health modal.

use crate::health::{HealthReport, sanitized_markdown};
use crate::view::EditorView;
use gpui::{Context, ParentElement, Styled, div, px};

/// Render the health modal as a full overlay div (used by `render_overlays`).
pub fn render_health_overlay(
    view: &mut EditorView,
    theme: &crate::theme::Theme,
    cx: &mut Context<EditorView>,
    win_w: f32,
    win_h: f32,
) -> gpui::Div {
    let report = crate::health::report::build_health_report(view, win_w);
    render_health_modal(&report, theme, cx, win_w, win_h)
}

/// Render the scrollable System Health modal body. The caller owns the
/// backdrop and the `Esc` / close handling (see `EditorView`).
pub fn render_health_modal(
    report: &HealthReport,
    theme: &crate::theme::Theme,
    cx: &mut Context<EditorView>,
    win_w: f32,
    win_h: f32,
) -> gpui::Div {
    use crate::modal_shell::search_header;
    use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
    use crate::responsive::clamp_modal_size;

    let (w, _h) = clamp_modal_size(win_w, win_h, 720.0, 700.0, 24.0);

    let markdown = sanitized_markdown(report);
    let report_rc = std::rc::Rc::new(markdown);

    let card = sheet_card(theme, false, win_w, win_h)
        .child(search_header(
            theme,
            div().child(crate::icons::code_icon(14.0, theme.accent)),
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("System & Workspace Health"),
            None,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pb(px(8.0))
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child((*report_rc).clone()),
        )
        .child(render_picker_footer(
            theme,
            &[("Enter", "copy report"), ("Esc", "close")],
        ))
        .w(px(w));

    let report_rc_for_copy = report_rc.clone();
    let on_copy = move |this: &mut EditorView, cx: &mut Context<EditorView>| {
        // Copy the sanitized report to the clipboard and show a toast. The
        // report contains no API keys, secrets, or user prompt/file contents.
        let text = report_rc_for_copy.clone();
        cx.write_to_clipboard(gpui::ClipboardItem::new_string((*text).clone()));
        this.push_toast(
            crate::toast::ToastKind::Info,
            "Sanitized report copied to clipboard",
            cx,
        );
    };

    modal_sheet(cx, card, theme, on_copy)
}
