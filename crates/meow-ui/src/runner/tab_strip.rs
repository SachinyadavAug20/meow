//! Renderer for the compact runner-tab strip inside the Command Runner
//! drawer header.

use crate::runner::runner_tab::MAX_RUNNER_TABS;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

impl EditorView {
    /// Render the compact runner-tab strip inside the drawer header.
    ///
    /// Each tab shows its title, a status dot (`Running` / `Exit 0` / `Exit
    /// N`), and a `×` close button. The active tab gets an accent underline.
    /// `+ New Tab` appends a tab (capped at 8); `×` always keeps at least one
    /// tab.
    pub(crate) fn runner_tab_strip(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let active_idx = self.runner.active_tab;
        let mut strip = div()
            .flex()
            .gap(px(SPACE_MD))
            .items_center()
            .flex_shrink_0();
        for (i, tab) in self.runner.tabs.iter().enumerate() {
            let active = i == active_idx;
            let dot_color = if tab.running {
                theme.accent
            } else if tab.exit_status == Some(0) || tab.exit_status.is_none() {
                theme.success
            } else {
                theme.error
            };
            let tab_id = tab.id;
            let title = tab.title.clone();
            strip = strip.child(
                div()
                    .h(px(22.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_MD))
                    .px(px(SPACE_MD))
                    .bg(if active {
                        Background::from(gpui::rgb(theme.bg_active))
                    } else {
                        Background::from(gpui::rgb(theme.bg_panel))
                    })
                    .border_b_1()
                    .border_color(if active {
                        gpui::rgb(theme.border_active)
                    } else {
                        gpui::rgb(theme.border_strong)
                    })
                    .rounded_none()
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
                            .text_size(px(TEXT_CHROME))
                            .text_color(gpui::rgb(theme.fg_primary))
                            .whitespace_nowrap()
                            .child(title),
                    )
                    // Close tab (right-click).
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, _, mut_cx| {
                            if let Some(pos) = this.runner.tabs.iter().position(|t| t.id == tab_id)
                            {
                                this.runner.close_tab(pos);
                            }
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    )
                    // Activate tab on left click.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            if let Some(pos) = this.runner.tabs.iter().position(|t| t.id == tab_id)
                            {
                                this.runner.active_tab = pos;
                            }
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    ),
            );
        }
        // + New Tab button.
        let can_add = self.runner.tabs.len() < MAX_RUNNER_TABS;
        strip = strip.child(
            div()
                .h(px(22.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .px(px(SPACE_MD))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(if can_add {
                    theme.accent
                } else {
                    theme.fg_muted
                }))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_strong))
                .rounded_none()
                .cursor_pointer()
                .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
                .child("+")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        if this.runner.add_tab().is_some() {
                            mut_cx.notify();
                        }
                        mut_cx.stop_propagation();
                    }),
                ),
        );
        strip
    }
}
