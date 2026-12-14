use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use meow_engine::workspace::Workspace;

use crate::home_cat::{HomeCatAnimation, cat_element};
use crate::home_screen_rows::{mru_column, quick_action_row};
use crate::icons::cat_paw_icon;
use crate::icons::search_icon;
use crate::theme::Theme;
use crate::view::EditorView;

/// Funny dev-cat taglines shown on the Home Screen.
const TAGLINES: &[&str] = &[
    "9 lives, 0 Electron processes.",
    "Purring at 120 FPS — your RAM can finally nap.",
    "Knocking bugs off the table since 2026.",
    "Zero bloat. Maximum meow.",
    "Written in Rust. Compiled faster than you can say meow.",
    "The editor that doesn't knock your files off the desk.",
];

/// Render the Home Screen dashboard.
pub fn render_home_screen(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    home_cat: &mut HomeCatAnimation,
) -> Div {
    let root_name = workspace
        .root_dir
        .as_deref()
        .and_then(|p| p.file_name().and_then(|n| n.to_str()))
        .unwrap_or("meow");
    let tagline = TAGLINES[0];

    let (cat_el, _frame) = cat_element(home_cat);

    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .bg(gpui::Background::from(gpui::rgb(theme.background)))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(cat_el)
                .child(
                    div()
                        .flex()
                        .gap(px(2.0))
                        .child(wordmark_letter("M", 0x7aa2f7))
                        .child(wordmark_letter("E", 0xbb9af7))
                        .child(wordmark_letter("O", 0x7dcfff))
                        .child(wordmark_letter("W", 0x7aa2f7)),
                )
                .child(
                    div()
                        .text_color(gpui::rgb(0x565f89))
                        .text_size(px(13.0))
                        .child(tagline),
                ),
        )
        .child(
            div()
                .mt(px(10.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(0x565f89))
                .font_weight(FontWeight::BOLD)
                .child(root_name.to_uppercase()),
        )
        .child(
            div()
                .mt(px(24.0))
                .max_w(px(640.0))
                .w(px(640.0))
                .bg(gpui::Background::from(gpui::rgb(0x1f2335)))
                .border_1()
                .border_color(gpui::rgb(0x292e42))
                .rounded(gpui::px(8.0))
                .px(px(20.0))
                .py(px(24.0))
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(quick_actions_column(cx))
                .child(mru_column(workspace, cx)),
        )
        .child(
            div()
                .mt(px(24.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(0x565f89))
                .child(format!(
                    "meow v0.1  •  Rust + GPUI  •  {root_dir}  •  <Space>ff files  <Space>fg grep  Ctrl+f tree  :Tutor",
                    root_dir = workspace
                        .root_dir
                        .as_deref()
                        .and_then(|p| p.to_str())
                        .unwrap_or("meow")
                )),
        )
}

/// Left column — Quick Actions.
fn quick_actions_column(cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(quick_action_row(
            cx,
            "e",
            cat_paw_icon(13.0),
            "New file",
            "Create a new scratch buffer",
            |this, cx| {
                this.new_scratch(cx);
                this.session.vim.mode = meow_core::Mode::Normal;
            },
        ))
        .child(quick_action_row(
            cx,
            "f",
            search_icon(13.0),
            "Find file",
            "Open the fuzzy file picker",
            |this, cx| {
                this.open_file_picker(cx);
            },
        ))
        .child(quick_action_row(
            cx,
            "g",
            search_icon(13.0),
            "Live grep",
            "Open the live project grep",
            |this, cx| {
                this.open_live_grep(cx);
            },
        ))
        .child(quick_action_row(
            cx,
            "t",
            cat_paw_icon(13.0),
            "Explorer",
            "Open the file explorer sidebar",
            |this, cx| {
                this.toggle_sidebar(cx);
            },
        ))
        .child(quick_action_row(
            cx,
            "T",
            cat_paw_icon(13.0),
            "Tutor",
            "Open the interactive Neovim Tutor",
            |this, cx| {
                this.open_tutor_buffer(cx);
            },
        ))
        .child(quick_action_row(
            cx,
            "q",
            cat_paw_icon(13.0),
            "Quit",
            "Quit meow cleanly",
            |_, cx| {
                cx.quit();
            },
        ))
}

/// Single letter of the MEOW wordmark with a Tokyo Night color.
fn wordmark_letter(letter: &str, color: u32) -> Div {
    div()
        .text_color(gpui::rgb(color))
        .text_size(px(44.0))
        .font_weight(FontWeight::BOLD)
        .child(letter.to_string())
}
