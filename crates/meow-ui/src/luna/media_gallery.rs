//! Recent captures gallery for the Media tab.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};
use std::path::PathBuf;
use std::rc::Rc;

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{
    CaptureKind, CaptureRef, CapturedAsset, PrMarkdownInput, pr_markdown_block,
};

/// Recent captures gallery strip: one row per captured asset with
/// `Attach to Prompt Proxy`, `Copy PR Markdown`, and `Open` buttons.
pub(crate) fn render_captures_gallery(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let captures = view.luna_ui.media_captures.clone();
    let empty = captures.is_empty();
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.fg_secondary))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child("Recent captures"),
        )
        .children(
            captures
                .into_iter()
                .map(|asset| render_capture_row(cx, theme, asset)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(if empty {
                    "No captures yet — press Snap or Rec."
                } else {
                    ""
                }),
        )
}

/// One capture row: asset label + action buttons.
fn render_capture_row(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    asset: CapturedAsset,
) -> Div {
    let kind_tag = match asset.kind {
        CaptureKind::Screenshot => "screenshot",
        CaptureKind::Recording => "recording",
    };
    let label = asset
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("capture")
        .to_string();
    let path = asset.path.to_string_lossy().to_string();
    let attach_path = path.clone();

    // `Attach to Prompt Proxy` button: record the capture as a real,
    // deduplicated attachment chip shown in the Prompt Proxy bar.
    let attach_label = Rc::new(label.clone());
    let attach_btn = div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(6.0))
        .py(px(2.0))
        .whitespace_nowrap()
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .child("Attach")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                if !this
                    .luna_ui
                    .attached_images
                    .iter()
                    .any(|p| p == &attach_path)
                {
                    this.luna_ui.attached_images.push(attach_path.clone());
                }
                this.session.workspace.status_message = Some(format!("Attached {}", attach_label));
                mut_cx.notify();
            }),
        );

    // `Copy PR Markdown` button: copy the PR markdown to the clipboard and
    // show brief status feedback instead of overwriting the Prompt Proxy input.
    let copy_path = Rc::new(path.clone());
    let copy_label = Rc::new(label.clone());
    let copy_btn = div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(6.0))
        .py(px(2.0))
        .whitespace_nowrap()
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .child("Copy PR MD")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let input = PrMarkdownInput {
                    title: "Workflow capture".to_string(),
                    summary: "Captured screenshots and clips.".to_string(),
                    captures: vec![CaptureRef {
                        label: copy_label.as_str().to_string(),
                        path: copy_path.as_str().to_string(),
                        kind: CaptureKind::Screenshot,
                    }],
                    ..Default::default()
                };
                let md = pr_markdown_block(&input);
                mut_cx.write_to_clipboard(gpui::ClipboardItem::new_string(md.clone()));
                this.session.workspace.status_message =
                    Some("Copied PR markdown to clipboard".to_string());
                mut_cx.notify();
            }),
        );

    // `Open` button: open the screenshot in meow's native Image Preview tab.
    let open_path = Rc::new(path);
    let open_btn = div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(6.0))
        .py(px(2.0))
        .whitespace_nowrap()
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .child("Open")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.open_file(PathBuf::from(open_path.as_str()), mut_cx);
            }),
        );

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.foreground))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(format!("{kind_tag}  "))
                .child(label),
        )
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(attach_btn)
                .child(copy_btn)
                .child(open_btn),
        )
}
