use crate::modal_shell::{
    close_modal, modal_card, modal_footer, modal_list, modal_row, query_text_div,
    result_count_badge, search_header, search_icon_div,
};
use crate::theme::Theme;
use crate::theme::ThemeEngine;
use crate::tokens::{SPACE_LG, SPACE_XS};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    ScrollHandle, StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::palette::PaletteRegistry;
use meow_engine::workspace::Workspace;

/// Render the VS Code-style Command Palette modal: a fuzzy-searchable list of
/// commands grouped by category, with live `[ON]`/`[OFF]`/`[ACTIVE]` state
/// indicators. Rendered dead-center via `modal_backdrop` over the whole
/// window, on the Home Screen or in an open file.
#[allow(clippy::too_many_arguments)]
pub fn render_command_palette(
    registry: &PaletteRegistry,
    workspace: &Workspace,
    theme: &Theme,
    engine: &ThemeEngine,
    cx: &mut Context<EditorView>,
    selected: usize,
    filter: &str,
    scroll_handle: &ScrollHandle,
) -> Div {
    let matches = registry.filter(filter);
    let sel = selected.min(matches.len().saturating_sub(1));

    let rows = render_command_groups(&matches, workspace, theme, engine, cx, sel);

    let card = modal_card(theme, false)
        .child(
            // Uniform search header: icon + filter + command count badge.
            search_header(
                theme,
                search_icon_div(theme, "⌘"),
                query_text_div(theme, filter, "Type a command…"),
                Some(result_count_badge(
                    matches.len(),
                    "commands",
                    theme.fg_muted,
                )),
            ),
        )
        .child(
            modal_list(rows)
                .id("palette-list")
                .overflow_y_scroll()
                .track_scroll(scroll_handle),
        )
        .child(
            // Uniform footer bar.
            modal_footer(
                theme,
                div().child("↑/↓ or j/k to browse  •  ↵ or click to run  •  Esc to close"),
            ),
        );

    crate::modal_shell::modal_shell(cx, card, |this, cx| {
        close_modal(this, cx);
    })
}
/// Render commands grouped by category, each with a category heading pill.
fn render_command_groups(
    matches: &[&meow_engine::palette::PaletteCommand],
    workspace: &Workspace,
    theme: &Theme,
    engine: &ThemeEngine,
    cx: &mut Context<EditorView>,
    sel: usize,
) -> Vec<Div> {
    let mut groups: Vec<(&str, Vec<&meow_engine::palette::PaletteCommand>)> = Vec::new();
    for cmd in matches {
        if let Some((_, items)) = groups.iter_mut().find(|(c, _)| *c == cmd.category) {
            items.push(*cmd);
        } else {
            groups.push((cmd.category.as_str(), vec![*cmd]));
        }
    }

    let mut out: Vec<Div> = Vec::new();
    for (category, items) in groups.into_iter() {
        out.push(
            div()
                .px(px(14.0))
                .pt(px(10.0))
                .pb(px(4.0))
                .text_size(px(10.5))
                .text_color(gpui::rgb(0x6E788C))
                .font_weight(FontWeight::SEMIBOLD)
                .child(category.to_uppercase()),
        );
        for cmd in items.into_iter() {
            let global_pos = matches.iter().position(|c| c.id == cmd.id).unwrap_or(0);
            out.push(render_command_row(
                cmd,
                workspace,
                theme,
                engine,
                cx,
                global_pos == sel,
            ));
        }
    }
    out
}

/// A single command row: title, state pill, shortcut badge.
fn render_command_row(
    cmd: &meow_engine::palette::PaletteCommand,
    workspace: &Workspace,
    theme: &Theme,
    engine: &ThemeEngine,
    cx: &mut Context<EditorView>,
    is_sel: bool,
) -> Div {
    let state = command_state(cmd, workspace, engine);
    let cmd_id = cmd.id.clone();
    let title = cmd.title.clone();
    let shortcut = cmd.shortcut.as_deref().map(|s| s.to_string());
    let mut row = modal_row(theme, is_sel)
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .text_size(px(13.0))
        .child(div().flex_1().child(title));

    if let Some(state) = state {
        row = row.child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.accent))
                .font_weight(FontWeight::BOLD)
                .child(state),
        );
    }

    if let Some(shortcut) = shortcut {
        row = row.child(
            div()
                .flex()
                .gap(px(4.0))
                .children(shortcut_chips(theme, &shortcut, is_sel)),
        );
    }

    row.on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, _, cx| {
            this.palette_execute(&cmd_id, cx);
            cx.notify();
            cx.stop_propagation();
        }),
    )
}

/// Live state indicator for toggle/theme commands.
fn command_state(
    cmd: &meow_engine::palette::PaletteCommand,
    workspace: &Workspace,
    engine: &ThemeEngine,
) -> Option<&'static str> {
    if cmd.id.starts_with("theme.") {
        let theme_id = cmd.id.strip_prefix("theme.").unwrap();
        if engine.active_id() == theme_id {
            return Some("[ACTIVE]");
        }
        return None;
    }
    match cmd.id.as_str() {
        "setting.soft-wrap" => Some(if workspace.wrap { "[ON]" } else { "[OFF]" }),
        "setting.line-numbers" => Some(if workspace.number { "[ON]" } else { "[OFF]" }),
        "setting.relative-line-numbers" => Some(if workspace.show_relative_numbers {
            "[ON]"
        } else {
            "[OFF]"
        }),
        "setting.minimap" => Some(if workspace.minimap { "[ON]" } else { "[OFF]" }),
        "setting.ignore-case" => Some(if workspace.ignorecase {
            "[ON]"
        } else {
            "[OFF]"
        }),
        _ => None,
    }
}

/// Render a shortcut string (e.g. `"Ctrl+P"`) as individual rounded keycap
/// badges with 1px hairlines and mono typography. On the selected row the chip
/// uses the Mint accent with dark inverted text (VS Code-style).
fn shortcut_chips(theme: &Theme, shortcut: &str, is_sel: bool) -> Vec<Div> {
    // Keycap border on the Mint selected row: dark #10131B at ~22% alpha so it
    // reads as a subtle dark-tinted pill rather than a harsh line.
    let selected_border = {
        let mut b = gpui::Hsla::from(gpui::rgb(0x10131B));
        b.a = 0.22;
        b
    };
    let unselected_border = gpui::Hsla::from(gpui::rgb(theme.border_subtle));

    shortcut
        .split('+')
        .map(|key| {
            let is_active = is_sel;
            div()
                .px(px(5.0))
                .py(px(1.5))
                .bg(if is_active {
                    Background::from(gpui::rgb(theme.accent)) // Mint #A6F0C6
                } else {
                    Background::from(gpui::rgb(theme.bg_panel)) // #1B202C
                })
                .border_1()
                .border_color(if is_active {
                    selected_border
                } else {
                    unselected_border
                })
                .rounded(gpui::px(4.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .font_family(theme.code_font.clone())
                .text_color(if is_active {
                    gpui::rgb(0x10131B) // dark inverted text on Mint
                } else {
                    gpui::rgb(0x9BA5B8) // muted keycap text
                })
                .child(key.to_string())
        })
        .collect()
}
