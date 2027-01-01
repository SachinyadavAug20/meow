//! Luna dock header: single clean row with title, mode pill, model shortcut,
//! and right-side action buttons — all on the sharp `0px` grid.

use gpui::prelude::FluentBuilder;
use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::{cat_paw_icon, close_icon, plus_icon, settings_icon},
    luna::dock_header_pills::render_mode_pill,
    theme::Theme,
    tokens::*,
    view::EditorView,
};
use meow_engine::luna::Policy;

/// Header: one calm, airy `36px` row.
///
/// Left: cat icon + `luna` title + mode pill + model shortcut.
/// Right: `+` New, `⚙` Settings, `×` Close icon buttons — guaranteed visible,
/// never clipped (`.flex_shrink_0()`).
pub(crate) fn render_luna_header(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    let profile = view.luna.config.profile().cloned().unwrap_or_default();
    let model_short = profile
        .model
        .rsplit('/')
        .next()
        .unwrap_or(profile.model.as_str())
        .to_string();

    div()
        .flex()
        .flex_col()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        // Single row: title + mode pill + model | action buttons.
        .child(
            div()
                .h(px(HEADER_ROW_H))
                .flex()
                .items_center()
                .justify_between()
                .px(px(SPACE_LG))
                .child(
                    // Left: icon + title + mode pill + model shortcut.
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .child(cat_paw_icon(16.0))
                        .child(
                            div()
                                .text_size(px(TEXT_UI))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(gpui::rgb(theme.fg_primary))
                                .child("luna"),
                        )
                        .child(render_mode_pill(cx, theme, view))
                        .child(
                            // Model shortcut: subtle muted pill that opens Settings.
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .px(px(SPACE_XS))
                                .py(px(SPACE_XS))
                                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .rounded_none()
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .cursor_pointer()
                                .child(model_short)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        this.focus_luna_pane();
                                        this.luna_ui.settings_open = true;
                                        this.luna_ui.settings_focus = 0;
                                        this.focus_stack
                                            .push(crate::focus_stack::UiLayer::LunaSettings);
                                        mut_cx.notify();
                                    }),
                                ),
                        )
                        // Corporate policy lock badge: shown only when a
                        // policy.toml is active (force_local_only /
                        // allowed_providers / disable_ai).
                        .when(Policy::load().is_active(), |this| {
                            this.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(SPACE_XS))
                                    .px(px(SPACE_XS))
                                    .py(px(SPACE_XS))
                                    .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                                    .border_1()
                                    .border_color(gpui::rgb(theme.border_subtle))
                                    .rounded_none()
                                    .text_size(px(TEXT_MICRO))
                                    .text_color(gpui::rgb(theme.fg_secondary))
                                    .child("POLICY"),
                            )
                        }),
                )
                .child(
                    // Right: icon buttons — always visible, never clipped.
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .flex_shrink_0()
                        .child(
                            div()
                                .w(px(32.0))
                                .h(px(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .rounded_none()
                                .child(plus_icon(14.0))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        this.luna.start_new_session();
                                        this.luna_ui.history_open = false;
                                        this.luna_ui.chat_input.clear();
                                        this.luna_ui.composer_cursor = 0;
                                        this.luna_ui.mention_query = None;
                                        this.luna_ui.traces_expanded = false;
                                        this.luna_ui.expanded_traces.clear();
                                        this.luna_ui.expanded_thinking.clear();
                                        this.luna_ui.chat_pinned_to_bottom = true;
                                        this.focus_luna_pane();
                                        mut_cx.notify();
                                    }),
                                ),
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
                                .child(settings_icon(14.0, theme.fg_secondary))
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        this.focus_luna_pane();
                                        this.luna_ui.settings_open = true;
                                        this.luna_ui.settings_focus = 0;
                                        this.focus_stack
                                            .push(crate::focus_stack::UiLayer::LunaSettings);
                                        mut_cx.notify();
                                    }),
                                ),
                        )
                        // History: open the session-history drawer.
                        .child(
                            div()
                                .w(px(32.0))
                                .h(px(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .rounded_none()
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .child("H")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        this.luna_ui.saved_sessions =
                                            this.luna.list_saved_sessions();
                                        this.luna_ui.history_open = true;
                                        mut_cx.notify();
                                    }),
                                ),
                        )
                        // Export MD: copy the current transcript to the clipboard.
                        .child(
                            div()
                                .w(px(32.0))
                                .h(px(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .rounded_none()
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .child("E")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        let md = this.luna.export_session_markdown();
                                        mut_cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            md,
                                        ));
                                        this.push_toast(
                                            crate::toast::ToastKind::Info,
                                            "Luna transcript copied to clipboard",
                                            mut_cx,
                                        );
                                        mut_cx.notify();
                                    }),
                                ),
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
                                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.luna_ui.luna_open = false;
                                        this.focus_editor_pane();
                                        cx.notify();
                                    }),
                                ),
                        ),
                ),
        )
}
