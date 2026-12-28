use gpui::{
    Background, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use meow_engine::workspace::Workspace;

use crate::home_screen_actions::{
    HomeShortcut, new_file_button, open_folder_button, shortcut_badge,
};
use crate::icons::cat_logo_for_theme;
use crate::theme::Theme;
use crate::tokens::{SPACE_2XL, SPACE_LG, SPACE_MD, SPACE_SM, TEXT_CHROME};
use crate::view::EditorView;

/// "Recent & Workspace Files" section header with a live file count badge.
pub fn recent_files_header(theme: &Theme, count: usize) -> Div {
    let badge = if count == 1 {
        "1 file".to_string()
    } else {
        format!("{count} files")
    };
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(8.0))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .font_weight(FontWeight::SEMIBOLD)
        .child("RECENT & WORKSPACE FILES")
        .child(div().text_size(px(TEXT_CHROME)).child(badge))
}

/// Render the Home Screen dashboard as a balanced two-column layout:
///
/// Left column (290px): brand icon, wordmark, purpose statement, primary
/// action row, direct-access shortcuts.
/// Right column (flexible): Recent & Workspace Files history card.
///
/// The whole hero is truly vertically *and* horizontally centered inside the
/// main panel (no top margin, no `justify_start` pushing it to the top), so the
/// brand + CTAs sit in the middle of the screen instead of the top 30%.
pub fn render_home_screen(
    workspace: &Workspace,
    recent: &[std::path::PathBuf],
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> impl IntoElement {
    div()
        .id("home-scroll")
        .size_full()
        .min_h_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(40.0))
        .child(
            // Centered hero container: max 840px, vertically/horizontally
            // centered, split into left branding column and right history column.
            div()
                .flex()
                .flex_row()
                .gap(px(48.0))
                .max_w(px(840.0))
                .w_full()
                .min_w_0()
                .child(left_column(theme, cx))
                .child(right_column(workspace, recent, theme, cx)),
        )
        .child(version_footer(theme))
}

/// Left Branding & Action Column (290px).
fn left_column(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(SPACE_2XL))
        .w(px(290.0))
        .flex_shrink_0()
        .child(
            // 72px Mint Cat-Terminal brand icon.
            div()
                .flex()
                .items_center()
                .justify_center()
                .child(cat_logo_for_theme(72.0, theme)),
        )
        .child(
            div()
                .text_size(px(34.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::BOLD)
                .child("meow"),
        )
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Code with intention."),
        )
        .child(
            // Primary Action Row — 16px of air above it.
            div()
                .mt(px(SPACE_LG))
                .flex()
                .flex_row()
                .gap(px(SPACE_SM))
                .child(open_folder_button(theme, cx))
                .child(new_file_button(theme, cx)),
        )
        .child(
            // Direct Access Shortcuts — tight offset so the left hero
            // block reads as one composed unit rather than three loose rows.
            div()
                .mt(px(SPACE_SM))
                .flex()
                .flex_row()
                .gap(px(SPACE_SM))
                .child(shortcut_badge(
                    theme,
                    cx,
                    "home-chip-find",
                    "f",
                    "Find file",
                    HomeShortcut::FindFile,
                ))
                .child(shortcut_badge(
                    theme,
                    cx,
                    "home-chip-grep",
                    "g",
                    "Live grep",
                    HomeShortcut::LiveGrep,
                ))
                .child(shortcut_badge(
                    theme,
                    cx,
                    "home-chip-tutor",
                    "T",
                    "Tutor",
                    HomeShortcut::Tutor,
                ))
                .child(shortcut_badge(
                    theme,
                    cx,
                    "home-chip-settings",
                    ",",
                    "Settings",
                    HomeShortcut::Settings,
                ))
                .child(shortcut_badge(
                    theme,
                    cx,
                    "home-chip-keybindings",
                    "K",
                    "Keyboard Shortcuts",
                    HomeShortcut::KeyboardShortcuts,
                )),
        )
}

/// Version & Docs footer strip shown at the bottom of the Home Screen.
fn version_footer(theme: &Theme) -> Div {
    div()
        .mt(px(SPACE_LG))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_SM))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child("meow")
        .child(env!("CARGO_PKG_VERSION"))
        .child("·")
        .child("Docs")
        .child("·")
        .child("Changelog")
}

/// Right Workspace History Column (flexible, min 360px).
fn right_column(
    workspace: &Workspace,
    recent: &[std::path::PathBuf],
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let entries = crate::home_files::home_file_entries(workspace, recent);
    let count = entries.len();

    // Disambiguation: if two or more entries share the same `file_name`, mark
    // root-level entries with `./` in muted text so they never look like
    // duplicates.
    let dup_names: std::collections::HashSet<&str> = entries
        .iter()
        .filter_map(|p| p.file_name().and_then(|n| n.to_str()))
        .fold(std::collections::HashSet::new(), |mut acc, name| {
            if entries
                .iter()
                .filter_map(|p| p.file_name().and_then(|n| n.to_str()))
                .filter(|n| n == &name)
                .count()
                > 1
            {
                acc.insert(name);
            }
            acc
        });
    let is_root_level = |path: &std::path::Path| {
        path.parent()
            .and_then(|p| p.to_str())
            .map(|parent| parent.is_empty() || parent == ".")
            .unwrap_or(false)
    };

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .min_h_0()
        .child(
            div()
                .flex()
                .flex_col()
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                // Crisp header strip separating the title from the file rows.
                .child(
                    div()
                        .h(px(30.0))
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_b_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .px(px(14.0))
                        .flex()
                        .items_center()
                        .w_full()
                        .child(recent_files_header(theme, count).px(px(0.0)).py(px(0.0))),
                )
                .child(div().p(px(14.0)).child(
                    crate::home_files_card::recent_files_card_with_entries(
                        workspace,
                        &entries,
                        cx,
                        theme,
                        &dup_names,
                        is_root_level,
                    ),
                )),
        )
}
