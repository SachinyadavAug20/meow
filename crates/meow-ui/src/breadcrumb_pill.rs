//! Breadcrumb mode pill (`Code | Preview | Split`) — extracted from
//! `breadcrumb_segments.rs` to stay under the 300 LOC cap.

use crate::theme::Theme;
use crate::tokens::TEXT_CHROME;
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_core::buffer_kind::PreviewMode;

/// The `Code | Preview | Split` segmented control.
pub(crate) fn render_mode_pill(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    mode: PreviewMode,
) -> Div {
    div()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .px(px(2.0))
        .flex()
        .items_center()
        .gap(px(2.0))
        .h(px(20.0))
        .child(segmented_pill(
            cx,
            theme,
            "breadcrumb-pill-code",
            "Code",
            mode == PreviewMode::Code,
            |v, cx| {
                v.set_preview_mode(PreviewMode::Code, cx);
            },
        ))
        .child(segmented_pill(
            cx,
            theme,
            "breadcrumb-pill-preview",
            "Preview",
            mode == PreviewMode::Preview,
            |v, cx| {
                v.set_preview_mode(PreviewMode::Preview, cx);
            },
        ))
        .child(segmented_pill(
            cx,
            theme,
            "breadcrumb-pill-split",
            "Split",
            mode == PreviewMode::Split,
            |v, cx| {
                v.set_preview_mode(PreviewMode::Split, cx);
            },
        ))
}

fn segmented_pill<F>(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    label: &str,
    active: bool,
    on_click: F,
) -> gpui::Stateful<Div>
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .id(id)
        .h(px(20.0))
        .px(px(8.0))
        .py(px(2.0))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .cursor_pointer()
        .child(label.clone())
        .text_color(if active {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .when(active, |this| {
            this.bg(gpui::Background::from(gpui::rgb(theme.accent)))
        })
        .when(!active, |this| {
            this.hover(|s| {
                s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                    .text_color(gpui::rgb(theme.fg_primary))
            })
        });
    btn = btn.on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, _, mut_cx| {
            on_click(this, mut_cx);
            mut_cx.stop_propagation();
            mut_cx.notify();
        }),
    );
    btn
}
