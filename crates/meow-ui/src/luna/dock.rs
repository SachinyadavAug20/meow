//! Right-side Luna dock panel (`Ctrl+L` / activity-rail icon).
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`). Mirrors meow's
//! exact design language: Midnight `#171B24` surfaces, Mint `#A6F0C6` accent,
//! Off-white `#F1F4F8` foreground, Slate `#929BAA` muted, 1px `border_subtle`,
//! zero-radius panels, 4px spacing grid.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    luna::{
        dock_header::render_luna_header, dock_plan::render_luna_plan,
        dock_questions::render_luna_questions, dock_stream::render_luna_stream, dock_tabs::LunaTab,
    },
    theme::Theme,
    tokens::*,
    view::EditorView,
};
use meow_engine::luna::Role;

/// Toggle the Luna dock open/closed.
pub(crate) fn toggle_luna(view: &mut EditorView) {
    view.luna_open = !view.luna_open;
}

/// Render the Luna dock panel. Returns an empty div when closed.
pub(crate) fn render_luna_dock(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_open {
        return div();
    }

    let streaming = view.luna.streaming;
    let is_configured = view.luna.is_configured();

    // Rough token estimate: ~4 chars per token across assistant messages.
    let total_chars: usize = view
        .luna
        .session
        .messages
        .iter()
        .filter(|m| m.role == Role::Assistant)
        .map(|m| m.text_concat().len())
        .sum::<usize>();
    let tokens = total_chars / 4;

    div()
        .w(px(360.0))
        .h_full()
        .flex_shrink_0()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_luna_header(
            cx,
            theme,
            streaming,
            tokens as u32,
            view,
        ))
        .child(render_luna_tab_bar(cx, theme, view))
        .child(
            // Tab content + composer: fills remaining height.
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(match view.luna_tab {
                    LunaTab::Chat => div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .child(render_luna_questions(view, cx, theme))
                        .child(render_luna_stream(view, theme, streaming, is_configured)),
                    LunaTab::Plan => render_luna_plan(view, cx, theme),
                    LunaTab::Agents => render_agents_stub(theme),
                    LunaTab::Skills => render_skills_stub(theme),
                })
                .child(crate::luna::composer::render_luna_composer(view, cx, theme)),
        )
}

/// Tab bar: compact `0px` buttons with an active `2px` accent bottom stripe.
fn render_luna_tab_bar(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
) -> Div {
    div()
        .flex()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .children(LunaTab::ALL.into_iter().map(|tab| {
            let active = view.luna_tab == tab;
            div()
                .flex()
                .items_center()
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .text_size(px(12.0))
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if active {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.fg_secondary)
                })
                .child(tab.label())
                .child(if active {
                    // Active indicator: 2px accent bottom stripe.
                    div()
                        .h(px(ACCENT_STRIPE))
                        .w_full()
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                } else {
                    div()
                })
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_tab = tab;
                        mut_cx.notify();
                    }),
                )
        }))
}

/// Stub for the `Agents` tab (Prompt #3).
fn render_agents_stub(theme: &Theme) -> Div {
    render_stub(theme, "Agents", "Multi-agent orchestration coming soon.")
}

/// Stub for the `Skills` tab (Prompt #4).
fn render_skills_stub(theme: &Theme) -> Div {
    render_stub(theme, "Skills", "Skills registry coming soon.")
}

fn render_stub(theme: &Theme, title: &str, subtitle: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .min_h_0()
        .px(px(SPACE_LG))
        .py(px(SPACE_2XL))
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child(title.to_string()),
        )
        .child(div().text_size(px(11.0)).child(subtitle.to_string()))
}
