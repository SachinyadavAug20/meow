use crate::icons::search_icon;
use crate::modal_row::modal_row;
use crate::modal_shell::{
    close_modal, modal_list, query_text_div, result_count_badge, search_header,
};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::ThemeEngine;
use crate::tokens::{PICKER_LIST_H, SPACE_LG, SPACE_MD, SPACE_XS, TEXT_MICRO};
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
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
    // (index in `engine.available`, definition) so a click on a *filtered*
    // row previews/commits the right theme — `theme_picker_select` indexes
    // the unfiltered list.
    let matches: Vec<(usize, &ThemeDef)> = engine
        .available
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            q.is_empty() || t.name.to_lowercase().contains(&q) || t.id.to_lowercase().contains(&q)
        })
        .collect();
    // `theme_picker_selected` indexes the UNFILTERED theme list; map it onto
    // the filtered rows so the highlight sits on the right row (0 when the
    // selected theme is filtered out).
    let sel = matches
        .iter()
        .position(|(idx, _)| *idx == selected)
        .unwrap_or(0);

    let rows = matches.iter().map(|&(i, def)| {
        let is_sel = i == sel;
        let kind_pill = match def.kind {
            ThemeKind::Dark => "Dark",
            ThemeKind::Light => "Light",
        };
        let swatches = [def.bg_panel, def.accent, def.syn_keyword, def.syn_string];
        let ink = theme.accent_fg();
        let is_active_theme = engine.active_id() == def.id;
        let mut row = modal_row(theme, is_sel)
            .px(px(SPACE_LG))
            .py(px(SPACE_XS))
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .cursor_pointer()
            .text_size(px(13.0))
            // Fixed-width Dark/Light pill so every theme name starts at the
            // exact same X coordinate — no vertical misalignment.
            .child(
                div()
                    .w(px(38.0))
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::MEDIUM)
                    // Selected-row badge: subtle translucent ink fill, NEVER a
                    // solid dark #10131B box that would be unreadable on dark
                    // themes. Uses ink-colored text so it always contrasts.
                    .rounded_none()
                    .bg(if is_sel {
                        let fill = if ink == 0x10131B {
                            // Dark accent -> white translucent fill.
                            gpui::Rgba {
                                r: 1.0,
                                g: 1.0,
                                b: 1.0,
                                a: 0.20,
                            }
                        } else {
                            // Bright accent -> dark translucent fill.
                            gpui::Rgba {
                                r: 16.0 / 255.0,
                                g: 19.0 / 255.0,
                                b: 27.0 / 255.0,
                                a: 0.14,
                            }
                        };
                        Background::from(fill)
                    } else {
                        // Unselected row: clearly legible elevated pill with
                        // subtle border so it never looks like a blank gap.
                        Background::from(gpui::rgb(theme.bg_elevated))
                    })
                    .text_color(if is_sel {
                        gpui::rgb(ink)
                    } else {
                        gpui::rgb(theme.fg_secondary)
                    })
                    .text_size(px(TEXT_MICRO))
                    .when(!is_sel, |this| {
                        this.border_1().border_color(gpui::rgb(theme.border_subtle))
                    })
                    .child(kind_pill),
            )
            .child(div().flex_1().child(def.name.clone()))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(3.0))
                    .children(swatches.iter().map(|c| {
                        div()
                            .w(px(10.0))
                            .h(px(10.0))
                            .rounded_none()
                            .bg(gpui::Background::from(gpui::rgb(*c)))
                            .border_1()
                            .border_color(gpui::rgb(theme.border_subtle))
                    })),
            )
            // "Active" badge on the currently applied theme, crisp index
            // number on every other row — no duplicated "4 dark"/"10 light".
            // Renders as a visible pill on BOTH selected and unselected rows:
            // selected rows use a dark translucent pill + accent_fg text;
            // unselected rows use accent_soft pill + accent text.
            // Fixed-width `w(px(48.0)).h(px(18.0))` so all badges align into
            // a perfect vertical grid from row 1 through row 11.
            .child(
                div()
                    .w(px(48.0))
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .font_weight(FontWeight::BOLD)
                    .bg(if is_sel {
                        // Selected row: dark translucent pill with dark ink
                        // text, dark ink border at 35% alpha, and subtle
                        // translucent dark fill so "Active" is crisp and
                        // instantly readable.
                        gpui::Background::from(gpui::Rgba {
                            r: 16.0 / 255.0,
                            g: 19.0 / 255.0,
                            b: 27.0 / 255.0,
                            a: 0.12,
                        })
                    } else {
                        // Unselected row: accent-tinted soft pill.
                        gpui::Background::from(theme.accent_soft())
                    })
                    .border_1()
                    .border_color(if is_sel {
                        let mut b = gpui::Hsla::from(gpui::rgb(0x10131B));
                        b.a = 0.35;
                        b.into()
                    } else {
                        gpui::rgb(theme.border_subtle)
                    })
                    .text_color(if is_active_theme {
                        gpui::rgb(0x10131B)
                    } else if is_sel {
                        gpui::rgb(ink)
                    } else {
                        gpui::rgb(theme.accent)
                    })
                    .child(if is_active_theme {
                        "Active".to_string()
                    } else {
                        format!("#{}", i + 1)
                    }),
            );
        if is_sel {
            row = row.border_l_2().border_color(gpui::rgb(theme.accent));
        }
        // Click a row: select (live-preview) and commit that theme.
        row.id(("theme-row", i))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.theme_picker_select(i, cx);
                this.theme_picker_commit(cx);
                cx.stop_propagation();
            }))
    });

    let card = sheet_card(theme, false)
        .child(
            // Uniform search header: icon + filter + theme count badge.
            search_header(
                theme,
                div().child(search_icon(14.0, theme.fg_muted)),
                query_text_div(theme, filter, "Search themes…"),
                Some(result_count_badge(
                    sel + 1,
                    &format!("/ {} themes", matches.len()),
                    theme.fg_muted,
                )),
            ),
        )
        .child(
            modal_list(rows)
                .id("theme-picker-list")
                .overflow_y_scroll()
                .track_scroll(scroll_handle)
                .h(px(PICKER_LIST_H)),
        )
        .child(
            // Pinned picker footer with uniform bordered keycaps.
            render_picker_footer(
                theme,
                &[("↑↓", "preview"), ("↵", "apply"), ("Esc", "cancel")],
            ),
        );

    modal_sheet(cx, card, theme, |this, cx| {
        close_modal(this, cx);
    })
}
