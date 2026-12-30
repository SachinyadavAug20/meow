//! Per-hunk rendering and single-hunk application for `PendingDiff` review.
//!
//! Splits a unified diff into hunks and renders each hunk with its own
//! Accept Hunk / Reject Hunk actions. Pure presentation over [`crate::view::EditorView`].

use crate::luna::composer_context::reload_buffer_at;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, SharedString, Styled, div, px,
};
use meow_engine::luna::{
    DiffLine, DiffResponse, Hunk, PendingDiff, apply_hunk, parse_unified_diff,
};

/// Apply a single hunk from a pending diff to the target file on disk, then
/// reload any open buffer backing it. Used by the per-hunk "Accept Hunk"
/// action.
pub(crate) fn apply_single_hunk(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    diff: &PendingDiff,
    hunk_idx: usize,
) {
    let hunks = parse_unified_diff(&diff.diff);
    let Some(hunk) = hunks.get(hunk_idx) else {
        return;
    };
    let Some(new_content) = apply_hunk(&diff.old_content, hunk) else {
        view.session
            .workspace
            .set_status("Hunk failed to apply (context mismatch)".to_string());
        cx.notify();
        return;
    };
    if let Err(e) = std::fs::write(&diff.path, &new_content) {
        view.session
            .workspace
            .set_status(format!("Failed to apply hunk: {e}"));
        cx.notify();
        return;
    }
    reload_buffer_at(view, cx, &diff.path);
    view.session
        .workspace
        .set_status("Hunk applied".to_string());
    cx.notify();
}

/// Render one hunk's diff lines followed by per-hunk Accept / Reject buttons.
pub(crate) fn render_hunk_section(
    diff: PendingDiff,
    hunk: &Hunk,
    hunk_idx: usize,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Vec<Div> {
    let mut out: Vec<Div> = Vec::new();
    // Hunk header.
    out.push(
        div()
            .flex()
            .flex_row()
            .text_size(px(10.0))
            .font_weight(FontWeight::SEMIBOLD)
            .px(px(SPACE_XS))
            .py(px(0.0))
            .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
            .text_color(gpui::rgb(theme.fg_secondary))
            .child(format!(
                "@@ -{},{} +{},{} @@",
                hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines
            )),
    );
    for line in &hunk.lines {
        let (prefix, kind) = match line {
            DiffLine::Context(_) => (" ", &theme.fg_primary),
            DiffLine::Add(_) => ("+", &theme.fg_primary),
            DiffLine::Remove(_) => ("-", &theme.fg_primary),
        };
        let text = match line {
            DiffLine::Context(t) | DiffLine::Add(t) => t.as_str(),
            DiffLine::Remove(t) => t.as_str(),
        };
        let bg = match line {
            DiffLine::Add(_) => Some(theme.diff_add_bg),
            DiffLine::Remove(_) => Some(theme.diff_del_bg),
            DiffLine::Context(_) => None,
        };
        let mut row = div()
            .flex()
            .flex_row()
            .text_size(px(11.0))
            .px(px(SPACE_XS))
            .py(px(0.0))
            .text_color(gpui::rgb(*kind));
        if let Some(b) = bg {
            row = row.bg(gpui::Background::from(gpui::rgb(b)));
        }
        row = row.child(SharedString::from(format!("{prefix}{text}")));
        out.push(row);
    }
    // Per-hunk Accept / Reject actions.
    out.push(
        div()
            .flex()
            .flex_row()
            .gap(px(SPACE_XS))
            .px(px(SPACE_MD))
            .py(px(SPACE_XS))
            .border_t_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(8.0))
                    .py(px(3.0))
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.accent_fg()))
                    .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                    .rounded_none()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            mut_cx.stop_propagation();
                            apply_single_hunk(this, mut_cx, &diff, hunk_idx);
                        }),
                    )
                    .child("Accept Hunk"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(8.0))
                    .py(px(3.0))
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .rounded_none()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            mut_cx.stop_propagation();
                            if this.luna.pending_diff.is_some() {
                                this.luna.respond_to_diff(DiffResponse::Reject(
                                    "Hunk rejected by user".into(),
                                ));
                            } else {
                                this.luna_ui.pending_diff.take();
                            }
                            mut_cx.notify();
                        }),
                    )
                    .child("Reject Hunk"),
            ),
    );
    out
}

/// Render unified diff lines grouped by hunk with per-hunk Accept / Reject
/// buttons.
pub(crate) fn render_diff_lines(
    diff: &PendingDiff,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Vec<Div> {
    let mut out: Vec<Div> = Vec::new();
    // File headers.
    for line in diff.diff.lines() {
        if line.starts_with("--- ") || line.starts_with("+++ ") {
            out.push(
                div()
                    .flex()
                    .flex_row()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::NORMAL)
                    .px(px(SPACE_XS))
                    .py(px(0.0))
                    .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(SharedString::from(if line.is_empty() {
                        " ".to_string()
                    } else {
                        line.to_string()
                    })),
            );
        }
    }
    let hunks = parse_unified_diff(&diff.diff);
    for (idx, hunk) in hunks.iter().enumerate() {
        out.extend(render_hunk_section(diff.clone(), hunk, idx, theme, cx));
    }
    out
}
