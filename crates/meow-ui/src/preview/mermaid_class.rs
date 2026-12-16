/// Class diagram rendering (divs).
use gpui::{Background, Context, Div, FontWeight, ParentElement, Styled, div, px};

use crate::{
    preview::mermaid_parse::{ClassDef, ClassRel},
    theme::Theme,
    view::EditorView,
};

pub(crate) fn render_class_diagram(
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    classes: &[ClassDef],
    relationships: &[ClassRel],
) -> Div {
    let classes_owned = classes.to_vec();
    let rels_owned = relationships.to_vec();
    let col_w = 150.0;

    let mut container = div()
        .relative()
        .flex()
        .flex_col()
        .px(px(12.0))
        .py(px(10.0))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .overflow_hidden();

    for (i, cls) in classes_owned.iter().enumerate() {
        let x = 24.0 + i as f32 * col_w;
        let y = 24.0;
        let member_h = if cls.members.is_empty() {
            0.0
        } else {
            cls.members.len() as f32 * 16.0 + 8.0
        };
        let h = 32.0 + member_h;
        let w = 140.0;

        container = container.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(edge_color(theme))
                .rounded(gpui::px(6.0))
                .child(
                    div()
                        .absolute()
                        .left(px(8.0))
                        .top(px(6.0))
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(gpui::rgb(theme.fg_primary))
                        .child(cls.id.clone()),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(8.0))
                        .top(px(24.0))
                        .w(px(w - 16.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .children(cls.members.iter().map(|m| div().child(m.clone()))),
                ),
        );
    }

    // Relationship arrows.
    for rel in &rels_owned {
        let from_idx = classes.iter().position(|c| c.id == rel.from).unwrap_or(0);
        let to_idx = classes.iter().position(|c| c.id == rel.to).unwrap_or(0);
        if from_idx == to_idx {
            continue;
        }
        let x0 = 24.0 + from_idx as f32 * col_w + 70.0;
        let x1 = 24.0 + to_idx as f32 * col_w + 70.0;
        let y = 80.0;
        let _dir = if x1 > x0 { 1.0 } else { -1.0 };
        let line_w = (x1 - x0).abs().max(4.0);
        container = container.child(
            div()
                .absolute()
                .left(px(x0.min(x1)))
                .top(px(y - 1.0))
                .w(px(line_w))
                .h(px(2.0))
                .bg(Background::from(edge_color(theme))),
        );
    }

    container
}

fn edge_color(theme: &Theme) -> gpui::Rgba {
    let c = theme.border_active;
    gpui::Rgba {
        r: ((c >> 16) & 0xff) as f32 / 255.0,
        g: ((c >> 8) & 0xff) as f32 / 255.0,
        b: (c & 0xff) as f32 / 255.0,
        a: 0.85,
    }
}
