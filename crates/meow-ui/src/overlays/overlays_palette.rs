use crate::icons::code_icon;
use crate::modal_row::modal_row;
use crate::modal_shell::{
    leading_icon, modal_list, picker_count_badge, query_text_div, search_header,
};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::theme::ThemeEngine;
use crate::tokens::{
    KEYCAP_FONT, KEYCAP_H, KEYCAP_PAD_X, MODAL_ROW_H, PICKER_LIST_H, SPACE_LG, SPACE_XS,
};
use crate::view::EditorView;
use crate::view::view_palette_actions::palette_execute;
use gpui::prelude::FluentBuilder;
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
    viewport_w: f32,
    viewport_h: f32,
) -> Div {
    let matches = registry.filter(filter);
    let sel = selected.min(matches.len().saturating_sub(1));

    let rows = render_command_groups(&matches, workspace, theme, engine, cx, sel);

    let card = sheet_card(theme, false, viewport_w, viewport_h)
        .child(
            // Uniform search header: icon + filter + command count badge.
            search_header(
                theme,
                leading_icon(code_icon(14.0, theme.accent)),
                query_text_div(theme, filter, "Type a command…"),
                Some(picker_count_badge(
                    sel,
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
                .pb(px(4.0))
                .h(px(PICKER_LIST_H)),
        )
        .child(
            // Pinned picker footer with uniform bordered keycaps.
            render_picker_footer(theme, &[("↑↓", "navigate"), ("↵", "run"), ("Esc", "close")]),
        );

    modal_sheet(cx, card, theme, |this, cx| {
        this.palette_close(cx);
    })
}
/// Render commands grouped by category, each with a category heading pill.
///
/// Computes the visible row slice first (capped at `PICKER_LIST_H`), then
/// drops any trailing `CategoryHeader` that would have zero command rows
/// rendered below it inside the visible slice — so neither Dark nor Light
/// themes end with a dangling `THEME` header.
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

    let max_px = PICKER_LIST_H - 8.0;
    let mut out: Vec<Div> = Vec::new();
    let mut px_used = 0.0;

    for (gi, (category, items)) in groups.iter().enumerate() {
        if items.is_empty() {
            continue;
        }
        let header_px = 22.0 + if gi == 0 { 4.0 } else { 8.0 } + 2.0;
        // Only emit a category header when there is room for it plus at least
        // one command row, so we never end with a dangling `THEME` header.
        if px_used + header_px + MODAL_ROW_H > max_px {
            break;
        }
        out.push(
            div()
                .flex_shrink_0()
                .h(px(22.0))
                .px(px(12.0))
                .py(px(3.0))
                .mt(px(if gi == 0 { 4.0 } else { 8.0 }))
                .mb(px(2.0))
                .when(gi > 0, |this| {
                    this.border_t_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                })
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .font_weight(FontWeight::SEMIBOLD)
                .child(category.to_uppercase()),
        );
        px_used += header_px;

        // Render rows for this group until the list height budget is exhausted.
        for cmd in items {
            if px_used + MODAL_ROW_H > max_px {
                break;
            }
            let global_pos = matches.iter().position(|c| c.id == cmd.id).unwrap_or(0);
            out.push(render_command_row(
                cmd,
                workspace,
                theme,
                engine,
                cx,
                global_pos == sel,
            ));
            px_used += MODAL_ROW_H;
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
            palette_execute(this, &cmd_id, cx);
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

/// Render a shortcut string (e.g. `"Ctrl+P"`, `"Ctrl+K T"`) as individual
/// rounded keycap badges with 1px hairlines and mono typography. On the
/// selected row the chip uses the Mint accent with dark inverted text (VS
/// Code-style). Both `+` and whitespace separate keys, so a key sequence like
/// `"Ctrl+K T"` renders as `[Ctrl][K][T]` instead of a merged `[K T]`.
fn shortcut_chips(theme: &Theme, shortcut: &str, is_sel: bool) -> Vec<Div> {
    shortcut
        .replace('+', " ")
        .split_whitespace()
        .map(|key| {
            let is_active = is_sel;
            div()
                .h(px(KEYCAP_H))
                .min_w(px(20.0))
                .px(px(KEYCAP_PAD_X))
                .flex()
                .items_center()
                .justify_center()
                .rounded_none()
                .bg(if is_active {
                    // On the selected (solid accent) row use a high-contrast
                    // surface so keycaps never blend into the selection fill.
                    Background::from(gpui::rgb(theme.bg_editor))
                } else {
                    Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .text_size(px(KEYCAP_FONT))
                .font_weight(FontWeight::SEMIBOLD)
                .font_family(theme.code_font.clone())
                .text_color(gpui::rgb(if is_active {
                    theme.fg_primary
                } else {
                    theme.fg_muted
                }))
                .child(key.to_string())
        })
        .collect()
}
