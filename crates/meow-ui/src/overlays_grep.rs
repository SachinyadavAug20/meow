use gpui::{
    Background, Corner, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, point, px,
};
use meow_engine::{grep::GrepMatch, workspace::Workspace};

use crate::icons::file_icon;
use crate::theme::Theme;
use crate::view::EditorView;

/// Centered Telescope-style live-grep modal (`760px × 480px`).
///
/// `grep` is `None` before the first async search completes; render gracefully
/// (empty query, no matches) instead of panicking.
pub fn render_grep(
    window: &gpui::Window,
    grep: Option<&meow_engine::grep::LiveGrep>,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let bounds = window.bounds();
    let cx0 = (bounds.size.width.to_f64() as f32 - 760.0) / 2.0;
    let cy0 = (bounds.size.height.to_f64() as f32 - 480.0) / 2.0;
    let empty_grep = meow_engine::grep::LiveGrep::new(std::path::Path::new(""));
    let grep = grep.unwrap_or(&empty_grep);
    let selected = grep.selected;
    let selected_match = grep.matches.get(selected);

    // Preview pane: ±5 lines around the selected match.
    let preview = selected_match.and_then(|m| {
        std::fs::read_to_string(&m.path).ok().map(|text| {
            let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
            let start = m.line_num.saturating_sub(5);
            let end = (m.line_num + 6).min(lines.len());
            (start, lines[start..end].to_vec(), m)
        })
    });

    let rel_path = selected_match.and_then(|m| {
        m.path
            .strip_prefix(
                workspace
                    .root_dir
                    .as_deref()
                    .unwrap_or(std::path::Path::new("")),
            )
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    });

    let picker = gpui::anchored()
        .position(point(px(cx0), px(cy0)))
        .anchor(Corner::TopLeft)
        .child(
            div()
                .w(px(760.0))
                .h(px(480.0))
                .bg(Background::from(gpui::rgb(theme.sidebar_bg)))
                .border_1()
                .border_color(gpui::rgb(theme.border))
                .rounded(gpui::px(12.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(26.0))
                        .flex()
                        .items_center()
                        .pl(px(10.0))
                        .child(
                            div()
                                .text_color(gpui::rgb(theme.mode_command))
                                .font_weight(FontWeight::BOLD)
                                .child("Grep > "),
                        )
                        .child(
                            div()
                                .text_color(gpui::rgb(theme.foreground))
                                .child(grep.query.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .flex()
                        .flex_row()
                        .child(
                            // Results list.
                            div()
                                .w(px(420.0))
                                .border_r_1()
                                .border_color(gpui::rgb(theme.border))
                                .flex_1()
                                .min_h_0()
                                .overflow_hidden()
                                .children(grep.matches.iter().enumerate().take(200).map(
                                    |(i, m)| {
                                        let is_sel = i == selected;
                                        let rel = rel_path_as(m, workspace.root_dir.as_deref());
                                        let snippet = if m.col < m.line.len() {
                                            &m.line[m.col..]
                                        } else {
                                            &m.line
                                        };
                                        let mut el = div()
                                            .px(px(10.0))
                                            .py(px(3.0))
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.0))
                                            .cursor_pointer()
                                            .text_xs()
                                            .text_color(gpui::rgb(if is_sel {
                                                theme.foreground
                                            } else {
                                                theme.row_file
                                            }))
                                            .child(if is_sel {
                                                "▸ ".to_string()
                                            } else {
                                                "  ".to_string()
                                            })
                                            .child(file_icon(&m.path, 12.0))
                                            .child(format!("{rel}:"))
                                            .child(format!("{}  ", m.line_num + 1))
                                            .child(snippet.to_string())
                                            .id(("grep-row", i));
                                        if is_sel {
                                            el = el.bg(Background::from(gpui::rgb(
                                                theme.search_match,
                                            )));
                                        }
                                        let path = m.path.clone();
                                        let line = m.line_num;
                                        let col = m.col;
                                        el.interactivity().on_click(cx.listener(
                                            move |this, _, _, cx| {
                                                this.open_file_at(path.clone(), line, col, cx);
                                            },
                                        ));
                                        el
                                    },
                                )),
                        )
                        .child(
                            // Preview pane.
                            div().w(px(320.0)).min_h_0().overflow_hidden().children(
                                match preview {
                                    Some((start, lines, m)) => {
                                        let mut out: Vec<Div> = Vec::new();
                                        out.push(
                                            div()
                                                .px(px(10.0))
                                                .py(px(3.0))
                                                .text_xs()
                                                .text_color(gpui::rgb(theme.gutter_fg))
                                                .child(format!(
                                                    "{} (match at col {})",
                                                    rel_path.as_deref().unwrap_or(""),
                                                    m.col + 1
                                                )),
                                        );
                                        for (j, line) in lines.iter().enumerate() {
                                            let line_num = start + j;
                                            let is_match = line_num == m.line_num;
                                            let mut el = div()
                                                .px(px(10.0))
                                                .py(px(2.0))
                                                .flex()
                                                .flex_row()
                                                .items_baseline()
                                                .gap(px(12.0))
                                                .text_xs()
                                                .text_color(gpui::rgb(theme.row_file))
                                                .child(format!("{:>4}  ", line_num + 1))
                                                .child(line.to_string());
                                            if is_match {
                                                el = el
                                                    .text_color(gpui::rgb(theme.mode_command))
                                                    .font_weight(FontWeight::BOLD);
                                            }
                                            out.push(el);
                                        }
                                        out
                                    }
                                    None => vec![
                                        div()
                                            .px(px(10.0))
                                            .py(px(3.0))
                                            .text_xs()
                                            .text_color(gpui::rgb(0x565f89))
                                            .child("No match selected"),
                                    ],
                                },
                            ),
                        ),
                ),
        );

    div().child(picker)
}

/// Relative path of a match for display, falling back to the full path.
fn rel_path_as(m: &GrepMatch, root_dir: Option<&std::path::Path>) -> String {
    m.path
        .strip_prefix(root_dir.unwrap_or(std::path::Path::new("")))
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| m.path.to_string_lossy().to_string())
}
