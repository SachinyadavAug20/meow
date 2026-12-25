//! Session-history drawer for the Luna dock.
//!
//! Renders saved sessions (`.meow/sessions/*.json`) as clickable rows: load a
//! session to resume its chat, or delete it with the row's `×` button. Sharp
//! `0px` grid throughout.

use gpui::{
    Div, InteractiveElement, MouseButton, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::{icons::close_icon, theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::LunaSession;

/// Render the session-history drawer. Returns an empty div when closed.
pub(crate) fn render_history_drawer(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.history_open {
        return div();
    }

    let sessions = view.luna_ui.saved_sessions.clone();

    div()
        .w(px(420.0))
        .flex_1()
        .min_h_0()
        .flex_shrink_0()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(
            // Header: title + close.
            div()
                .h(px(HEADER_ROW_H))
                .flex()
                .items_center()
                .justify_between()
                .px(px(SPACE_LG))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.foreground))
                        .child("Session History"),
                )
                .child(
                    div()
                        .w(px(32.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .rounded_none()
                        .child(close_icon(14.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_ui.history_open = false;
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        .child(
            // Body: list of sessions or empty state.
            div()
                .flex_1()
                .min_h_0()
                .id(("session-list", 0usize))
                .overflow_y_scroll()
                .child(if sessions.is_empty() {
                    render_empty_state(theme)
                } else {
                    render_session_list(cx, theme, &sessions)
                }),
        )
}

fn render_empty_state(theme: &Theme) -> Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(px(SPACE_LG))
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child("No saved sessions yet. Completed chats save automatically.")
}

fn render_session_list(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    sessions: &[LunaSession],
) -> Div {
    div()
        .flex()
        .flex_col()
        .children(sessions.iter().map(|session| {
            let id = session.session_id.clone();
            let load_id = id.clone();
            let title = SharedString::from(session_title(session));
            let msg_count = session.messages.len();
            let mode = session.mode.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .cursor_pointer()
                .rounded_none()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        let _ = this.luna.load_saved_session(&load_id);
                        this.luna_ui.history_open = false;
                        mut_cx.notify();
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .text_size(px(12.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(title.clone()),
                )
                .child(
                    div()
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(format!("{msg_count} msgs · {mode}")),
                )
                .child(
                    // Delete button at the right of the row.
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(24.0))
                        .h(px(24.0))
                        .cursor_pointer()
                        .rounded_none()
                        .child(close_icon(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                let _ = this.luna.delete_saved_session(&id);
                                this.luna_ui.saved_sessions = this.luna.list_saved_sessions();
                                mut_cx.notify();
                            }),
                        ),
                )
        }))
}

/// One-line truncated session title for display (UTF-8 safe; never panics on
/// multibyte titles).
fn session_title(session: &LunaSession) -> String {
    let title = session.title.trim();
    if title.is_empty() {
        return "Untitled session".to_string();
    }
    if title.len() > 40 {
        let cut = title
            .char_indices()
            .nth(37)
            .map(|(i, _)| i)
            .unwrap_or(title.len());
        return format!("{}\u{2026}", &title[..cut]);
    }
    title.to_string()
}
