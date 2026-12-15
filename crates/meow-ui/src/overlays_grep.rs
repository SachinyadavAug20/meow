use gpui::{Background, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px};
use meow_core::Mode;
use meow_engine::{grep::GrepMatch, workspace::Workspace};

use crate::icons::file_icon;
use crate::overlays::modal_backdrop;
use crate::theme::Theme;
use crate::view::EditorView;

/// Centered live-grep modal (`860×520px`) with dimmed backdrop.
///
/// Top input bar: magnifying glass + query + live match count badge +
/// "Searching..." indicator while the background task runs. Virtualized result
/// list with matched substring highlighted. Right preview pane with the match
/// line highlighted.
pub fn render_grep(
    _window: &gpui::Window,
    grep: Option<&meow_engine::grep::LiveGrep>,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    is_searching: bool,
) -> Div {
    let empty_grep = meow_engine::grep::LiveGrep::new(std::path::Path::new(""));
    let grep = grep.unwrap_or(&empty_grep);
    let selected = grep.selected;
    let selected_match = grep.matches.get(selected);
    let match_count = grep.matches.len();

    // Preview pane: ±5 lines around the selected match.
    let preview = selected_match.and_then(|m| {
        std::fs::read_to_string(&m.path).ok().map(|text| {
            let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
            let start = m.line_num.saturating_sub(5);
            let end = (m.line_num + 6).min(lines.len());
            (start, lines[start..end].to_vec(), m)
        })
    });

    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));

    let card = div()
        .w(px(860.0))
        .max_w(gpui::relative(0.90))
        .h(px(500.0))
        .max_h(gpui::relative(0.82))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_focus))
        .rounded(gpui::px(12.0))
        .flex()
        .flex_col()
        .child(
            // Top input bar: magnifying glass + query + match count + searching indicator.
            div()
                .h(px(44.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(14.0))
                .child(
                    div()
                        .text_color(gpui::rgb(theme.mode_command))
                        .font_weight(FontWeight::BOLD)
                        .child("🔍"),
                )
                .child(
                    div()
                        .text_color(gpui::rgb(theme.foreground))
                        .flex_1()
                        .child(grep.query.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(if is_searching {
                            "Searching…".to_string()
                        } else {
                            format!("{match_count} matches")
                        }),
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
                    // Results list: 420px wide, virtualized to 18 rows.
                    div()
                        .w(px(420.0))
                        .border_r_1()
                        .border_color(gpui::rgb(theme.border))
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(grep.matches.iter().enumerate().take(18).map(|(i, m)| {
                            let is_sel = i == selected;
                            let rel = m
                                .path
                                .strip_prefix(root_dir)
                                .ok()
                                .map(|p| p.to_string_lossy().to_string())
                                .unwrap_or_else(|| m.path.to_string_lossy().to_string());
                            let mut el = div()
                                .id(("grep-row", i))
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
                                .child(div().flex_1().child(highlight_match(
                                    &m.line,
                                    &m.match_range,
                                    theme,
                                )))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(gpui::rgb(theme.gutter_fg))
                                        .child(format!("{rel}:{}", m.line_num + 1)),
                                );
                            if is_sel {
                                el = el.bg(Background::from(gpui::rgb(theme.search_match)));
                            }
                            let path = m.path.clone();
                            let line = m.line_num;
                            let col = m.col;
                            el.interactivity()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_file_at(path.clone(), line, col, cx);
                                }));
                            el
                        })),
                )
                .child(
                    // Preview pane: highlighted match line.
                    div()
                        .w(px(320.0))
                        .min_h_0()
                        .overflow_hidden()
                        .children(match preview {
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
                                            rel_path_as(m, Some(root_dir)),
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
                                        .child(if is_match {
                                            highlight_match(line, &m.match_range, theme)
                                        } else {
                                            div()
                                                .text_color(gpui::rgb(theme.row_file))
                                                .child(line.clone())
                                        });
                                    if is_match {
                                        el = el
                                            .bg(theme.accent_soft())
                                            .border_l(px(2.0))
                                            .border_color(gpui::rgb(theme.accent));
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
                                    .text_color(gpui::rgb(theme.fg_muted))
                                    .child("No match selected"),
                            ],
                        }),
                ),
        )
        .child(
            // Slim footer hint.
            div()
                .h(px(26.0))
                .flex()
                .items_center()
                .px(px(14.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.gutter_fg))
                .child("↑↓ navigate  •  ↵ open  •  Esc close"),
        );

    modal_backdrop(cx, card, |this, cx| {
        this.session.vim.mode = Mode::Normal;
        cx.notify();
    })
}

/// Highlight the matched substring within a line, rendering the match in bold
/// accent color and the rest in the default foreground.
fn highlight_match(line: &str, range: &(usize, usize), theme: &Theme) -> Div {
    let (start, end) = *range;
    let mut row = div().flex().flex_row().items_center();
    if start > 0 {
        row = row.child(
            div()
                .text_color(gpui::rgb(theme.row_file))
                .child(line[..start].to_string()),
        );
    }
    row = row.child(
        div()
            .text_color(gpui::rgb(theme.accent))
            .font_weight(FontWeight::BOLD)
            .child(line[start..end].to_string()),
    );
    if end < line.len() {
        row = row.child(
            div()
                .text_color(gpui::rgb(theme.row_file))
                .child(line[end..].to_string()),
        );
    }
    row
}

/// Relative path of a match for display, falling back to the full path.
fn rel_path_as(m: &GrepMatch, root_dir: Option<&std::path::Path>) -> String {
    m.path
        .strip_prefix(root_dir.unwrap_or(std::path::Path::new("")))
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| m.path.to_string_lossy().to_string())
}
