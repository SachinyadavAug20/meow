use crate::modal_shell::{
    close_modal, modal_card, modal_footer, modal_list, modal_row, query_text_div,
    result_count_badge, search_header, search_icon_div,
};
use crate::theme::ThemeEngine;
use crate::tokens::{SPACE_LG, SPACE_MD, SPACE_XS};
use crate::view::EditorView;
use gpui::{
    Context, Div, InteractiveElement, ParentElement, ScrollHandle, StatefulInteractiveElement,
    Styled, div, px,
};
use meow_core::theme::{ThemeDef, ThemeKind};

/// Render the live-preview Theme Picker modal.
///
/// Uses the unified modal shell: dimmed backdrop, crisp elevated card,
/// uniform search header, uniform list rows with color swatches, compact
/// footer. Moving the selection previews the theme across the whole editor in
/// real time; `Enter` commits, `Esc` cancels.
pub fn render_theme_picker(
    engine: &ThemeEngine,
    cx: &mut Context<EditorView>,
    selected: usize,
    filter: &str,
    scroll_handle: &ScrollHandle,
) -> Div {
    let theme = engine.current_theme();
    let q = filter.to_lowercase();
    let matches: Vec<&ThemeDef> = engine
        .available
        .iter()
        .filter(|t| {
            q.is_empty() || t.name.to_lowercase().contains(&q) || t.id.to_lowercase().contains(&q)
        })
        .collect();
    let sel = selected.min(matches.len().saturating_sub(1));

    let rows = matches.iter().enumerate().map(|(i, def)| {
        let is_sel = i == sel;
        let kind_pill = match def.kind {
            ThemeKind::Dark => "Dark",
            ThemeKind::Light => "Light",
        };
        let swatches = [def.bg_panel, def.accent, def.syn_keyword, def.syn_string];
        let mut row = modal_row(theme, is_sel)
            .px(px(SPACE_LG))
            .py(px(SPACE_XS))
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .cursor_pointer()
            .text_size(px(13.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(if is_sel {
                        gpui::rgb(theme.fg_primary)
                    } else {
                        gpui::rgb(theme.fg_muted)
                    })
                    .child(kind_pill),
            )
            .child(div().flex_1().child(def.name.clone()))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(SPACE_XS))
                    .children(swatches.iter().map(|c| {
                        div()
                            .w(px(10.0))
                            .h(px(10.0))
                            .rounded(gpui::px(5.0))
                            .bg(gpui::Background::from(gpui::rgb(*c)))
                            .border_1()
                            .border_color(gpui::rgb(theme.bg_panel))
                    })),
            )
            .child(result_count_badge(
                i + 1,
                if def.kind == ThemeKind::Dark {
                    "dark"
                } else {
                    "light"
                },
                if is_sel {
                    theme.fg_primary
                } else {
                    theme.fg_muted
                },
            ));
        if is_sel {
            row = row.border_l_2().border_color(gpui::rgb(theme.accent));
        }
        row
    });

    let card = modal_card(theme, false)
        .child(
            // Uniform search header: icon + filter + theme count badge.
            search_header(
                theme,
                search_icon_div(theme, "🎨"),
                query_text_div(theme, filter, "Search themes…"),
                Some(result_count_badge(matches.len(), "themes", theme.fg_muted)),
            ),
        )
        .child(
            modal_list(rows)
                .id("theme-picker-list")
                .overflow_y_scroll()
                .track_scroll(scroll_handle),
        )
        .child(
            // Uniform footer bar.
            modal_footer(
                theme,
                div().child("↑/↓ or j/k to browse  •  ↵ apply  •  Esc cancel"),
            ),
        );

    crate::modal_shell::modal_shell(cx, card, |this, cx| {
        close_modal(this, cx);
    })
}
