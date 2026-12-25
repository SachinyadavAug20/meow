//! Media tab panel: screenshot + workflow-clip capture controls and gallery.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).
//! Mirrors meow's design language: `theme.fg_primary` on inputs/labels,
//! `theme.accent_fg()` on primary buttons, `1px theme.border_strong` dividers.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};
use std::time::Instant;

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{capture_screenshot, start_recording};

/// Render the Media tab content.
pub(crate) fn render_media_panel(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("Media"),
        )
        .child(render_capture_controls(view, cx, theme))
        .child(render_divider(theme))
        .child(crate::luna::media_gallery::render_captures_gallery(
            view, cx, theme,
        ))
}

/// Capture controls: `Snap`, `Rec / Stop`, and a live red recording timer badge.
fn render_capture_controls(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let recording = view.luna_ui.media_recording.is_some();

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child("Capture controls")
                .child(div().flex_1()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child(render_snap_button(cx, theme, recording))
                .child(render_record_button(cx, theme, recording))
                .child(render_recording_badge(view, theme, recording)),
        )
}

/// `Snap` button: one-click window screenshot.
fn render_snap_button(cx: &mut gpui::Context<EditorView>, theme: &Theme, recording: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .text_size(px(11.0))
        .text_color(if recording {
            gpui::rgb(theme.fg_muted)
        } else {
            gpui::rgb(theme.accent_fg())
        })
        .bg(if recording {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        } else {
            gpui::Background::from(gpui::rgb(theme.accent))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child("Snap")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                // Guard: don't snap while a recording is in flight.
                if recording {
                    mut_cx.notify();
                    return;
                }
                let Some(root) = this.session.workspace.root_dir.as_deref() else {
                    mut_cx.notify();
                    return;
                };
                if let Ok(asset) = capture_screenshot(root, "snap") {
                    this.luna_ui.media_captures.push(asset);
                }
                mut_cx.notify();
            }),
        )
}

/// `Rec / Stop` button.
fn render_record_button(cx: &mut gpui::Context<EditorView>, theme: &Theme, recording: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .text_size(px(11.0))
        // Idle: crisp secondary button (`fg_primary` on `bg_elevated`, strong
        // border). Recording: red danger (`accent_fg()` on `error`) — never
        // dark text on a dark background.
        .text_color(if recording {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .bg(if recording {
            gpui::Background::from(gpui::rgb(theme.error))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_elevated))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .child(if recording { "Stop" } else { "Rec" })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                if this.luna_ui.media_recording.is_some() {
                    if let Some(session) = this.luna_ui.media_session.take()
                        && let Ok(asset) = session.stop_recording()
                    {
                        this.luna_ui.media_captures.push(asset);
                    }
                    this.luna_ui.media_recording = None;
                    this.luna_ui.media_recording_start = None;
                } else {
                    let Some(root) = this.session.workspace.root_dir.as_deref() else {
                        mut_cx.notify();
                        return;
                    };
                    if let Ok(session) =
                        start_recording(root, &format!("rec-{}", this.luna_ui.media_captures.len()))
                    {
                        this.luna_ui.media_session = Some(session);
                        this.luna_ui.media_recording = Some("recording".to_string());
                        this.luna_ui.media_recording_start = Some(Instant::now());
                    }
                }
                mut_cx.notify();
            }),
        )
}

/// Live red recording timer badge.
fn render_recording_badge(view: &EditorView, theme: &Theme, recording: bool) -> Div {
    if !recording {
        return div();
    }
    let elapsed = view
        .luna_ui
        .media_recording_start
        .map(|s| s.elapsed().as_secs())
        .unwrap_or(0);
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(SPACE_XS))
        .text_size(px(10.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.accent_fg()))
        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(format!("REC ● {elapsed}s"))
}

/// `1px theme.border_strong` divider between panel sections.
fn render_divider(theme: &Theme) -> Div {
    div()
        .h(px(1.0))
        .w_full()
        .bg(gpui::Background::from(gpui::rgb(theme.border_strong)))
}
