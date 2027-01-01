//! LSP server status cell shown in the status bar.

use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_engine::lsp_state::LspServerStatus;

/// LSP server status cell shown in the status bar.
pub(crate) fn status_server_cell(
    server_name: Option<&str>,
    status: Option<LspServerStatus>,
    has_lsp_spec: bool,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    if !has_lsp_spec && server_name.is_none() && status.is_none() {
        return div();
    }
    let (dot_color, text_color, label) = match status {
        Some(LspServerStatus::Ready) => (
            theme.success,
            theme.fg_secondary,
            format!("LSP · {}", server_name.unwrap_or("ready")),
        ),
        Some(LspServerStatus::Starting) => {
            (theme.warning, theme.fg_secondary, "LSP · starting…".into())
        }
        Some(LspServerStatus::Crashed) => (theme.error, theme.fg_muted, "LSP · off".into()),
        Some(LspServerStatus::Unavailable) | None => {
            if let Some(name) = server_name {
                (theme.success, theme.fg_secondary, format!("LSP · {name}"))
            } else {
                (theme.fg_muted, theme.fg_muted, "LSP · off".into())
            }
        }
    };
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .gap(px(6.0))
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .bg(Background::from(gpui::rgb(dot_color)))
                .rounded_none()
                .flex_shrink_0(),
        )
        .child(
            div()
                .text_color(gpui::rgb(text_color))
                .text_size(px(TEXT_CHROME))
                .child(label),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.handle_lsp_status_click(cx);
                cx.stop_propagation();
            }),
        )
}
