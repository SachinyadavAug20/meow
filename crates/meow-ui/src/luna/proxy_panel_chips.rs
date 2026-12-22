//! Removable attachment chips shown in the Prompt Proxy bar for images
//! attached from the Media gallery. Split out of `proxy_panel.rs` to keep both
//! files under the 300 LOC cap.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::tokens::{SPACE_LG, SPACE_XS};
use crate::view::EditorView;

/// Render each attached image as a removable chip in the Prompt Proxy bar.
pub(crate) fn render_attached_chips(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let attached = view.luna_ui.attached_images.clone();
    if attached.is_empty() {
        return div();
    }
    let chips: Vec<Div> = attached
        .into_iter()
        .map(|path| {
            let label = std::path::Path::new(&path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&path)
                .to_string();
            let path_for_remove = path.clone();
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .child(label)
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_none()
                        .cursor_pointer()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("×")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_ui
                                    .attached_images
                                    .retain(|p| p != &path_for_remove);
                                mut_cx.notify();
                            }),
                        ),
                )
        })
        .collect();
    div()
        .flex()
        .flex_row()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .children(chips)
}
