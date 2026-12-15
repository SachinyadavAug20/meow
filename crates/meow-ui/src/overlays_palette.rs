use crate::overlays::modal_backdrop;
use crate::theme::Theme;
use crate::theme::ThemeEngine;
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px,
};
use meow_engine::palette::PaletteRegistry;
use meow_engine::workspace::Workspace;

/// Render the VS Code-style Command Palette modal: a fuzzy-searchable list of
/// commands grouped by category, with live `[ON]`/`[OFF]`/`[ACTIVE]` state
/// indicators. Rendered dead-center via `modal_backdrop` over the whole
/// window, on the Home Screen or in an open file.
pub fn render_command_palette(
    registry: &PaletteRegistry,
    workspace: &Workspace,
    theme: &Theme,
    engine: &ThemeEngine,
    cx: &mut Context<EditorView>,
    selected: usize,
    filter: &str,
) -> Div {
    let matches = registry.filter(filter);
    let sel = selected.min(matches.len().saturating_sub(1));

    let card = div()
        .w(px(640.0))
        .max_w(gpui::relative(0.90))
        .h(px(520.0))
        .max_h(gpui::relative(0.85))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_active))
        .rounded(gpui::px(12.0))
        .flex()
        .flex_col()
        .child(
            // Header.
            div()
                .h(px(46.0))
                .flex()
                .items_center()
                .px(px(16.0))
                .text_size(px(15.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child("Command Palette"),
        )
        .child(
            // Filter input.
            div()
                .h(px(40.0))
                .flex()
                .items_center()
                .px(px(16.0))
                .child(
                    div()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .text_size(px(12.0))
                        .child("⌘"),
                )
                .child(
                    div()
                        .flex_1()
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(filter.to_string()),
                ),
        )
        .child(
            // Command list, grouped by category.
            div()
                .id("palette-list")
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .pb(px(8.0))
                .flex()
                .flex_col()
                .children(render_command_groups(
                    &matches, workspace, theme, engine, cx, sel,
                )),
        )
        .child(
            // Footer hints.
            div()
                .h(px(30.0))
                .flex()
                .items_center()
                .px(px(16.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("↑/↓ or j/k to browse  •  ↵ or click to run  •  Esc to close"),
        );

    modal_backdrop(cx, card, |this, cx| {
        this.palette_close(cx);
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
                .py(px(6.0))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .font_weight(FontWeight::BOLD)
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
    let mut row = div()
        .h(px(36.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .cursor_pointer()
        .text_size(px(13.0))
        .text_color(if is_sel {
            gpui::rgb(theme.fg_primary)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_sel {
            Background::from(gpui::rgb(theme.bg_hover))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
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
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(shortcut),
        );
    }

    row.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.palette_execute(&cmd_id, cx);
            cx.notify();
        }));
    row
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
