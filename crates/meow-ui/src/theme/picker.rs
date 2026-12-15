use crate::theme::ThemeEngine;
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Rgba,
    Styled, div, px,
};
use meow_core::theme::{ThemeDef, ThemeKind};

/// Render the live-preview Theme Picker modal.
///
/// A dead-center card with a dimmed backdrop, a fuzzy filter input, and one row
/// per theme showing its name, a Dark/Light pill, and 5 color swatch dots.
/// Moving the selection previews the theme across the whole editor in real
/// time; `Enter` commits, `Esc` cancels.
pub fn render_theme_picker(
    engine: &ThemeEngine,
    cx: &mut Context<EditorView>,
    selected: usize,
    filter: &str,
) -> Div {
    let q = filter.to_lowercase();
    let matches: Vec<&ThemeDef> = engine
        .available
        .iter()
        .filter(|t| {
            q.is_empty() || t.name.to_lowercase().contains(&q) || t.id.to_lowercase().contains(&q)
        })
        .collect();
    let sel = selected.min(matches.len().saturating_sub(1));

    let card = div()
        .id("theme-picker")
        .w(px(560.0))
        .h(px(460.0))
        .bg(gpui::Background::from(gpui::rgb(engine.current.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(engine.current.border_active))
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
                .text_color(gpui::rgb(engine.current.fg_primary))
                .child("Theme Picker"),
        )
        .child(
            // Filter input.
            div().h(px(36.0)).flex().items_center().px(px(16.0)).child(
                div()
                    .text_color(gpui::rgb(engine.current.fg_muted))
                    .text_size(px(12.0))
                    .child("Filter"),
            ),
        )
        .child(
            // Theme list.
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .children(matches.iter().enumerate().map(|(i, def)| {
                    let is_sel = i == sel;
                    let kind_pill = match def.kind {
                        ThemeKind::Dark => "Dark",
                        ThemeKind::Light => "Light",
                    };
                    let swatches = [
                        def.bg_panel,
                        def.accent,
                        def.syn_keyword,
                        def.syn_string,
                        def.syn_function,
                    ];
                    let mut row =
                        div()
                            .id(("theme-picker-row", i))
                            .h(px(44.0))
                            .px(px(14.0))
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .cursor_pointer()
                            .text_size(px(13.0))
                            .text_color(if is_sel {
                                gpui::rgb(engine.current.fg_primary)
                            } else {
                                gpui::rgb(engine.current.fg_secondary)
                            })
                            .bg(if is_sel {
                                gpui::Background::from(gpui::rgb(engine.current.bg_hover))
                            } else {
                                gpui::Background::from(gpui::rgb(0x00000000))
                            })
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(gpui::rgb(engine.current.fg_muted))
                                    .child(kind_pill),
                            )
                            .child(div().flex_1().child(def.name.clone()))
                            .child(div().flex().flex_row().gap(px(4.0)).children(
                                swatches.iter().map(|c| {
                                    div()
                                        .w(px(10.0))
                                        .h(px(10.0))
                                        .rounded(gpui::px(5.0))
                                        .bg(gpui::Background::from(gpui::rgb(*c)))
                                        .border_1()
                                        .border_color(gpui::rgb(0x00000000))
                                }),
                            ));
                    if is_sel {
                        row = row
                            .border_l_2()
                            .border_color(gpui::rgb(engine.current.accent));
                    }
                    row
                })),
        )
        .child(
            // Footer hints.
            div()
                .h(px(30.0))
                .flex()
                .items_center()
                .px(px(16.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(engine.current.fg_muted))
                .child("↑/↓ or j/k to browse  •  Enter to apply  •  Esc to cancel"),
        );

    let backdrop = div()
        .id("theme-picker-backdrop")
        .absolute()
        .inset_0()
        .bg(Background::from(Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.75,
        }))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.theme_picker_cancel(cx);
            }),
        )
        .child(card.on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        }));

    div().child(backdrop)
}
