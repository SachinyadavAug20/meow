/// Sequence diagram rendering (divs).
use gpui::{Background, Context, Div, FontWeight, ParentElement, Styled, div, px};

use crate::{theme::Theme, view::EditorView};

pub(crate) fn render_sequence(
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    participants: &[String],
    messages: &[(String, String, String)],
) -> Div {
    let participants_owned = participants.to_vec();
    let messages_owned = messages.to_vec();
    let col_w = 140.0;
    let n = participants.len();

    let mut container = div()
        .relative()
        .flex()
        .flex_col()
        .px(px(12.0))
        .py(px(10.0))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .overflow_hidden();

    // Participant labels at top + lifelines below.
    for (i, p) in participants_owned.iter().enumerate() {
        let xpos = 40.0 + i as f32 * col_w;
        container = container.child(
            div()
                .absolute()
                .left(px(xpos - p.len() as f32 * 6.0))
                .top(px(10.0))
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(theme.accent))
                .child(p.clone()),
        );
        // Lifeline vertical line.
        container = container.child(
            div()
                .absolute()
                .left(px(xpos))
                .top(px(24.0))
                .w(px(1.0))
                .h(px(n as f32 * 30.0 + 40.0))
                .bg(Background::from(gpui::Rgba {
                    r: 0.4,
                    g: 0.4,
                    b: 0.45,
                    a: 0.35,
                })),
        );
    }

    // Messages as arrows between lifelines.
    for (i, (from, to, msg)) in messages_owned.iter().enumerate() {
        let from_idx = participants.iter().position(|p| p == from).unwrap_or(0);
        let to_idx = participants.iter().position(|p| p == to).unwrap_or(0);
        let x0 = 40.0 + from_idx as f32 * col_w;
        let x1 = 40.0 + to_idx as f32 * col_w;
        let y = 34.0 + i as f32 * 28.0;

        let _dir = if x1 > x0 { 1.0 } else { -1.0 };
        let line_w = (x1 - x0).abs().max(4.0);
        let line_x = x0.min(x1);

        container = container.child(
            div()
                .absolute()
                .left(px(line_x))
                .top(px(y - 1.0))
                .w(px(line_w))
                .h(px(2.0))
                .bg(Background::from(edge_color(theme))),
        );
        // Arrowhead triangle.
        container = container.child(
            div()
                .absolute()
                .left(px(x1 - _dir * 8.0 - 4.0))
                .top(px(y - 5.0))
                .w(px(8.0))
                .h(px(10.0))
                .bg(Background::from(edge_color(theme)))
                .child(""),
        );
        // Message label.
        container = container.child(
            div()
                .absolute()
                .left(px(((x0 + x1) / 2.0) - msg.len() as f32 * 5.5))
                .top(px(y - 16.0))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(gpui::rgb(theme.fg_primary))
                .child(msg.clone()),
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
