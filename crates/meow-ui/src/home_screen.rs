use gpui::{Background, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px};
use meow_engine::workspace::Workspace;

use crate::theme::Theme;
use crate::view::EditorView;

/// Funny dev-cat taglines shown on the Home Screen.
const TAGLINES: &[&str] = &[
    "9 lives, 0 Electron processes.",
    "Purring at 120 FPS — your RAM can finally nap.",
    "Knocking bugs off the table since 2026.",
    "No mouse required. (Okay, maybe a little.)",
    "Zero bloat. Maximum meow.",
    "Written in Rust. Compiled faster than you can say meow.",
    "The editor that doesn't knock your files off the desk.",
    "Cuddly syntax, fearless concurrency.",
];

/// Multi-line ASCII art of a chill cat.
const CAT_ASCII: &str = r" /\____/\
/  o o  \
(   >^<   )
 \  ---  /
 /       \\
(___  ___)";

/// Render the Home Screen dashboard.
///
/// Shown when no file buffer is active (e.g. `meow`, `meow .`, or after
/// closing the last tab).
pub fn render_home_screen(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let root_name = workspace
        .root_dir
        .as_deref()
        .and_then(|p| p.file_name().and_then(|n| n.to_str()))
        .unwrap_or("meow");
    let tagline = TAGLINES[0]; // deterministic first tagline

    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .bg(Background::from(gpui::rgb(theme.background)))
        .child(
            // ASCII cat + MEOW wordmark
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_color(gpui::rgb(0x7aa2f7))
                        .text_size(px(13.0))
                        .child(CAT_ASCII),
                )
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
                        .text_color(gpui::rgb(theme.sidebar_fg))
                        .text_size(px(13.0))
                        .child(tagline),
                ),
        )
        .child(
            // Workspace name
            div()
                .mt(px(8.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(0x565f89))
                .font_weight(FontWeight::BOLD)
                .child(root_name.to_uppercase()),
        )
        .child(
            // Quick actions
            div()
                .mt(px(32.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(quick_action_row("[e]", "New file", cx))
                .child(quick_action_row("[f]", "Find file", cx))
                .child(quick_action_row("[g]", "Live grep", cx))
                .child(quick_action_row("[t]", "Toggle Explorer", cx))
                .child(quick_action_row("[q]", "Quit", cx)),
        )
        .child(
            // Footer
            div()
                .mt(px(32.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(0x565f89))
                .child("meow v0.1  •  Native Rust + GPUI  •  <Space>ff files  <Space>fg grep  Ctrl+f tree"),
        )
}

/// Single letter of the MEOW wordmark with a Tokyo Night color.
fn wordmark_letter(letter: &str, color: u32) -> Div {
    div()
        .text_color(gpui::rgb(color))
        .text_size(px(44.0))
        .font_weight(FontWeight::BOLD)
        .child(letter.to_string())
}

/// A single quick-action row: keycap badge + label, clickable.
fn quick_action_row(key: &str, label: &str, cx: &mut gpui::Context<EditorView>) -> Div {
    let key_div = div()
        .px(px(5.0))
        .py(px(1.5))
        .bg(Background::from(gpui::rgb(0x24283b)))
        .border_1()
        .border_color(gpui::rgb(0x3a3f55))
        .text_size(px(11.0))
        .text_color(gpui::rgb(0x7aa2f7))
        .font_weight(FontWeight::BOLD)
        .child(key.to_string());

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .px(px(16.0))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(0x1f2335)))
        .border_1()
        .border_color(gpui::rgb(0x292e42))
        .rounded(gpui::px(6.0))
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(0x24283b))))
        .child(key_div)
        .child(
            div()
                .text_size(px(13.0))
                .text_color(gpui::rgb(0xc0caf5))
                .child(label.to_string()),
        );

    match label {
        "New file" => {
            row.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.new_scratch(cx);
                }));
        }
        "Find file" => {
            row.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_file_picker(cx);
                }));
        }
        "Live grep" => {
            row.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_live_grep(cx);
                }));
        }
        "Toggle Explorer" => {
            row.interactivity()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_sidebar(cx);
                }));
        }
        "Quit" => {
            row.interactivity()
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.quit();
                }));
        }
        _ => {}
    }
    row
}
