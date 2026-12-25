//! Mode pill and active-tools badge for the Luna dock header.
//!
//! The segmented `Controlled | Chat` pill toggles execution mode. The
//! active-tools badge lists which of Luna's five tools are live.

use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{LunaMode, ProviderKind};

/// Active-tools badge: shows which Luna tools are live in Controlled mode,
/// or "Chat only" in DirectChat mode.
pub(crate) fn render_active_tools_badge(theme: &Theme, view: &EditorView) -> Div {
    let controlled = view.luna.luna_mode == LunaMode::Controlled;
    let label = if controlled {
        "read_file · list_dir · search_workspace · propose_file_edit · run_verification"
    } else {
        "Chat only"
    };
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_MICRO))
        .text_color(if controlled {
            gpui::rgb(theme.fg_secondary)
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .bg(if controlled {
            Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(label)
}

/// `Controlled | Chat` segmented mode pill.
pub(crate) fn render_mode_pill(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &mut EditorView,
) -> Div {
    let controlled = view.luna.luna_mode == LunaMode::Controlled;
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_XS))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_MICRO))
        .text_color(if controlled {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if controlled {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(if controlled {
            "Controlled"
        } else {
            "Direct Chat"
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let new_mode = if this.luna.luna_mode == LunaMode::Controlled {
                    LunaMode::DirectChat
                } else {
                    LunaMode::Controlled
                };
                this.luna.set_mode(new_mode);
                mut_cx.notify();
            }),
        )
}

/// Map a `ProviderKind` to the settings provider index.
pub(crate) fn provider_idx(kind: ProviderKind) -> usize {
    match kind {
        ProviderKind::OpenAiCompat => 0,
        ProviderKind::Anthropic => 1,
        ProviderKind::Gemini => 2,
        ProviderKind::Ollama => 3,
        ProviderKind::Nvidia => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_idx_covers_all_kinds() {
        assert_eq!(provider_idx(ProviderKind::OpenAiCompat), 0);
        assert_eq!(provider_idx(ProviderKind::Anthropic), 1);
        assert_eq!(provider_idx(ProviderKind::Gemini), 2);
        assert_eq!(provider_idx(ProviderKind::Ollama), 3);
        assert_eq!(provider_idx(ProviderKind::Nvidia), 4);
    }
}
