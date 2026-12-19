use crate::icons::code_icon;
use crate::modal_shell::{
    close_modal, leading_icon, modal_card, modal_list, modal_row, query_text_div,
    render_modal_footer, result_count_badge, search_header,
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
                leading_icon(code_icon(14.0, theme.accent)),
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
                .track_scroll(scroll_handle)
                // Extra bottom padding so the last visible row never kisses
                // or clips against the footer hairline.
                .pb(px(4.0)),
        )
        .child(
            // Uniform footer bar with consistent hint pairs.
            render_modal_footer(&[("↑↓", "navigate"), ("↵", "run"), ("Esc", "close")], theme),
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
    for (gi, (category, items)) in groups.iter().enumerate() {
        out.push(
            div()
                .flex_shrink_0()
                .h(px(22.0))
                .px(px(12.0))
                .py_0()
                .mt(px(if gi == 0 { 4.0 } else { 8.0 }))
                .mb(px(2.0))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .font_weight(FontWeight::SEMIBOLD)
                .child(category.to_uppercase()),
        );
        for cmd in items.iter() {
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
                // On the solid accent selected row the state pill must use
                // `accent_fg`, otherwise accent-on-accent text vanishes.
                .text_color(gpui::rgb(if is_sel {
                    theme.accent_fg()
                } else {
                    theme.accent
                }))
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
    // Keycap chip on the selected (solid accent) row: a translucent dark
    // tint + dark hairline so the shortcut reads as a raised key on the
    // pill instead of low-contrast light-on-light text.
    let on_accent_fill = {
        let mut b = gpui::Hsla::from(gpui::rgb(0x10131B));
        b.a = 0.14;
        b
    };
    let on_accent_border = {
        let mut b = gpui::Hsla::from(gpui::rgb(0x10131B));
        b.a = 0.28;
        b
    };
    let idle_border = gpui::Hsla::from(gpui::rgb(theme.border_subtle));
    let ink = theme.accent_fg();

    shortcut
        .split('+')
        .map(|key| {
            let is_active = is_sel;
            div()
                .h(px(20.0))
                .px(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_none()
                .bg(if is_active {
                    Background::from(on_accent_fill)
                } else {
                    Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(if is_active {
                    on_accent_border
                } else {
                    idle_border
                })
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .font_family(theme.code_font.clone())
                .text_color(gpui::rgb(if is_active { ink } else { 0x9BA5B8 }))
                .child(key.to_string())
        })
        .collect()
}
