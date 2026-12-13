use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::view::EditorView;

use meow_core::Buffer;

pub const TAB_BAR_HEIGHT: f32 = 32.0;

/// Active tab background.
pub const TAB_ACTIVE_BG: u32 = 0x1a1b26;
/// Accent bar color for the active tab.
pub const TAB_ACCENT: u32 = 0x7aa2f7;
/// Dirty dot color.
pub const TAB_DIRTY: u32 = 0xe0af68;

/// Style a single buffer tab (no click handling).
pub fn render_tab(label: &str, active: bool, dirty: bool) -> Div {
    let mut tab = div()
        .px(px(14.0))
        .h(px(TAB_BAR_HEIGHT))
        .flex()
        .items_center()
        .text_sm();

    if active {
        tab = tab
            .bg(Background::from(gpui::rgb(TAB_ACTIVE_BG)))
            .text_color(gpui::rgb(0xc0caf5))
            .border_b_2()
            .border_color(gpui::rgb(TAB_ACCENT));
    } else {
        tab = tab.text_color(gpui::rgb(0x565f89));
    }

    tab = tab.child(label.to_string());

    if dirty {
        tab = tab.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .rounded(gpui::px(3.0))
                .bg(Background::from(gpui::rgb(TAB_DIRTY)))
                .ml(px(6.0)),
        );
    }

    tab
}

/// Top buffer tab bar container.
pub fn render_tab_bar_container(theme: &Theme) -> Div {
    div()
        .h(px(TAB_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border))
        .flex()
        .items_center()
        .pl(px(10.0))
}

/// Build the full tab bar with clickable buffer tabs.
pub fn render_tab_bar(
    buffers: &[Buffer],
    active_idx: usize,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let mut container = render_tab_bar_container(theme);
    for (i, b) in buffers.iter().enumerate() {
        let active = i == active_idx;
        let dirty_mark = if b.dirty { " ●" } else { "" };
        let label = format!("{}{}", b.title(), dirty_mark);
        let mut tab = render_tab(&label, active, b.dirty);
        tab.interactivity()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.switch_buffer(i, cx);
            }));
        container = container.child(tab);
    }
    container
}
